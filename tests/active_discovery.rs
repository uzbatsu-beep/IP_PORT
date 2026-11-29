use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};

use ip_port_scanner::discovery::{
    ActiveError, ActiveOutcome, ActiveRequest, Adapter, AdapterAddress, AdapterKey,
    ContextRegistry, RouteContext, ScopedIp, apply_active,
};
use ip_port_scanner::hosts::{HostStore, Limits, MacAddress, Presence, SessionId};

fn ip(last: u8) -> ScopedIp {
    ScopedIp {
        ip: IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)),
        scope_id: 0,
    }
}

fn fixture() -> (Adapter, RouteContext) {
    let adapter = Adapter {
        key: AdapterKey {
            compartment: 1,
            luid: 1,
        },
        system_name: String::new(),
        friendly_name: String::new(),
        description: String::new(),
        ipv4_index: 3,
        ipv6_index: 3,
        if_type: 6,
        oper_status: 1,
        mtu: 1500,
        transmit_bps: 0,
        receive_bps: 0,
        physical_address: vec![0, 1, 2, 3, 4, 5],
        addresses: vec![AdapterAddress {
            address: ip(20),
            prefix_len: 24,
        }],
        gateways: vec![],
    };
    let route = RouteContext {
        adapter: adapter.key,
        interface_index: 3,
        source: ip(20),
        destination: ip(10),
        next_hop: None,
        route_metric: 1,
    };
    (adapter, route)
}

#[test]
fn scope_and_on_link_constraints_fail_closed() {
    let (adapter, route) = fixture();
    let targets = HashSet::from([ip(10).ip, ip(255).ip, ip(20).ip]);
    let empty = HashSet::new();
    assert_eq!(
        ActiveRequest::new(&adapter, route, &empty, &empty),
        Err(ActiveError::OutsideScope)
    );
    assert_eq!(
        ActiveRequest::new(&adapter, route, &targets, &targets),
        Err(ActiveError::OutsideScope)
    );
    let routed = RouteContext {
        next_hop: Some(ip(1)),
        ..route
    };
    assert_eq!(
        ActiveRequest::new(&adapter, routed, &targets, &empty),
        Err(ActiveError::RouteMismatch)
    );
    for destination in [ip(255), ip(20)] {
        let invalid = RouteContext {
            destination,
            ..route
        };
        assert_eq!(
            ActiveRequest::new(&adapter, invalid, &targets, &empty),
            Err(ActiveError::InvalidTarget)
        );
    }
}

#[test]
fn cancelled_and_timeout_are_not_positive_evidence() -> Result<(), ActiveError> {
    let (adapter, route) = fixture();
    let req = ActiveRequest::new(
        &adapter,
        route,
        &HashSet::from([ip(10).ip]),
        &HashSet::new(),
    )?;
    let mut contexts = ContextRegistry::new(4);
    let mut hosts = HostStore::new(SessionId(1), Limits::default());
    assert_eq!(
        apply_active(req, ActiveOutcome::Cancelled, &mut contexts, &mut hosts, 1)?,
        None
    );
    assert!(hosts.is_empty());
    let id = apply_active(req, ActiveOutcome::TimedOut, &mut contexts, &mut hosts, 2)?;
    assert_eq!(
        id.and_then(|id| hosts.resolve(id)).map(|r| r.presence()),
        Some(Presence::NoResponse)
    );
    let remote = MacAddress::new([0, 7, 8, 9, 10, 11]).ok_or(ActiveError::InvalidMac)?;
    assert_eq!(
        apply_active(
            req,
            ActiveOutcome::Reply(remote),
            &mut contexts,
            &mut hosts,
            3
        )?,
        id
    );
    assert_eq!(
        id.and_then(|id| hosts.resolve(id)).map(|r| r.presence()),
        Some(Presence::Responsive)
    );
    Ok(())
}
