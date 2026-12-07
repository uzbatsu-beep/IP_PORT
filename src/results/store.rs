//! Single owner of immutable scan observations and derived row text.
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;

use crate::scanner::{PortState, ScanResult};

pub const MAX_STORED_RESULTS: usize = 100_000;

/// A session-scoped observation identity, independent of display order.
/// Distinct repeated observations of the same IP/port receive distinct IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EndpointId {
    generation: u64,
    index: usize,
}

#[derive(Clone, Debug)]
pub struct ResultRow {
    pub raw: ScanResult,
    pub ip_text: String,
    pub port_text: String,
    pub protocol_text: &'static str,
    pub state_text: &'static str,
    pub latency_text: String,
}

impl ResultRow {
    fn from_result(raw: ScanResult) -> Self {
        let ip_text = raw.ip.to_string();
        let port_text = raw.port.to_string();
        let protocol_text = raw.protocol.as_str();
        let state_text = raw.state.as_str();
        let latency_text = if raw.state == PortState::OpenFiltered {
            "—".to_owned()
        } else {
            format!("{:.2} ms", raw.rtt.as_secs_f64() * 1000.0)
        };
        Self {
            raw,
            ip_text,
            port_text,
            protocol_text,
            state_text,
            latency_text,
        }
    }

    pub(crate) fn matches_lowercase_query(&self, query_lower: &str) -> bool {
        query_lower.is_empty()
            || contains_ascii_case_insensitive(&self.ip_text, query_lower)
            || self.port_text.contains(query_lower)
            || contains_ascii_case_insensitive(self.protocol_text, query_lower)
            || contains_ascii_case_insensitive(self.state_text, query_lower)
            || contains_ascii_case_insensitive(&self.raw.service, query_lower)
            || self
                .raw
                .banner
                .as_ref()
                .is_some_and(|banner| contains_ascii_case_insensitive(banner, query_lower))
    }
}

pub(crate) fn contains_ascii_case_insensitive(haystack: &str, needle_lower: &str) -> bool {
    let needle = needle_lower.as_bytes();
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.as_bytes();
    if needle.len() > hay.len() {
        return false;
    }
    hay.windows(needle.len()).any(|window| {
        window
            .iter()
            .zip(needle.iter())
            .all(|(h, n)| h.to_ascii_lowercase() == *n)
    })
}

/// Index and summary of retained observations for one IP in the current session.
/// Observations, including repeated endpoints, remain owned by ResultsStore.
#[derive(Default)]
pub struct HostObservations {
    pub indices: Vec<usize>,
    pub open: usize,
    pub open_filtered: usize,
    pub min_rtt: Option<Duration>,
}

impl HostObservations {
    fn insert(&mut self, index: usize, observation: &ScanResult) {
        self.indices.push(index);
        match observation.state {
            PortState::Open => {
                self.open += 1;
                self.min_rtt = Some(
                    self.min_rtt
                        .map_or(observation.rtt, |rtt| rtt.min(observation.rtt)),
                );
            }
            PortState::OpenFiltered => self.open_filtered += 1,
        }
    }
}

#[derive(Default)]
pub struct ResultsStore {
    rows: Vec<ResultRow>,
    by_host: HashMap<IpAddr, HostObservations>,
    generation: u64,
    revision: u64,
    dropped: usize,
}

impl ResultsStore {
    pub fn insert(&mut self, observation: ScanResult) -> Option<EndpointId> {
        if self.rows.len() >= MAX_STORED_RESULTS {
            self.dropped = self.dropped.saturating_add(1);
            return None;
        }
        let id = EndpointId {
            generation: self.generation,
            index: self.rows.len(),
        };
        self.by_host
            .entry(observation.ip)
            .or_default()
            .insert(id.index, &observation);
        self.rows.push(ResultRow::from_result(observation));
        self.revision = self
            .revision
            .checked_add(1)
            .expect("result revision overflow");
        Some(id)
    }

