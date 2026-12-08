use std::collections::HashSet;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use tokio_util::sync::CancellationToken;

use crate::hosts::{
    DiscoverySettings, Evidence, HostId, HostKey, HostStore, Limits, ObserveError, SessionId,
};
use crate::scope::{Exclusions, resolve_scan_targets};
use crate::targets::{DEFAULT_DNS_TIMEOUT, MAX_TARGETS, TargetList};

use super::{ContextError, ContextRegistry, RouteContext};

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Preparing,
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CoordinatorError {
    SessionIdExhausted,
    WrongSession,
    Inactive(SessionState),
    Scope(String),
    OutsideScope,
    Context(ContextError),
    Store(ObserveError),
}

/// Only the coordinator issues observation targets, for an admitted address
/// and a particular session/context. Workers cannot construct arbitrary keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservationTarget {
    session: SessionId,
    key: HostKey,
}

impl ObservationTarget {
    pub fn session(self) -> SessionId {
        self.session
    }

    pub fn key(self) -> HostKey {
        self.key
    }
}

/// Single-owner session boundary. No probes or scheduling policy in C.1.
/// Later workers return typed observations to this owner; they do not mutate
/// the HostStore directly.
pub struct DiscoveryCoordinator {
    session: SessionId,
    state: SessionState,
    settings: DiscoverySettings,
    cancel: CancellationToken,
    started: Instant,
    targets: Vec<IpAddr>,
    admitted: HashSet<IpAddr>,
    contexts: ContextRegistry,
    hosts: HostStore,
}

impl DiscoveryCoordinator {
    pub fn new(settings: DiscoverySettings) -> Result<Self, CoordinatorError> {
        let ordering = Ordering::Relaxed;
        let mut id = NEXT_SESSION.load(ordering);
        loop {
            let Some(next) = id.checked_add(1) else {
                return Err(CoordinatorError::SessionIdExhausted);
            };
            match NEXT_SESSION.compare_exchange_weak(id, next, ordering, ordering) {
                Ok(_) => break,
                Err(actual) => id = actual,
            }
        }
        let session = SessionId(id);
        Ok(Self {
            session,
            state: SessionState::Preparing,
            settings,
            cancel: CancellationToken::new(),
            started: Instant::now(),
            targets: Vec::new(),
            admitted: HashSet::new(),
            contexts: ContextRegistry::new(MAX_TARGETS as u64),
            hosts: HostStore::new(session, Limits::default()),
        })
    }

    pub fn session(&self) -> SessionId {
        self.session
    }

    pub fn state(&self) -> SessionState {
        if matches!(self.state, SessionState::Preparing | SessionState::Running)
            && self.cancel.is_cancelled()
        {
            SessionState::Cancelled
        } else {
            self.state
        }
    }

    pub fn settings(&self) -> DiscoverySettings {
        self.settings
    }

    pub fn cancellation_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    pub fn targets(&self) -> &[IpAddr] {
        &self.targets
    }

    pub fn hosts(&self) -> &HostStore {
        &self.hosts
    }

    /// Resolve once on the worker/runtime, after explicit and DNS exclusions.
    /// No partial scope on failure or cancellation.
    pub async fn prepare(
        &mut self,
        targets: &TargetList,
        exclusions: &Exclusions,
    ) -> Result<(), CoordinatorError> {
        let state = self.state();
        if state != SessionState::Preparing {
            return Err(CoordinatorError::Inactive(state));
        }
        let resolved =
            resolve_scan_targets(targets, exclusions, DEFAULT_DNS_TIMEOUT, &self.cancel).await;
        if self.cancel.is_cancelled() {
            self.cancel();
            return Err(CoordinatorError::Inactive(SessionState::Cancelled));
        }
        let mut resolved = match resolved {
            Ok(Some(ips)) => ips,
            Err(message) => {
                self.state = SessionState::Failed;
                self.cancel.cancel();
                return Err(CoordinatorError::Scope(message));
            }
            Ok(None) => {
                self.cancel();
                return Err(CoordinatorError::Inactive(SessionState::Cancelled));
            }
        };
        let mut admitted = HashSet::new();
        resolved.retain(|ip| admitted.insert(*ip));
        if admitted.len() > MAX_TARGETS {
            self.state = SessionState::Failed;
            self.cancel.cancel();
            return Err(CoordinatorError::Scope(format!(
                "Too many targets after DNS resolution: limit is {MAX_TARGETS} addresses per scan"
            )));
        }
        if self.cancel.is_cancelled() {
            self.cancel();
            return Err(CoordinatorError::Inactive(SessionState::Cancelled));
        }
        self.admitted = admitted;
        self.targets = resolved;
        self.state = SessionState::Running;
        Ok(())
    }

