use ip_port_scanner::hosts::{
    CacheState, Evidence, HostKey, HostStore, Limits, MacAddress, Method, NetworkContextId,
    ObserveError, Presence, SessionId,
};
use std::net::{IpAddr, Ipv4Addr};

fn key(network: NetworkContextId, last: u8) -> HostKey {
    HostKey {
        network,
        address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)),
    }
}

fn store() -> HostStore {
    HostStore::new(SessionId(1), Limits::default())
}

#[test]
fn context_and_session_identity_are_independent() -> Result<(), ObserveError> {
    let mut store = store();
    let a = key(NetworkContextId::Resolved(1), 10);
    let b = key(NetworkContextId::Resolved(2), 10);
    let c = key(NetworkContextId::Unresolved(1), 10);
    let d = key(NetworkContextId::Unresolved(2), 10);
    let first = store.observe(a, Evidence::IcmpReply, 10)?;
    for k in [b, c, d] {
        assert_ne!(first, store.observe(k, Evidence::TcpRefused, 11)?);
    }
    assert_eq!(store.len(), 4);
    assert_eq!(store.find(a), Some(first));
    assert_eq!(store.observe(a, Evidence::TcpOpen, 12)?, first);
    let next = HostStore::new(SessionId(2), Limits::default());
    assert!(next.resolve(first).is_none());
    Ok(())
}

#[test]
fn responses_and_timeouts_are_not_conflated() -> Result<(), ObserveError> {
    let mut store = store();
    let k = key(NetworkContextId::Resolved(1), 1);
    let id = store.observe(k, Evidence::PtrName("plc.example".into()), 1)?;
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::NotTested)
    );
    store.observe(k, Evidence::NoResponse(Method::Udp), 2)?;
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::NoResponse)
    );
    store.observe(k, Evidence::Unreachable(Method::Icmp), 3)?;
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::Unreachable)
    );
    store.observe(k, Evidence::TcpRefused, 4)?;
    store.observe(k, Evidence::NoResponse(Method::Tcp), 5)?;
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::Responsive)
    );
    Ok(())
}

#[test]
fn cache_conflicts_and_local_mac_are_preserved() -> Result<(), ObserveError> {
    let mut store = store();
    let k = key(NetworkContextId::Resolved(1), 1);
    let Some(a) = MacAddress::new([0, 1, 2, 3, 4, 5]) else {
        return Err(ObserveError::InvalidEvidence);
    };
    let Some(b) = MacAddress::new([2, 1, 2, 3, 4, 5]) else {
        return Err(ObserveError::InvalidEvidence);
    };
    assert!(!a.locally_administered());
    assert!(b.locally_administered());
    assert!(MacAddress::new([0; 6]).is_none());
    assert!(MacAddress::new([255; 6]).is_none());
    let id = store.observe(
        k,
        Evidence::NeighborCache {
            mac: a,
            state: CacheState::Stale,
        },
        1,
    )?;
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::CacheObserved)
    );
    store.observe(k, Evidence::ArpReply(b), 2)?;
    assert_eq!(store.resolve(id).map(|r| r.mac_conflict()), Some(true));
    assert_eq!(
        store.resolve(id).map(|r| r.presence()),
        Some(Presence::Responsive)
    );
    let other = key(NetworkContextId::Resolved(1), 2);
    assert_ne!(id, store.observe(other, Evidence::ArpReply(b), 3)?);
    Ok(())
}

#[test]
fn duplicates_aggregate_and_capacity_rejection_is_explicit() -> Result<(), ObserveError> {
    let limits = Limits {
        hosts: 2,
        evidence_per_host: 2,
        evidence_total: 3,
    };
    let mut store = HostStore::new(SessionId(1), limits);
    let a = key(NetworkContextId::Resolved(1), 1);
    let b = key(NetworkContextId::Resolved(1), 2);
    let c = key(NetworkContextId::Resolved(1), 3);
    let id = store.observe(a, Evidence::TcpOpen, 20)?;
    store.observe(a, Evidence::TcpOpen, 10)?;
    store.observe(a, Evidence::IcmpReply, 30)?;
    assert_eq!(
        store.observe(a, Evidence::TcpRefused, 40),
        Err(ObserveError::PerHostEvidenceLimit)
    );
    let second = store.observe(b, Evidence::UdpResponse, 50)?;
    assert_eq!(
        store.observe(b, Evidence::IcmpReply, 60),
        Err(ObserveError::TotalEvidenceLimit)
    );
    assert_eq!(
        store.observe(c, Evidence::IcmpReply, 60),
        Err(ObserveError::HostLimit)
    );
    let before = store.revision();
    assert_eq!(
        store.observe(b, Evidence::PtrName(String::new()), 60),
        Err(ObserveError::InvalidEvidence)
    );
    assert_eq!(store.revision(), before);
    assert_eq!(store.rejected(), 4);
    assert_eq!(store.observe(b, Evidence::UdpResponse, 70)?, second);
    assert_eq!(store.evidence_total(), 3);
    let Some(record) = store.resolve(id) else {
        return Err(ObserveError::InvalidEvidence);
    };
    assert_eq!((record.first_seen(), record.last_seen()), (10, 30));
    let aggregate = record.evidence().get(&Evidence::TcpOpen);
    assert_eq!(aggregate.map(|a| a.count), Some(2));
    assert_eq!(aggregate.map(|a| a.first_seen), Some(10));
    assert_eq!(aggregate.map(|a| a.last_seen), Some(20));
    Ok(())
}
