use std::collections::HashMap;
use std::net::IpAddr;

use crate::hosts::{HostKey, NetworkContextId};

/// Windows adapter identity within a network compartment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AdapterKey {
    pub compartment: u32,
    pub luid: u64,
}

/// A socket address without a port. IPv6 link-local zones are not discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScopedIp {
    pub ip: IpAddr,
    pub scope_id: u32,
}

impl ScopedIp {
    pub fn valid(self) -> bool {
        match self.ip {
            IpAddr::V4(_) => self.scope_id == 0,
            IpAddr::V6(ip) => !ip.is_unicast_link_local() || self.scope_id != 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdapterAddress {
    pub address: ScopedIp,
    pub prefix_len: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub key: AdapterKey,
    pub system_name: String,
    pub friendly_name: String,
    pub description: String,
    pub ipv4_index: u32,
    pub ipv6_index: u32,
    pub if_type: u32,
    pub oper_status: i32,
    pub mtu: u32,
    pub transmit_bps: u64,
    pub receive_bps: u64,
    pub physical_address: Vec<u8>,
    pub addresses: Vec<AdapterAddress>,
    pub gateways: Vec<ScopedIp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteQuery {
    pub destination: ScopedIp,
    pub source: Option<ScopedIp>,
    pub adapter: Option<AdapterKey>,
}

/// OS route snapshot, not packet-level evidence of egress or presence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteContext {
    pub adapter: AdapterKey,
    pub interface_index: u32,
    pub source: ScopedIp,
    pub destination: ScopedIp,
    pub next_hop: Option<ScopedIp>,
    pub route_metric: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextError {
    InvalidAddress,
    AmbiguousSource,
    AdapterNotFound,
    SourceNotAssigned,
    RouteMismatch,
    Capacity,
    Native(u32),
    InvalidNativeData,
}

/// Resolve explicit constraints without guessing among duplicate addresses.
pub fn select_source_adapter(
    adapters: &[Adapter],
    query: RouteQuery,
) -> Result<Option<&Adapter>, ContextError> {
    if !query.destination.valid()
        || query.destination.ip.is_unspecified()
        || query.source.is_some_and(|source| {
            !source.valid()
                || source.ip.is_unspecified()
                || source.ip.is_ipv4() != query.destination.ip.is_ipv4()
        })
    {
        return Err(ContextError::InvalidAddress);
    }
    let Some(key) = query.adapter else {
        let Some(source) = query.source else {
            return Ok(None);
        };
        let mut matches = adapters
            .iter()
            .filter(|adapter| adapter.addresses.iter().any(|a| a.address == source));
        let first = matches.next().ok_or(ContextError::SourceNotAssigned)?;
        if matches.next().is_some() {
            return Err(ContextError::AmbiguousSource);
        }
        return Ok(Some(first));
    };
    let mut matches = adapters.iter().filter(|adapter| adapter.key == key);
    let adapter = matches.next().ok_or(ContextError::AdapterNotFound)?;
    if matches.next().is_some() {
        return Err(ContextError::RouteMismatch);
    }
    if query
        .source
        .is_some_and(|source| !adapter.addresses.iter().any(|a| a.address == source))
    {
        return Err(ContextError::SourceNotAssigned);
    }
    Ok(Some(adapter))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ContextKey {
    adapter: AdapterKey,
    source: ScopedIp,
    next_hop: Option<ScopedIp>,
}

/// One registry per discovery session; no hash-derived or recycled IDs.
/// Distinct unresolved observations are never implicitly merged.
pub struct ContextRegistry {
    resolved: HashMap<ContextKey, NetworkContextId>,
    next: u64,
    limit: u64,
}

impl ContextRegistry {
    pub fn new(limit: u64) -> Self {
        Self {
            resolved: HashMap::new(),
            next: 0,
            limit,
        }
    }

    fn allocate(&mut self) -> Result<u64, ContextError> {
        if self.next >= self.limit {
            return Err(ContextError::Capacity);
        }
        let id = self.next;
        self.next += 1;
        Ok(id)
    }

    pub fn host_key(&mut self, route: RouteContext) -> Result<HostKey, ContextError> {
        if !route.source.valid()
            || !route.destination.valid()
            || route.source.ip.is_unspecified()
            || route.destination.ip.is_unspecified()
            || route.source.ip.is_ipv4() != route.destination.ip.is_ipv4()
            || route.adapter.luid == 0
            || route.interface_index == 0
            || (matches!(route.destination.ip, IpAddr::V6(ip) if ip.is_unicast_link_local())
                && route.destination.scope_id != route.interface_index)
            || (matches!(route.source.ip, IpAddr::V6(ip) if ip.is_unicast_link_local())
                && route.source.scope_id != route.interface_index)
            || route.next_hop.is_some_and(|hop| {
                !hop.valid()
                    || hop.ip.is_unspecified()
                    || hop.ip.is_ipv4() != route.destination.ip.is_ipv4()
            })
        {
            return Err(ContextError::InvalidAddress);
        }
        let key = ContextKey {
            adapter: route.adapter,
            source: route.source,
            next_hop: route.next_hop,
        };
        let network = if let Some(id) = self.resolved.get(&key) {
            *id
        } else {
            let id = NetworkContextId::Resolved(self.allocate()?);
            self.resolved.insert(key, id);
            id
        };
        Ok(HostKey {
            network,
            address: route.destination.ip,
        })
    }

    pub fn unresolved(&mut self, address: IpAddr) -> Result<HostKey, ContextError> {
        Ok(HostKey {
            network: NetworkContextId::Unresolved(self.allocate()?),
            address,
        })
    }
}
