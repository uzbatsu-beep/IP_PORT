//! Staged network discovery backend; no automatic scan activation.
mod active;
mod context;
mod coordinator;
#[cfg(any(windows, test))]
mod frames;
mod neighbors;
mod npcap;

#[cfg(windows)]
pub mod windows;

pub use context::{
    Adapter, AdapterAddress, AdapterKey, ContextError, ContextRegistry, RouteContext, RouteQuery,
    ScopedIp, select_source_adapter,
};

pub use coordinator::{CoordinatorError, DiscoveryCoordinator, ObservationTarget, SessionState};

pub use neighbors::{
    CacheObservation, NeighborError, NeighborOmissions, NeighborSnapshot, apply_neighbor,
};
#[cfg(windows)]
pub use npcap::NpcapRuntime;
pub use npcap::{CaptureCapability, CaptureDevice, NpcapError, match_capture_device};

pub use active::{ActiveError, ActiveOutcome, ActiveRequest, apply_active};