    fn require_running(&self, session: SessionId) -> Result<(), CoordinatorError> {
        if session != self.session {
            return Err(CoordinatorError::WrongSession);
        }
        let state = self.state();
        if state != SessionState::Running {
            return Err(CoordinatorError::Inactive(state));
        }
        Ok(())
    }

    fn require_target(&self, session: SessionId, ip: IpAddr) -> Result<(), CoordinatorError> {
        self.require_running(session)?;
        if !self.admitted.contains(&ip) {
            return Err(CoordinatorError::OutsideScope);
        }
        Ok(())
    }

    pub fn route_target(
        &mut self,
        session: SessionId,
        route: RouteContext,
    ) -> Result<ObservationTarget, CoordinatorError> {
        self.require_target(session, route.destination.ip)?;
        let key = self
            .contexts
            .host_key(route)
            .map_err(CoordinatorError::Context)?;
        Ok(ObservationTarget { session, key })
    }

    /// Each unresolved provenance gets a separate context; no IP-only merge.
    pub fn unresolved_target(
        &mut self,
        session: SessionId,
        address: IpAddr,
    ) -> Result<ObservationTarget, CoordinatorError> {
        self.require_target(session, address)?;
        let key = self
            .contexts
            .unresolved(address)
            .map_err(CoordinatorError::Context)?;
        Ok(ObservationTarget { session, key })
    }

    /// Receipt time in monotonic session-relative milliseconds.
    pub fn observe(
        &mut self,
        target: ObservationTarget,
        evidence: Evidence,
    ) -> Result<HostId, CoordinatorError> {
        self.require_target(target.session, target.key.address)?;
        let at = self.started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
        self.hosts
            .observe(target.key, evidence, at)
            .map_err(CoordinatorError::Store)
    }

    pub fn complete(&mut self, session: SessionId) -> Result<(), CoordinatorError> {
        self.require_running(session)?;
        self.state = SessionState::Completed;
        self.cancel.cancel();
        Ok(())
    }

    pub fn fail(&mut self, session: SessionId) -> Result<(), CoordinatorError> {
        self.require_running(session)?;
        self.state = SessionState::Failed;
        self.cancel.cancel();
        Ok(())
    }

    pub fn cancel(&mut self) {
        if matches!(self.state, SessionState::Preparing | SessionState::Running) {
            self.state = SessionState::Cancelled;
            self.cancel.cancel();
        }
    }
}

impl Drop for DiscoveryCoordinator {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::{AdapterKey, ScopedIp};
    use crate::hosts::{DiscoveryMode, Method, PortScope, Presence};

    fn ip(value: &str) -> IpAddr {
        value.parse().unwrap()
    }

    fn route(address: IpAddr, luid: u64) -> RouteContext {
        RouteContext {
            adapter: AdapterKey {
                compartment: 1,
                luid,
            },
            interface_index: 12,
            source: ScopedIp {
                ip: ip("192.0.2.100"),
                scope_id: 0,
            },
            destination: ScopedIp {
                ip: address,
                scope_id: 0,
            },
            next_hop: None,
            route_metric: 1,
        }
    }

    async fn prepared() -> DiscoveryCoordinator {
        let mut session = DiscoveryCoordinator::new(DiscoverySettings::default()).unwrap();
        let ips = vec![ip("192.0.2.1"), ip("192.0.2.2"), ip("192.0.2.1")];
        session
            .prepare(
                &TargetList::from_ips(ips),
                &Exclusions::parse("192.0.2.2").unwrap(),
            )
            .await
            .unwrap();
        session
    }

    #[tokio::test]
    async fn scoped_route_keys_and_evidence_do_not_manufacture_hosts() {
        let mut session = prepared().await;
        let id = session.session();
        assert_eq!(session.state(), SessionState::Running);
        assert_eq!(session.targets(), &[ip("192.0.2.1")]);
        assert_eq!(
            session.route_target(id, route(ip("192.0.2.2"), 1)),
            Err(CoordinatorError::OutsideScope)
        );
        assert_eq!(
            session.unresolved_target(id, ip("192.0.2.3")),
            Err(CoordinatorError::OutsideScope)
        );
        assert!(session.hosts().is_empty());
        let first = session.route_target(id, route(ip("192.0.2.1"), 1)).unwrap();
        let same = session.route_target(id, route(ip("192.0.2.1"), 1)).unwrap();
        let other = session.route_target(id, route(ip("192.0.2.1"), 2)).unwrap();
        let unresolved = session.unresolved_target(id, ip("192.0.2.1")).unwrap();
        let another = session.unresolved_target(id, ip("192.0.2.1")).unwrap();
        assert_eq!(first, same);
        assert_ne!(first, other);
        assert_ne!(first, unresolved);
        assert_ne!(unresolved, another);
        assert!(session.hosts().is_empty());
        let host = session.observe(first, Evidence::IcmpReply).unwrap();
        assert_eq!(
            session.observe(same, Evidence::NoResponse(Method::Icmp)),
            Ok(host)
        );
        assert_ne!(session.observe(other, Evidence::TcpRefused).unwrap(), host);
        assert_eq!(
            session.hosts().resolve(host).unwrap().presence(),
            Presence::Responsive
        );
        assert_eq!(session.hosts().len(), 2);
    }