    pub fn clear(&mut self) {
        self.rows.clear();
        self.by_host.clear();
        self.dropped = 0;
        self.generation = self
            .generation
            .checked_add(1)
            .expect("result generation overflow");
        self.revision = self
            .revision
            .checked_add(1)
            .expect("result revision overflow");
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn dropped(&self) -> usize {
        self.dropped
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn id_at(&self, index: usize) -> Option<EndpointId> {
        (index < self.rows.len()).then_some(EndpointId {
            generation: self.generation,
            index,
        })
    }

    /// Resolve a session-scoped identity to a current storage index, never a table position.
    pub fn index_of(&self, id: EndpointId) -> Option<usize> {
        (id.generation == self.generation && id.index < self.rows.len()).then_some(id.index)
    }

    pub fn resolve(&self, id: EndpointId) -> Option<&ScanResult> {
        self.index_of(id).map(|index| &self.rows[index].raw)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = &ScanResult> {
        self.rows.iter().map(|row| &row.raw)
    }

    pub fn host_observations(&self, ip: IpAddr) -> Option<&HostObservations> {
        self.by_host.get(&ip)
    }

    pub fn rows(&self) -> &[ResultRow] {
        &self.rows
    }

    /// Export takes an owned snapshot once, never a second live result store.
    pub fn snapshot(&self) -> Vec<ScanResult> {
        self.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;

    fn observation(port: u16) -> ScanResult {
        ScanResult::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            port,
            "http",
            Duration::from_millis(2),
        )
    }

    #[test]
    fn host_index_counts_all_observations_and_excludes_silent_rtt() {
        let mut store = ResultsStore::default();
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let mut silent = observation(161);
        silent.state = PortState::OpenFiltered;
        silent.rtt = Duration::ZERO;
        store.insert(silent).unwrap();
        store.insert(observation(80)).unwrap();
        store.insert(observation(80)).unwrap();
        let mut other = observation(443);
        other.ip = "2001:db8::1".parse().unwrap();
        store.insert(other).unwrap();
        let host = store.host_observations(ip).unwrap();
        assert_eq!(host.indices, [0, 1, 2]);
        assert_eq!((host.open, host.open_filtered), (2, 1));
        assert_eq!(host.min_rtt, Some(Duration::from_millis(2)));
        assert_eq!(
            store
                .host_observations("2001:db8::1".parse().unwrap())
                .unwrap()
                .indices,
            [3]
        );
        store.clear();
        assert!(store.host_observations(ip).is_none());
        store.insert(observation(443)).unwrap();
        assert_eq!(store.host_observations(ip).unwrap().indices, [0]);
    }

    #[test]
    fn ids_are_stable_and_repeated_observations_are_distinct() {
        let mut store = ResultsStore::default();
        let first = store.insert(observation(80)).unwrap();
        let second = store.insert(observation(80)).unwrap();
        assert_ne!(first, second);
        for _ in 0..2000 {
            store.insert(observation(443)).unwrap();
        }
        assert_eq!(store.id_at(0), Some(first));
        assert_eq!(store.resolve(first).unwrap().port, 80);
        assert_eq!(store.resolve(second).unwrap().port, 80);
        assert_eq!(store.revision(), 2002);
        assert!(store.id_at(store.len()).is_none());
    }

    #[test]
    fn clear_invalidates_old_ids_even_when_index_is_reused() {
        let mut store = ResultsStore::default();
        let old = store.insert(observation(80)).unwrap();
        let revision = store.revision();
        store.clear();
        assert!(store.is_empty());
        assert!(store.revision() > revision);
        assert!(store.resolve(old).is_none());
        let new = store.insert(observation(443)).unwrap();
        assert_ne!(old, new);
        assert!(store.resolve(old).is_none());
        assert_eq!(store.resolve(new).unwrap().port, 443);
    }

    #[test]
    fn saturation_and_snapshot_preserve_order_and_revision() {
        let mut store = ResultsStore::default();
        for index in 0..MAX_STORED_RESULTS {
            store.insert(observation((index % 100 + 1) as u16)).unwrap();
        }
        let revision = store.revision();
        assert!(store.insert(observation(443)).is_none());
        assert_eq!(store.dropped(), 1);
        assert_eq!(store.revision(), revision);
        assert_eq!(store.len(), MAX_STORED_RESULTS);
        let host = store
            .host_observations(IpAddr::V4(Ipv4Addr::LOCALHOST))
            .unwrap();
        assert_eq!(host.indices.len(), MAX_STORED_RESULTS);
        assert_eq!(host.open, MAX_STORED_RESULTS);
        let snapshot = store.snapshot();
        assert_eq!(snapshot.len(), MAX_STORED_RESULTS);
        assert_eq!(snapshot[0].port, 1);
        assert_eq!(snapshot[MAX_STORED_RESULTS - 1].port, 100);
        store.clear();
        store.insert(observation(502)).unwrap();
        assert_eq!(store.dropped(), 0);
        assert_eq!(snapshot[0].port, 1);
        assert_eq!(store.resolve(store.id_at(0).unwrap()).unwrap().port, 502);
    }
}
