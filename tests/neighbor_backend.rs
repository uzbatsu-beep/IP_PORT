use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};

use ip_port_scanner::discovery::{
    Adapter, AdapterKey, CacheObservation, CaptureDevice, ContextRegistry, NeighborError,
    NpcapError, RouteContext, ScopedIp, apply_neighbor, match_capture_device,
};
use ip_port_scanner::hosts::{CacheState, HostStore, Limits, MacAddress, Presence, SessionId};

fn ip(last: u8) -> ScopedIp {
    ScopedIp {
        ip: IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)),
        scope_id: 0,
    }
}

fn adapter() -> Adapter {
    Adapter {
        key: AdapterKey {
            compartment: 1,
            luid: 9,
        },
        system_name: "{12345678-1234-1234-1234-123456789ABC}".into(),
        friendly_name: "Ethernet".into(),
        description: String::new(),
        ipv4_index: 3,
        ipv6_index: 3,
        if_type: 6,
        oper_status: 1,
        mtu: 1500,
        transmit_bps: 0,
        receive_bps: 0,
        physical_address: vec![],
        addresses: vec![],
        gateways: vec![],
    }
}

#[test]
fn npcap_adapter_mapping_is_exact_and_unique() {
    let adapter = adapter();
    let device = CaptureDevice {
        name: format!(r"\Device\NPF_{}", adapter.system_name.to_ascii_lowercase()),
        description: "Unrelated friendly name".into(),
    };
    assert_eq!(
        match_capture_device(&adapter, std::slice::from_ref(&device)),
        Ok(&device)
    );
    assert_eq!(
        match_capture_device(&adapter, &[]),
        Err(NpcapError::AdapterNotFound)
    );
    assert_eq!(
        match_capture_device(&adapter, &[device.clone(), device]),
        Err(NpcapError::AmbiguousAdapter)
    );
}

#[test]
fn cache_can_create_host_without_open_port_and_never_claim_active_response()
-> Result<(), NeighborError> {
    let mac = MacAddress::new([0, 1, 2, 3, 4, 5]).ok_or(NeighborError::RouteMismatch)?;
    let observation = CacheObservation {
        adapter: adapter().key,
        interface_index: 3,
        address: ip(10),
        mac,
        state: CacheState::Stale,
    };
    let route = RouteContext {
        adapter: observation.adapter,
        interface_index: observation.interface_index,
        source: ip(20),
        destination: observation.address,
        next_hop: None,
        route_metric: 1,
    };
    let targets = HashSet::from([ip(10).ip]);
    let exclusions = HashSet::new();
    let mut contexts = ContextRegistry::new(8);
    let mut hosts = HostStore::new(SessionId(1), Limits::default());
    let result = apply_neighbor(
        observation,
        route,
        &targets,
        &exclusions,
        &mut contexts,
        &mut hosts,
        1,
    );
    assert!(result.is_ok());
    assert_eq!(hosts.len(), 1);
    assert_eq!(hosts.records()[0].presence(), Presence::CacheObserved);
    let wrong_route = RouteContext {
        next_hop: Some(ip(1)),
        ..route
    };
    assert_eq!(
        apply_neighbor(
            observation,
            wrong_route,
            &targets,
            &exclusions,
            &mut contexts,
            &mut hosts,
            2
        ),
        Err(NeighborError::RouteMismatch)
    );
    let other_adapter = RouteContext {
        adapter: AdapterKey {
            luid: 10,
            ..route.adapter
        },
        ..route
    };
    assert_eq!(
        apply_neighbor(
            observation,
            other_adapter,
            &targets,
            &exclusions,
            &mut contexts,
            &mut hosts,
            2
        ),
        Err(NeighborError::RouteMismatch)
    );
    assert_eq!(
        apply_neighbor(
            observation,
            route,
            &targets,
            &targets,
            &mut contexts,
            &mut hosts,
            2
        ),
        Err(NeighborError::OutsideScope)
    );
    assert_eq!(hosts.len(), 1);
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_cache_query_is_read_only() -> Result<(), ip_port_scanner::discovery::ContextError> {
    use ip_port_scanner::discovery::windows;
    let adapters = windows::adapters()?;
    let snapshot = windows::neighbors(&adapters)?;
    assert_eq!(snapshot.omitted, snapshot.omissions.total());
    for observation in snapshot.observations {
        assert!(observation.address.valid());
        assert!(adapters.iter().any(|a| a.key == observation.adapter));
    }
    Ok(())
}
