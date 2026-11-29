//! Read-only network context foundation. No scan or capture activation here.
mod context;
mod neighbors;
mod npcap;

#[cfg(windows)]
pub mod windows;

pub use context::{
    Adapter, AdapterAddress, AdapterKey, ContextError, ContextRegistry, RouteContext, RouteQuery,
    ScopedIp, select_source_adapter,
};

pub use neighbors::{CacheObservation, NeighborError, NeighborSnapshot, apply_neighbor};
#[cfg(windows)]
pub use npcap::NpcapRuntime;
pub use npcap::{CaptureCapability, CaptureDevice, NpcapError, match_capture_device};
