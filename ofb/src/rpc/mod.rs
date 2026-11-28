mod client;
mod mock;

pub use client::HttpRpc;
pub use mock::MockRpc;

use crate::domain::Snapshot;
use anyhow::Result;
use serde_json::Value;

pub trait Rpc {
    fn base_url(&self) -> &str;
    fn get_property(&self) -> Result<Value>;
    fn get_path(&self, path: &[&str]) -> Result<Value>;
    fn set_property(&self, path: &[&str]) -> Result<()>;
    fn shortcut(&self, name: &str) -> Result<String>;
    fn list_shortcuts(&self) -> Result<Value>;

    fn snapshot(&self) -> Result<Snapshot> {
        Ok(Snapshot::from_value(self.get_property()?))
    }
}
