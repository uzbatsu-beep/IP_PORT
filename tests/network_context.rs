use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use ip_port_scanner::discovery::{
    Adapter, AdapterAddress, AdapterKey, ContextError, ContextRegistry, RouteContext, RouteQuery,
    ScopedIp, select_source_adapter,
};
use ip_port_scanner::hosts::{Evidence, HostStore, Limits, SessionId};

fn ipv4(last: u8) -> ScopedIp {
    ScopedIp {
        ip: IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)),
        scope_id: 0,
    }
}

fn adapter(luid: u64) -> Adapter {
    Adapter {
        key: AdapterKey {
            compartment: 1,
            luid,
        },
        system_name: String::new(),
        friendly_name: String::new(),
        description: String::new(),
        ipv4_index: 2,
        ipv6_index: 2,
        if_type: 6,
        oper_status: 1,
        mtu: 1500,
        transmit_bps: 1_000_000_000,
        receive_bps: 1_000_000_000,
        physical_address: vec![0, 1, 2, 3, 4, 5],
        addresses: vec![AdapterAddress {
            address: ipv4(20),
            prefix_len: 24,
        }],
        gateways: vec![],
    }
}

fn route(luid: u64) -> RouteContext {
    RouteContext {
        adapter: adapter(luid).key,
        interface_index: 2,
        source: ipv4(20),
        destination: ipv4(10),
        next_hop: None,
        route_metric: 10,
    }
}

#[test]
fn explicit_source_is_never_guessed_across_adapters() {
    let adapters = [adapter(1), adapter(2)];
    let mut query = RouteQuery {
        destination: ipv4(10),
        source: Some(ipv4(20)),
        adapter: None,
    };
    assert_eq!(
        select_source_adapter(&adapters, query),
        Err(ContextError::AmbiguousSource)
    );
    query.adapter = Some(adapters[1].key);
    assert_eq!(select_source_adapter(&adapters, query), Ok(Some(&adapters[1])));
    query.source = Some(ipv4(30));
    assert_eq!(
        select_source_adapter(&adapters, query),
        Err(ContextError::SourceNotAssigned)
    );
}

#[test]
fn route_context_preserves_host_identity_and_capacity() -> Result<(), ContextError> {
    let mut contexts = ContextRegistry::new(4);
    let first = contexts.host_key(route(1))?;
    assert_eq!(contexts.host_key(route(1))?, first);
    let second = contexts.host_key(route(2))?;
    assert_ne!(first, second);
    let unresolved = contexts.unresolved(first.address)?;
    assert_ne!(unresolved, first);
    assert_ne!(contexts.unresolved(first.address)?, unresolved);
    assert_eq!(
        contexts.unresolved(first.address),
        Err(ContextError::Capacity)
    );
    assert_eq!(contexts.host_key(route(1))?, first);

    let mut hosts = HostStore::new(SessionId(1), Limits::default());
    assert!(hosts.observe(first, Evidence::IcmpReply, 1).is_ok());
    assert!(hosts.observe(second, Evidence::IcmpReply, 1).is_ok());
    assert_eq!(hosts.len(), 2);
    Ok(())
}

#[test]
fn ipv6_link_local_requires_zone_and_family_match() {
    let destination = ScopedIp {
        ip: IpAddr::V6(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 1)),
        scope_id: 0,
    };
    let mut query = RouteQuery {
        destination,
        source: None,
        adapter: None,
    };
    assert_eq!(
        select_source_adapter(&[], query),
        Err(ContextError::InvalidAddress)
    );
    query.destination.scope_id = 2;
    assert_eq!(select_source_adapter(&[], query), Ok(None));
    query.source = Some(ipv4(20));
    assert_eq!(
        select_source_adapter(&[], query),
        Err(ContextError::InvalidAddress)
    );
}

#[cfg(windows)]
#[test]
fn native_adapter_query_is_read_only() -> Result<(), ContextError> {
    let adapters = ip_port_scanner::discovery::windows::adapters()?;
    for adapter in adapters {
        assert_ne!(adapter.key.luid, 0);
        for address in adapter.addresses {
            assert!(address.address.valid());
        }
    }
    Ok(())
}
