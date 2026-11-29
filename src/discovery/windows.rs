//! Windows IP Helper queries. Call from a worker, never the UI frame loop.
use std::ffi::CStr;
use std::mem::size_of;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_NO_DATA};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_GATEWAYS, GetAdaptersAddresses, GetBestInterfaceEx, GetBestRoute2,
    IP_ADAPTER_ADDRESSES_LH, MIB_IPFORWARD_ROW2,
};
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6, SOCKADDR_INET, SOCKET_ADDRESS,
};

use super::{
    Adapter, AdapterAddress, AdapterKey, ContextError, RouteContext, RouteQuery, ScopedIp,
    select_source_adapter,
};

const MAX_BUFFER: usize = 16 * 1024 * 1024;

fn decode_socket(address: &SOCKET_ADDRESS) -> Option<ScopedIp> {
    if address.lpSockaddr.is_null() || address.iSockaddrLength < 2 {
        return None;
    }
    // SAFETY: IP Helper owns the sockaddr until its output buffer is dropped.
    // The reported length and family select the valid layout.
    unsafe {
        match (*address.lpSockaddr).sa_family {
            AF_INET if address.iSockaddrLength as usize >= size_of::<SOCKADDR_IN>() => {
                let v4 = &*address.lpSockaddr.cast::<SOCKADDR_IN>();
                Some(ScopedIp {
                    ip: IpAddr::V4(Ipv4Addr::from(v4.sin_addr.S_un.S_addr.to_ne_bytes())),
                    scope_id: 0,
                })
            }
            AF_INET6 if address.iSockaddrLength as usize >= size_of::<SOCKADDR_IN6>() => {
                let v6 = &*address.lpSockaddr.cast::<SOCKADDR_IN6>();
                Some(ScopedIp {
                    ip: IpAddr::V6(Ipv6Addr::from(v6.sin6_addr.u.Byte)),
                    scope_id: v6.Anonymous.sin6_scope_id,
                })
            }
            _ => None,
        }
    }
}

fn encode(address: ScopedIp) -> SOCKADDR_INET {
    match address.ip {
        IpAddr::V4(ip) => {
            let mut v4 = SOCKADDR_IN {
                sin_family: AF_INET,
                ..Default::default()
            };
            v4.sin_addr.S_un.S_addr = u32::from_ne_bytes(ip.octets());
            SOCKADDR_INET { Ipv4: v4 }
        }
        IpAddr::V6(ip) => {
            let mut v6 = SOCKADDR_IN6 {
                sin6_family: AF_INET6,
                ..Default::default()
            };
            v6.sin6_addr.u.Byte = ip.octets();
            v6.Anonymous.sin6_scope_id = address.scope_id;
            SOCKADDR_INET { Ipv6: v6 }
        }
    }
}

pub(super) fn decode(address: &SOCKADDR_INET) -> Option<ScopedIp> {
    // SAFETY: The initialized family discriminates the sockaddr union.
    unsafe {
        match address.si_family {
            AF_INET => Some(ScopedIp {
                ip: IpAddr::V4(Ipv4Addr::from(
                    address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes(),
                )),
                scope_id: 0,
            }),
            AF_INET6 => Some(ScopedIp {
                ip: IpAddr::V6(Ipv6Addr::from(address.Ipv6.sin6_addr.u.Byte)),
                scope_id: address.Ipv6.Anonymous.sin6_scope_id,
            }),
            _ => None,
        }
    }
}

pub(super) fn normalize_scope(mut address: ScopedIp, index: u32) -> ScopedIp {
    if matches!(address.ip, IpAddr::V6(ip) if ip.is_unicast_link_local()) && address.scope_id == 0 {
        address.scope_id = index;
    }
    address
}

/// Read-only enumeration, bounded retries for adapter changes.
/// Returns owned data; no pointers escape the API buffer.
pub fn adapters() -> Result<Vec<Adapter>, ContextError> {
    let mut bytes = 15_360_u32;
    for _ in 0..3 {
        if bytes == 0 || bytes as usize > MAX_BUFFER {
            return Err(ContextError::InvalidNativeData);
        }
        // IP_ADAPTER_ADDRESSES_LH has at most 8-byte alignment on Windows x64.
        let mut buffer = vec![0_u64; (bytes as usize).div_ceil(size_of::<u64>())];
        let head = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: Aligned buffer is writable for at least bytes bytes. On
        // success Windows provides a linked list valid for this allocation.
        let code = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_UNSPEC),
                GAA_FLAG_INCLUDE_GATEWAYS,
                ptr::null(),
                head,
                &mut bytes,
            )
        };
        if code == ERROR_BUFFER_OVERFLOW {
            continue;
        }
        if code == ERROR_NO_DATA {
            return Ok(Vec::new());
        }
        if code != 0 {
            return Err(ContextError::Native(code));
        }
        let mut result = Vec::new();
        let mut current = head;
        // SAFETY: Successful GetAdaptersAddresses guarantees valid linked
        // records, socket addresses and NUL-terminated strings in the buffer.
        // All reads finish before the buffer is dropped.
        unsafe {
            while let Some(row) = current.as_ref() {
                let ipv6_index = row.Ipv6IfIndex;
                let mut addresses = Vec::new();
                let mut unicast = row.FirstUnicastAddress;
                while let Some(entry) = unicast.as_ref() {
                    if let Some(address) = decode_socket(&entry.Address) {
                        let address = normalize_scope(address, ipv6_index);
                        let max = if address.ip.is_ipv4() { 32 } else { 128 };
                        if address.valid() && entry.OnLinkPrefixLength <= max {
                            addresses.push(AdapterAddress {
                                address,
                                prefix_len: entry.OnLinkPrefixLength,
                            });
                        }
                    }
                    unicast = entry.Next;
                }
                let mut gateways = Vec::new();
                let mut gateway = row.FirstGatewayAddress;
                while let Some(entry) = gateway.as_ref() {
                    if let Some(address) = decode_socket(&entry.Address) {
                        gateways.push(normalize_scope(address, ipv6_index));
                    }
                    gateway = entry.Next;
                }
                let system_name = if row.AdapterName.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(row.AdapterName.cast())
                        .to_string_lossy()
                        .into_owned()
                };
                let physical_len =
                    (row.PhysicalAddressLength as usize).min(row.PhysicalAddress.len());
                result.push(Adapter {
                    key: AdapterKey {
                        compartment: row.CompartmentId,
                        luid: row.Luid.Value,
                    },
                    system_name,
                    friendly_name: wide_string(row.FriendlyName),
                    description: wide_string(row.Description),
                    ipv4_index: row.Anonymous1.Anonymous.IfIndex,
                    ipv6_index,
                    if_type: row.IfType,
                    oper_status: row.OperStatus,
                    mtu: row.Mtu,
                    transmit_bps: row.TransmitLinkSpeed,
                    receive_bps: row.ReceiveLinkSpeed,
                    physical_address: row.PhysicalAddress[..physical_len].to_vec(),
                    addresses,
                    gateways,
                });
                current = row.Next;
            }
        }
        return Ok(result);
    }
    Err(ContextError::Native(ERROR_BUFFER_OVERFLOW))
}