    #[tokio::test]
    async fn cancellation_and_late_results_cannot_mutate_store() {
        let mut session = prepared().await;
        let id = session.session();
        let target = session.route_target(id, route(ip("192.0.2.1"), 1)).unwrap();
        let host = session.observe(target, Evidence::TcpOpen).unwrap();
        let revision = session.hosts().revision();
        session.cancellation_token().cancel();
        assert_eq!(session.state(), SessionState::Cancelled);
        assert_eq!(
            session.observe(target, Evidence::IcmpReply),
            Err(CoordinatorError::Inactive(SessionState::Cancelled))
        );
        assert_eq!(
            session.complete(id),
            Err(CoordinatorError::Inactive(SessionState::Cancelled))
        );
        assert_eq!(session.hosts().revision(), revision);
        assert!(session.hosts().resolve(host).is_some());

        let mut next = prepared().await;
        assert_ne!(id, next.session());
        assert_eq!(
            next.observe(target, Evidence::IcmpReply),
            Err(CoordinatorError::WrongSession)
        );
        assert!(next.hosts().resolve(host).is_none());
        assert!(next.hosts().is_empty());
    }

    #[tokio::test]
    async fn preparation_is_one_shot_and_failure_has_no_partial_scope() {
        let settings = DiscoverySettings {
            mode: DiscoveryMode::Hosts,
            port_scope: PortScope::DetectedOnly,
            ..DiscoverySettings::default()
        };
        let mut session = DiscoveryCoordinator::new(settings).unwrap();
        let id = session.session();
        let targets = TargetList::from_ips(vec![ip("192.0.2.1")]);
        assert_eq!(session.settings(), settings);
        assert_eq!(
            session.unresolved_target(id, ip("192.0.2.1")),
            Err(CoordinatorError::Inactive(SessionState::Preparing))
        );
        let result = session
            .prepare(&targets, &Exclusions::parse("192.0.2.1").unwrap())
            .await;
        assert!(matches!(result, Err(CoordinatorError::Scope(_))));
        assert_eq!(session.state(), SessionState::Failed);
        assert!(session.targets().is_empty());
        assert!(session.hosts().is_empty());
        assert!(session.cancellation_token().is_cancelled());
        assert_eq!(
            session.prepare(&targets, &Exclusions::default()).await,
            Err(CoordinatorError::Inactive(SessionState::Failed))
        );

        let mut cancelled = DiscoveryCoordinator::new(settings).unwrap();
        cancelled.cancel();
        assert_eq!(
            cancelled.prepare(&targets, &Exclusions::default()).await,
            Err(CoordinatorError::Inactive(SessionState::Cancelled))
        );
        assert!(cancelled.targets().is_empty());
    }

    #[tokio::test]
    async fn terminal_states_are_immutable_and_drop_signals_workers() {
        let mut session = prepared().await;
        let id = session.session();
        let target = session.route_target(id, route(ip("192.0.2.1"), 1)).unwrap();
        assert_eq!(
            session
                .prepare(&TargetList::default(), &Exclusions::default())
                .await,
            Err(CoordinatorError::Inactive(SessionState::Running))
        );
        session.complete(id).unwrap();
        session.cancel();
        assert_eq!(session.state(), SessionState::Completed);
        assert_eq!(
            session.observe(target, Evidence::TcpOpen),
            Err(CoordinatorError::Inactive(SessionState::Completed))
        );
        assert_eq!(
            session.fail(id),
            Err(CoordinatorError::Inactive(SessionState::Completed))
        );

        let mut failed = prepared().await;
        failed.fail(failed.session()).unwrap();
        assert_eq!(failed.state(), SessionState::Failed);
        assert!(failed.cancellation_token().is_cancelled());

        let running = prepared().await;
        let cancel = running.cancellation_token();
        drop(running);
        assert!(cancel.is_cancelled());
    }
}
