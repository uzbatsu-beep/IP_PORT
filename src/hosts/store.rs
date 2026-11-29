use std::collections::HashMap;

use super::{Evidence, EvidenceAggregate, HostId, HostKey, Presence, SessionId};

/// Initial engineering limits; not new performance timing gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub hosts: usize,
    pub evidence_per_host: usize,
    pub evidence_total: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            hosts: 65_536,
            evidence_per_host: 64,
            evidence_total: 262_144,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObserveError {
    InvalidEvidence,
    HostLimit,
    PerHostEvidenceLimit,
    TotalEvidenceLimit,
}

#[derive(Debug)]
pub struct HostRecord {
    id: HostId,
    key: HostKey,
    first_seen: u64,
    last_seen: u64,
    evidence: HashMap<Evidence, EvidenceAggregate>,
}

impl HostRecord {
    pub fn id(&self) -> HostId {
        self.id
    }

    pub fn key(&self) -> HostKey {
        self.key
    }

    pub fn first_seen(&self) -> u64 {
        self.first_seen
    }

    pub fn last_seen(&self) -> u64 {
        self.last_seen
    }

    pub fn evidence(&self) -> &HashMap<Evidence, EvidenceAggregate> {
        &self.evidence
    }

    pub fn presence(&self) -> Presence {
        let keys = self.evidence.keys();
        if keys.clone().any(Evidence::active_response) {
            Presence::Responsive
        } else if keys
            .clone()
            .any(|e| matches!(e, Evidence::NeighborCache { .. }))
        {
            Presence::CacheObserved
        } else if keys.clone().any(|e| matches!(e, Evidence::Unreachable(_))) {
            Presence::Unreachable
        } else if keys.clone().any(|e| matches!(e, Evidence::NoResponse(_))) {
            Presence::NoResponse
        } else {
            Presence::NotTested
        }
    }

    /// A discrepancy, not proof of duplicate IP or two physical devices.
    pub fn mac_conflict(&self) -> bool {
        let mut macs = self.evidence.keys().filter_map(Evidence::mac);
        macs.next()
            .is_some_and(|first| macs.any(|other| first != other))
    }
}

/// Single owner of host observations. Does not own or manufacture endpoints.
/// Replacing the store requires a fresh SessionId allocated by the coordinator.
pub struct HostStore {
    session: SessionId,
    limits: Limits,
    records: Vec<HostRecord>,
    index: HashMap<HostKey, usize>,
    revision: u64,
    evidence_total: usize,
    rejected: u64,
}

impl HostStore {
    pub fn new(session: SessionId, limits: Limits) -> Self {
        Self {
            session,
            limits,
            records: Vec::new(),
            index: HashMap::new(),
            revision: 0,
            evidence_total: 0,
            rejected: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn rejected(&self) -> u64 {
        self.rejected
    }

    pub fn evidence_total(&self) -> usize {
        self.evidence_total
    }

    pub fn records(&self) -> &[HostRecord] {
        &self.records
    }

    pub fn find(&self, key: HostKey) -> Option<HostId> {
        self.index.get(&key).map(|&index| self.records[index].id)
    }

    pub fn resolve(&self, id: HostId) -> Option<&HostRecord> {
        if id.session != self.session {
            return None;
        }
        self.records.get(id.index)
    }

    fn reject(&mut self, error: ObserveError) -> Result<HostId, ObserveError> {
        self.rejected = self.rejected.saturating_add(1);
        Err(error)
    }

    /// A rejected observation never creates a partial record or overwrites
    /// existing evidence. Duplicate aggregates remain writable at capacity.
    pub fn observe(
        &mut self,
        key: HostKey,
        evidence: Evidence,
        at: u64,
    ) -> Result<HostId, ObserveError> {
        if !evidence.valid() {
            return self.reject(ObserveError::InvalidEvidence);
        }
        let existing = self.index.get(&key).copied();
        let duplicate = existing
            .is_some_and(|index| self.records[index].evidence.contains_key(&evidence));
        if existing.is_none() && self.records.len() >= self.limits.hosts {
            return self.reject(ObserveError::HostLimit);
        }
        if !duplicate {
            let count = existing.map_or(0, |index| self.records[index].evidence.len());
            if count >= self.limits.evidence_per_host {
                return self.reject(ObserveError::PerHostEvidenceLimit);
            }
            if self.evidence_total >= self.limits.evidence_total {
                return self.reject(ObserveError::TotalEvidenceLimit);
            }
        }
        let index = match existing {
            Some(index) => index,
            None => {
                let index = self.records.len();
                let id = HostId {
                    session: self.session,
                    index,
                };
                self.records.push(HostRecord {
                    id,
                    key,
                    first_seen: at,
                    last_seen: at,
                    evidence: HashMap::new(),
                });
                self.index.insert(key, index);
                index
            }
        };
        let record = &mut self.records[index];
        record.first_seen = record.first_seen.min(at);
        record.last_seen = record.last_seen.max(at);
        record
            .evidence
            .entry(evidence)
            .and_modify(|aggregate| aggregate.observe(at))
            .or_insert_with(|| EvidenceAggregate::new(at));
        if !duplicate {
            self.evidence_total += 1;
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(record.id)
    }
}
