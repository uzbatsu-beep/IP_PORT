//! Shared scan scope and staged discovery contracts.
//! New discovery methods are not activated in the GUI by C.1.
pub mod discovery;
pub mod hosts;
#[path = "scanner/scope.rs"]
pub mod scope;
#[path = "scanner/targets.rs"]
pub mod targets;
