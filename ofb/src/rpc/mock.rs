use super::Rpc;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct MockRpc {
    inner: Arc<Mutex<MockState>>,
}

#[derive(Default)]
struct MockState {
    property: Value,
    shortcuts: HashMap<String, String>,
    sets: Vec<Vec<String>>,
}

impl MockRpc {
    pub fn with_property(property: Value) -> Self {
        Self {
            inner: Arc::new(Mutex::new(MockState {
                property,
                ..Default::default()
            })),
        }
    }

    pub fn sets(&self) -> Vec<Vec<String>> {
        self.inner.lock().expect("lock").sets.clone()
    }
}

impl Rpc for MockRpc {
    fn base_url(&self) -> &str {
        "mock://ofb"
    }

    fn get_property(&self) -> Result<Value> {
        Ok(self.inner.lock().expect("lock").property.clone())
    }

    fn get_path(&self, path: &[&str]) -> Result<Value> {
        let prop = self.get_property()?;
        let mut cur = &prop;
        for key in path {
            cur = cur
                .get(key)
                .ok_or_else(|| anyhow!("missing path segment {key}"))?;
        }
        Ok(cur.clone())
    }

    fn set_property(&self, path: &[&str]) -> Result<()> {
        let mut st = self.inner.lock().expect("lock");
        st.sets.push(path.iter().map(|s| (*s).to_string()).collect());
        if path.len() < 2 {
            return Ok(());
        }
        let section = path[0];
        let key = path[1];
        let value = path.get(2).copied().unwrap_or("");
        if !st.property.is_object() {
            st.property = json!({});
        }
        let obj = st.property.as_object_mut().expect("object");
        let section_val = obj.entry(section.to_string()).or_insert_with(|| json!({}));
        if let Some(map) = section_val.as_object_mut() {
            map.insert(key.to_string(), Value::String(value.to_string()));
        }
        Ok(())
    }

    fn shortcut(&self, name: &str) -> Result<String> {
        let st = self.inner.lock().expect("lock");
        Ok(st.shortcuts.get(name).cloned().unwrap_or_default())
    }

    fn list_shortcuts(&self) -> Result<Value> {
        let st = self.inner.lock().expect("lock");
        let names: Vec<String> = st.shortcuts.keys().cloned().collect();
        Ok(Value::Array(names.into_iter().map(Value::String).collect()))
    }
}
