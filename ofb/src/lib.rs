//! OpenFreebuds RPC helper library.

pub mod cli;
pub mod domain;
pub mod format;
pub mod gui;
pub mod rpc;
pub mod service;

pub use domain::Snapshot;
pub use rpc::{HttpRpc, Rpc};
pub use service::DeviceService;

pub const DEFAULT_RPC: &str = "http://127.0.0.1:19823";
