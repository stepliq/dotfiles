use super::Rpc;
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct HttpRpc {
    base: String,
    agent: ureq::Agent,
}

impl HttpRpc {
    pub fn new(base: impl Into<String>) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(3)))
            .build()
            .into();
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            agent,
        }
    }

    pub fn open_docs(&self) -> Result<()> {
        let url = format!("{}/", self.base);
        let status = std::process::Command::new("xdg-open").arg(&url).status();
        match status {
            Ok(s) if s.success() => Ok(()),
            _ => Err(anyhow!("could not open {url} (is xdg-open available?)")),
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.base, path.trim_start_matches('/'))
    }

    fn get_json(&self, path: &str) -> Result<Value> {
        let url = self.endpoint(path);
        let mut resp = self
            .agent
            .get(&url)
            .call()
            .with_context(|| format!("GET {url}"))?;
        resp.body_mut()
            .read_json::<Value>()
            .with_context(|| format!("decode JSON from {url}"))
    }

    fn post_args(&self, path: &str, args: &[&str]) -> Result<ureq::http::Response<ureq::Body>> {
        let url = self.endpoint(path);
        let body = json!({ "args": args, "kwargs": {} });
        self.agent
            .post(&url)
            .header("Content-Type", "application/json")
            .send_json(&body)
            .with_context(|| format!("POST {path} {args:?}"))
    }
}

impl Rpc for HttpRpc {
    fn base_url(&self) -> &str {
        &self.base
    }

    fn get_property(&self) -> Result<Value> {
        self.get_json("__rpc__/get_property")
    }

    fn get_path(&self, path: &[&str]) -> Result<Value> {
        let mut resp = self.post_args("__rpc__/get_property", path)?;
        resp.body_mut()
            .read_json::<Value>()
            .context("decode get_path JSON")
    }

    fn set_property(&self, path: &[&str]) -> Result<()> {
        let _ = self.post_args("__rpc__/set_property", path)?;
        Ok(())
    }

    fn shortcut(&self, name: &str) -> Result<String> {
        let url = self.endpoint(name);
        let mut resp = self
            .agent
            .get(&url)
            .call()
            .with_context(|| format!("GET shortcut {name}"))?;
        let text = resp
            .body_mut()
            .read_to_string()
            .context("read shortcut body")?;
        Ok(text.trim().to_string())
    }

    fn list_shortcuts(&self) -> Result<Value> {
        self.get_json("list_shortcuts")
    }
}
