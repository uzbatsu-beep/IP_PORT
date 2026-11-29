use std::net::IpAddr;

/// Caller allocates a fresh ID for each discovery session; never reuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(pub u64);

/// Resolved and unresolved contexts never compare equal. The coordinator must
/// allocate distinct unresolved IDs when their provenance cannot be equated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NetworkContextId {
    Resolved(u64),
    Unresolved(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HostKey {
    pub network: NetworkContextId,
    pub address: IpAddr,
}

/// Stable inside one session; independent of table order and endpoint indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HostId {
    pub(crate) session: SessionId,
    pub(crate) index: usize,
}

impl HostId {
    pub fn session(self) -> SessionId {
        self.session
    }
}
