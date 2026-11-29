use std::collections::HashSet;
use std::net::IpAddr;

use crate::hosts::{Evidence, HostId, HostStore, MacAddress, Method, ObserveError};

use super::{Adapter, ContextError, ContextRegistry, RouteContext, ScopedIp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveError {
    OutsideScope,
    InvalidTarget,
    RouteMismatch,
    InvalidMac,
    Context(ContextError),
    Store(ObserveError),
}

/// A validated, single-target, on-link request. No arbitrary frame injection API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveRequest {
    route: RouteContext,
    mac: MacAddress,
}

impl ActiveRequest {
    pub fn new(
        adapter: &Adapter,
        route: RouteContext,
        targets: &HashSet<IpAddr>,
        exclusions: &HashSet<IpAddr>,
    ) -> Result<Self, ActiveError> {
        let ip = route.destination.ip;
        if !targets.contains(&ip) || exclusions.contains(&ip) {
            return Err(ActiveError::OutsideScope);
        }
        if ip.is_unspecified()
            || ip.is_multicast()
            || ip.is_loopback()
            || ip == IpAddr::V4(std::net::Ipv4Addr::BROADCAST)
            || route.source.ip.is_unspecified()
            || route.source.ip.is_multicast()
            || route.source.ip.is_loopback()
            || route.source.ip == ip
            || adapter.addresses.iter().any(|a| a.address.ip == ip)
            || !route.destination.valid()
            || !route.source.valid()
            || route.source.ip.is_ipv4() != ip.is_ipv4()
        {
            return Err(ActiveError::InvalidTarget);
        }
        let index = if ip.is_ipv4() {
            adapter.ipv4_index
        } else {
            adapter.ipv6_index
        };
        if route.adapter != adapter.key
            || index == 0
            || route.interface_index != index
            || route.next_hop.is_some()
            || adapter.oper_status != 1
            || !adapter.addresses.iter().any(|a| a.address == route.source)
            || (matches!(ip, IpAddr::V6(v) if v.is_unicast_link_local())
                && route.destination.scope_id != index)
            || (matches!(route.source.ip, IpAddr::V6(v) if v.is_unicast_link_local())
                && route.source.scope_id != index)
        {
            return Err(ActiveError::RouteMismatch);
        }
        // Do not send ARP to subnet network/broadcast addresses. /31 and /32
        // have no traditional directed broadcast; the route must be on-link.
        if let IpAddr::V4(destination) = ip {
            let dest = u32::from(destination);
            for address in &adapter.addresses {
                if let IpAddr::V4(source) = address.address.ip
                    && address.prefix_len <= 30
                {
                    let mask = u32::MAX
                        .checked_shl(32 - u32::from(address.prefix_len))
                        .unwrap_or(0);
                    let network = u32::from(source) & mask;
                    if dest == network || dest == (network | !mask) {
                        return Err(ActiveError::InvalidTarget);
                    }
                }
            }
        }
        let bytes: [u8; 6] = adapter
            .physical_address
            .as_slice()
            .try_into()
            .map_err(|_| ActiveError::InvalidMac)?;
        let mac = MacAddress::new(bytes).ok_or(ActiveError::InvalidMac)?;
        Ok(Self { route, mac })
    }

    pub fn route(self) -> RouteContext {
        self.route
    }

    pub fn source(self) -> ScopedIp {
        self.route.source
    }

    pub fn destination(self) -> ScopedIp {
        self.route.destination
    }

    pub fn mac(self) -> MacAddress {
        self.mac
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveOutcome {
    Reply(MacAddress),
    TimedOut,
    Cancelled,
}

/// Caller checks session cancellation and freshness before applying.
pub fn apply_active(
    request: ActiveRequest,
    outcome: ActiveOutcome,
    contexts: &mut ContextRegistry,
    hosts: &mut HostStore,
    at: u64,
) -> Result<Option<HostId>, ActiveError> {
    let ipv4 = request.destination().ip.is_ipv4();
    let evidence = match outcome {
        ActiveOutcome::Cancelled => return Ok(None),
        ActiveOutcome::Reply(mac) if ipv4 => Evidence::ArpReply(mac),
        ActiveOutcome::Reply(mac) => Evidence::NdpReply(mac),
        ActiveOutcome::TimedOut => {
            Evidence::NoResponse(if ipv4 { Method::Arp } else { Method::Ndp })
        }
    };
    let key = contexts
        .host_key(request.route())
        .map_err(ActiveError::Context)?;
    hosts
        .observe(key, evidence, at)
        .map(Some)
        .map_err(ActiveError::Store)
}
