//! Session-scoped host observations, independent of port results and GUI.
mod evidence;
mod identity;
mod store;

pub use evidence::{CacheState, Evidence, EvidenceAggregate, MacAddress, Method, Presence};
pub use identity::{HostId, HostKey, NetworkContextId, SessionId};
pub use store::{HostRecord, HostStore, Limits, ObserveError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiscoveryMode {
    Hosts,
    Ports,
    #[default]
    Combined,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PortScope {
    #[default]
    AllTargets,
    DetectedOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscoverySettings {
    pub mode: DiscoveryMode,
    pub port_scope: PortScope,
    pub neighbor_cache: bool,
    pub active_neighbors: bool,
    pub icmp_echo: bool,
    pub port_evidence: bool,
    pub ptr: bool,
    pub oui: bool,
}

impl Default for DiscoverySettings {
    fn default() -> Self {
        Self {
            mode: DiscoveryMode::Combined,
            port_scope: PortScope::AllTargets,
            neighbor_cache: true,
            active_neighbors: true,
            icmp_echo: true,
            port_evidence: true,
            ptr: true,
            oui: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_defaults() {
        let settings = DiscoverySettings::default();
        assert_eq!(settings.mode, DiscoveryMode::Combined);
        assert_eq!(settings.port_scope, PortScope::AllTargets);
        assert!(settings.neighbor_cache && settings.active_neighbors);
        assert!(settings.icmp_echo && settings.port_evidence);
        assert!(settings.ptr && settings.oui);
    }
}
