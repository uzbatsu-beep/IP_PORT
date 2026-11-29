//! Evidence is typed; no inferred physical identity or synthetic port rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    Arp,
    Ndp,
    Icmp,
    Tcp,
    Udp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CacheState {
    Reachable,
    Stale,
    Delay,
    Probe,
    Permanent,
    Other,
}

/// Valid unicast MAC; LAA remains valid evidence, but not an IEEE vendor claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MacAddress([u8; 6]);

impl MacAddress {
    pub fn new(bytes: [u8; 6]) -> Option<Self> {
        (bytes != [0; 6] && bytes[0] & 1 == 0).then_some(Self(bytes))
    }

    pub fn octets(self) -> [u8; 6] {
        self.0
    }

    pub fn locally_administered(self) -> bool {
        self.0[0] & 2 != 0
    }
}

impl std::fmt::Display for MacAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c, d, e, g] = self.0;
        write!(f, "{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{g:02X}")
    }
}

/// Port details remain in ResultsStore. These are host-level aggregates.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Evidence {
    ArpReply(MacAddress),
    NdpReply(MacAddress),
    NeighborCache { mac: MacAddress, state: CacheState },
    IcmpReply,
    TcpOpen,
    TcpRefused,
    UdpResponse,
    NoResponse(Method),
    Unreachable(Method),
    PtrName(String),
}

impl Evidence {
    pub fn active_response(&self) -> bool {
        matches!(
            self,
            Self::ArpReply(_)
                | Self::NdpReply(_)
                | Self::IcmpReply
                | Self::TcpOpen
                | Self::TcpRefused
                | Self::UdpResponse
        )
    }

    pub fn mac(&self) -> Option<MacAddress> {
        match self {
            Self::ArpReply(mac) | Self::NdpReply(mac) | Self::NeighborCache { mac, .. } => {
                Some(*mac)
            }
            _ => None,
        }
    }

    pub(crate) fn valid(&self) -> bool {
        match self {
            Self::PtrName(name) => {
                !name.trim().is_empty() && name.len() <= 1024 && !name.contains('\0')
            }
            _ => true,
        }
    }
}

/// Timestamps are coordinator-defined monotonic milliseconds in this session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceAggregate {
    pub first_seen: u64,
    pub last_seen: u64,
    pub count: u64,
}

impl EvidenceAggregate {
    pub(crate) fn new(at: u64) -> Self {
        Self {
            first_seen: at,
            last_seen: at,
            count: 1,
        }
    }

    pub(crate) fn observe(&mut self, at: u64) {
        self.first_seen = self.first_seen.min(at);
        self.last_seen = self.last_seen.max(at);
        self.count = self.count.saturating_add(1);
    }
}

/// Session evidence summary, not a real-time online/offline assertion.
/// Positive responses dominate later timeouts; details retain both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    NotTested,
    NoResponse,
    Unreachable,
    CacheObserved,
    Responsive,
}