/// Caller guarantees a valid NUL-terminated UTF-16 string from IP Helper.
unsafe fn wide_string(value: *const u16) -> String {
    if value.is_null() {
        return String::new();
    }
    // SAFETY: The caller holds the native buffer and the string is terminated.
    unsafe {
        let mut len = 0;
        while *value.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(value, len))
    }
}

/// Query the current OS route for a target using a fresh adapter snapshot.
/// Auto uses GetBestInterfaceEx, followed by GetBestRoute2 for that interface.
/// Explicit adapter/source constraints are checked against the returned route.
pub fn best_route(adapters: &[Adapter], query: RouteQuery) -> Result<RouteContext, ContextError> {
    let selected = select_source_adapter(adapters, query)?;
    let destination = encode(query.destination);
    let source = query.source.map(encode);
    let mut index = if let Some(adapter) = selected {
        if query.destination.ip.is_ipv4() {
            adapter.ipv4_index
        } else {
            adapter.ipv6_index
        }
    } else {
        0
    };
    if selected.is_none() {
        // SAFETY: destination is initialized and index is a writable out-param.
        let code = unsafe { GetBestInterfaceEx(ptr::from_ref(&destination).cast(), &mut index) };
        if code != 0 {
            return Err(ContextError::Native(code));
        }
    }
    if index == 0 {
        return Err(ContextError::AdapterNotFound);
    }
    let mut route = MIB_IPFORWARD_ROW2::default();
    let mut best_source = SOCKADDR_INET::default();
    // SAFETY: All input addresses and output storage are initialized. The
    // interface index is nonzero, and optional source remains alive.
    let code = unsafe {
        GetBestRoute2(
            ptr::null(),
            index,
            source.as_ref().map_or(ptr::null(), ptr::from_ref),
            &destination,
            0,
            &mut route,
            &mut best_source,
        )
    };
    if code != 0 {
        return Err(ContextError::Native(code));
    }
    // SAFETY: Successful route query initializes InterfaceLuid.
    let luid = unsafe { route.InterfaceLuid.Value };
    let mut matches = adapters.iter().filter(|adapter| {
        adapter.key.luid == luid
            && if query.destination.ip.is_ipv4() {
                adapter.ipv4_index == route.InterfaceIndex
            } else {
                adapter.ipv6_index == route.InterfaceIndex
            }
    });
    let adapter = matches.next().ok_or(ContextError::AdapterNotFound)?;
    if matches.next().is_some()
        || route.InterfaceIndex != index
        || selected.is_some_and(|expected| expected.key != adapter.key)
    {
        return Err(ContextError::RouteMismatch);
    }
    let source = normalize_scope(
        decode(&best_source).ok_or(ContextError::InvalidNativeData)?,
        adapter.ipv6_index,
    );
    if !source.valid()
        || source.ip.is_unspecified()
        || source.ip.is_ipv4() != query.destination.ip.is_ipv4()
        || query.source.is_some_and(|expected| expected != source)
        || !adapter.addresses.iter().any(|a| a.address == source)
    {
        return Err(ContextError::RouteMismatch);
    }
    if matches!(query.destination.ip, IpAddr::V6(ip) if ip.is_unicast_link_local())
        && query.destination.scope_id != adapter.ipv6_index
    {
        return Err(ContextError::RouteMismatch);
    }
    let next_hop = normalize_scope(
        decode(&route.NextHop).ok_or(ContextError::InvalidNativeData)?,
        adapter.ipv6_index,
    );
    Ok(RouteContext {
        adapter: adapter.key,
        interface_index: route.InterfaceIndex,
        source,
        destination: query.destination,
        next_hop: (!next_hop.ip.is_unspecified()).then_some(next_hop),
        route_metric: route.Metric,
    })
}

/// Read-only neighbor snapshot, independent of Npcap and port results.
pub fn neighbors(adapters: &[Adapter]) -> Result<super::NeighborSnapshot, ContextError> {
    super::neighbors::native::read(adapters)
}
