use std::collections::HashSet;
use std::net::IpAddr;

use crate::hosts::{CacheState, Evidence, HostId, HostStore, MacAddress, ObserveError};

use super::{AdapterKey, ContextError, ContextRegistry, RouteContext, ScopedIp};

/// A native cache observation, not evidence of a fresh active response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheObservation {
    pub adapter: AdapterKey,
    pub interface_index: u32,
    pub address: ScopedIp,
    pub mac: MacAddress,
    pub state: CacheState,
}

#[derive(Debug, Default)]
pub struct NeighborOmissions {
    pub unsupported_state: usize,
    pub undecodable_address: usize,
    pub adapter_not_found: usize,
    pub ambiguous_adapter: usize,
    pub invalid_address: usize,
    pub invalid_mac_length: usize,
    pub invalid_mac: usize,
}

impl NeighborOmissions {
    pub fn total(&self) -> usize {
        self.unsupported_state
            + self.undecodable_address
            + self.adapter_not_found
            + self.ambiguous_adapter
            + self.invalid_address
            + self.invalid_mac_length
            + self.invalid_mac
    }
}

#[derive(Debug, Default)]
pub struct NeighborSnapshot {
    pub observations: Vec<CacheObservation>,
    pub omitted: usize,
    pub omissions: NeighborOmissions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeighborError {
    OutsideScope,
    RouteMismatch,
    Context(ContextError),
    Store(ObserveError),
}

/// The caller supplies the existing resolved scope and exclusions, and an OS
/// route snapshot for this exact destination. Never attach a gateway MAC to
/// a routed destination. No network calls, no synthetic endpoints.
pub fn apply_neighbor(
    observation: CacheObservation,
    route: RouteContext,
    targets: &HashSet<IpAddr>,
    exclusions: &HashSet<IpAddr>,
    contexts: &mut ContextRegistry,
    hosts: &mut HostStore,
    at: u64,
) -> Result<HostId, NeighborError> {
    if !targets.contains(&observation.address.ip) || exclusions.contains(&observation.address.ip) {
        return Err(NeighborError::OutsideScope);
    }
    if observation.adapter != route.adapter
        || observation.interface_index != route.interface_index
        || observation.address != route.destination
        || observation.address.ip.is_multicast()
        || observation.address.ip == IpAddr::V4(std::net::Ipv4Addr::BROADCAST)
        || route.next_hop.is_some()
    {
        return Err(NeighborError::RouteMismatch);
    }
    let key = contexts.host_key(route).map_err(NeighborError::Context)?;
    hosts
        .observe(
            key,
            Evidence::NeighborCache {
                mac: observation.mac,
                state: observation.state,
            },
            at,
        )
        .map_err(NeighborError::Store)
}

#[cfg(windows)]
pub(super) mod native {
    use std::ptr;

    use windows_sys::Win32::Foundation::ERROR_NOT_FOUND;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIpNetTable2, MIB_IPNET_TABLE2,
    };
    use windows_sys::Win32::Networking::WinSock::AF_UNSPEC;

    use crate::discovery::{Adapter, windows};

    use super::*;

    const MAX_ROWS: usize = 262_144;

    struct Table(*mut MIB_IPNET_TABLE2);

    impl Drop for Table {
        fn drop(&mut self) {
            // SAFETY: the successful IP Helper call allocated this table.
            unsafe { FreeMibTable(self.0.cast()) };
        }
    }

    pub fn read(adapters: &[Adapter]) -> Result<NeighborSnapshot, ContextError> {
        let mut table = ptr::null_mut();
        // SAFETY: writable output pointer; API owns the returned allocation.
        let status = unsafe { GetIpNetTable2(AF_UNSPEC, &mut table) };
        if status == ERROR_NOT_FOUND {
            if !table.is_null() {
                drop(Table(table));
            }
            return Ok(NeighborSnapshot::default());
        }
        if status != 0 {
            return Err(ContextError::Native(status));
        }
        if table.is_null() {
            return Err(ContextError::InvalidNativeData);
        }
        let owner = Table(table);
        // SAFETY: successful API call initializes the header.
        let count = unsafe { (*owner.0).NumEntries as usize };
        if count == 0 {
            return Ok(NeighborSnapshot::default());
        }
        if count > MAX_ROWS {
            return Err(ContextError::Capacity);
        }
        // SAFETY: the API provides count aligned rows, alive until owner drops.
        let rows = unsafe { std::slice::from_raw_parts((*owner.0).Table.as_ptr(), count) };
        let mut snapshot = NeighborSnapshot::default();
        for row in rows {
            let state = match row.State {
                2 => CacheState::Probe,
                3 => CacheState::Delay,
                4 => CacheState::Stale,
                5 => CacheState::Reachable,
                6 => CacheState::Permanent,
                _ => {
                    snapshot.omissions.unsupported_state += 1;
                    continue;
                }
            };
            let Some(address) = windows::decode(&row.Address) else {
                snapshot.omissions.undecodable_address += 1;
                continue;
            };
            // SAFETY: native row initializes InterfaceLuid.
            let luid = unsafe { row.InterfaceLuid.Value };
            let mut matched = adapters.iter().filter(|a| {
                a.key.luid == luid
                    && row.InterfaceIndex != 0
                    && row.InterfaceIndex
                        == if address.ip.is_ipv4() {
                            a.ipv4_index
                        } else {
                            a.ipv6_index
                        }
            });
            let Some(adapter) = matched.next() else {
                snapshot.omissions.adapter_not_found += 1;
                continue;
            };
            let address = windows::normalize_scope(address, adapter.ipv6_index);
            if matched.next().is_some() {
                snapshot.omissions.ambiguous_adapter += 1;
                continue;
            }
            if !address.valid() || address.ip.is_unspecified() || address.ip.is_multicast() {
                snapshot.omissions.invalid_address += 1;
                continue;
            }
            if row.PhysicalAddressLength != 6 {
                snapshot.omissions.invalid_mac_length += 1;
                continue;
            }
            let mut bytes = [0; 6];
            bytes.copy_from_slice(&row.PhysicalAddress[..6]);
            let Some(mac) = MacAddress::new(bytes) else {
                snapshot.omissions.invalid_mac += 1;
                continue;
            };
            snapshot.observations.push(CacheObservation {
                adapter: adapter.key,
                interface_index: row.InterfaceIndex,
                address,
                mac,
                state,
            });
        }
        snapshot.omitted = snapshot.omissions.total();
        Ok(snapshot)
    }
}
