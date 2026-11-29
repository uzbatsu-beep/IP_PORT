//! Read-only network context foundation. No scan or capture activation here.
mod context;

#[cfg(windows)]
pub mod windows;

pub use context::{
    Adapter, AdapterAddress, AdapterKey, ContextError, ContextRegistry, RouteContext, RouteQuery,
    ScopedIp, select_source_adapter,
};
