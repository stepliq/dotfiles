//! Local playback detection via PulseAudio/PipeWire (`pactl`).
//!
//! OpenFreebuds dual_connect.playing is often stale/false even while this
//! machine is actively routing audio to the headset.

use crate::domain::Snapshot;
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct LocalPlayback {
    pub sink_name: String,
    pub sink_desc: String,
    pub apps: Vec<String>,
    pub active: bool,
}

impl LocalPlayback {
    pub fn detect() -> Option<Self> {
        let sinks = Command::new("pactl")
            .args(["list", "sinks"])
            .output()
            .ok()?;
        if !sinks.status.success() {
            return None;
        }
        let sinks_txt = String::from_utf8_lossy(&sinks.stdout);
        let default_sink = default_sink_name();
        let bt = find_bluetooth_sink(&sinks_txt, default_sink.as_deref())?;

        let inputs = Command::new("pactl")
            .args(["list", "sink-inputs"])
            .output()
            .ok()?;
        let inputs_txt = String::from_utf8_lossy(&inputs.stdout);
        let apps = active_apps_on_sink(&inputs_txt, &bt.index);

        let active = bt.running || !apps.is_empty();
        Some(Self {
            sink_name: bt.name,
            sink_desc: bt.desc,
            apps,
            active,
        })
    }

    pub fn label(&self, snap: &Snapshot) -> String {
        if !self.active {
            return "no active stream".into();
        }
        let apps = if self.apps.is_empty() {
            None
        } else {
            Some(self.apps.join(", "))
        };
        let host = host_name();
        let local_dev = snap
            .dual_devices()
            .into_iter()
            .find(|d| {
                d.connected == Some(true)
                    && host
                        .as_ref()
                        .map(|h| d.name.eq_ignore_ascii_case(h))
                        .unwrap_or(false)
            })
            .map(|d| d.name);

        match (local_dev, apps) {
            (Some(dev), Some(apps)) => format!("▶ {dev} · {apps}"),
            (Some(dev), None) => format!("▶ {dev} · headset audio"),
            (None, Some(apps)) => format!("▶ {} · {apps}", short_sink(&self.sink_desc)),
            (None, None) => format!("▶ {}", short_sink(&self.sink_desc)),
        }
    }
}

/// Prefer OpenFreebuds dual_connect.playing; fall back to local PipeWire.
pub fn playback_label(snap: &Snapshot, local: Option<&LocalPlayback>) -> String {
    let rpc = snap.playing_names();
    if !rpc.is_empty() {
        return format!("▶ {}", rpc.join(", "));
    }
    if let Some(local) = local.filter(|l| l.active) {
        return local.label(snap);
    }
    "no active stream".into()
}

pub fn watch_playing(snap: &Snapshot, local: Option<&LocalPlayback>) -> String {
    let rpc = snap.playing_names();
    if !rpc.is_empty() {
        return rpc.join(",");
    }
    let Some(local) = local.filter(|l| l.active) else {
        return "-".into();
    };
    if !local.apps.is_empty() {
        return format!("local:{}", local.apps.join("+"));
    }
    format!("local:{}", short_sink(&local.sink_desc))
}

struct BtSink {
    index: String,
    name: String,
    desc: String,
    running: bool,
}

fn default_sink_name() -> Option<String> {
    let out = Command::new("pactl")
        .args(["get-default-sink"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn is_bluetooth_sink(name: &str, desc: &str) -> bool {
    let d = desc.to_ascii_lowercase();
    name.contains("bluez")
        || d.contains("freelace")
        || d.contains("freebuds")
        || d.contains("huawei")
        || d.contains("honor")
}

fn find_bluetooth_sink(sinks_txt: &str, default_sink: Option<&str>) -> Option<BtSink> {
    let mut candidates = Vec::new();
    for block in sinks_txt.split("Sink #") {
        let Some(index) = block.lines().next().map(str::trim) else {
            continue;
        };
        if index.is_empty() || !index.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Some(name) = prop(block, "Name:") else {
            continue;
        };
        let desc = prop(block, "Description:").unwrap_or_else(|| name.clone());
        if !is_bluetooth_sink(&name, &desc) {
            continue;
        }
        let state = prop(block, "State:").unwrap_or_default();
        candidates.push(BtSink {
            index: index.to_string(),
            name,
            desc,
            running: state.eq_ignore_ascii_case("RUNNING"),
        });
    }
    if candidates.is_empty() {
        return None;
    }
    if let Some(def) = default_sink {
        if let Some(pos) = candidates.iter().position(|c| c.name == def) {
            return Some(candidates.swap_remove(pos));
        }
    }
    if let Some(pos) = candidates.iter().position(|c| c.running) {
        return Some(candidates.swap_remove(pos));
    }
    candidates.into_iter().next()
}

fn active_apps_on_sink(inputs_txt: &str, sink_index: &str) -> Vec<String> {
    let mut apps = Vec::new();
    for block in inputs_txt.split("Sink Input #") {
        let sink = prop(block, "Sink:");
        let corked = prop(block, "Corked:").unwrap_or_else(|| "yes".into());
        if sink.as_deref() != Some(sink_index) {
            continue;
        }
        if !corked.eq_ignore_ascii_case("no") {
            continue;
        }
        let app = prop(block, "application.name")
            .or_else(|| prop(block, "application.process.binary"))
            .unwrap_or_else(|| "app".into());
        let media = prop(block, "media.name").unwrap_or_default();
        if is_noise_app(&app, &media) {
            continue;
        }
        let label = short_app(&app);
        if !apps.iter().any(|a| a == &label) {
            apps.push(label);
        }
    }
    apps
}

fn prop(block: &str, key: &str) -> Option<String> {
    for line in block.lines() {
        let line = line.trim();
        if key.ends_with(':') {
            if let Some(rest) = line.strip_prefix(key) {
                return Some(rest.trim().trim_matches('"').to_string());
            }
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                return Some(v.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

fn is_noise_app(app: &str, _media: &str) -> bool {
    let a = app.to_ascii_lowercase();
    a.contains("dr.web") || a.contains("speech-dispatcher") || a.contains("orca")
}

fn short_app(app: &str) -> String {
    app.split(['/', ' '])
        .next()
        .unwrap_or(app)
        .trim()
        .to_string()
}

fn short_sink(desc: &str) -> String {
    desc.replace("HUAWEI ", "")
        .replace("Honor ", "")
}

fn host_name() -> Option<String> {
    let out = Command::new("uname").arg("-n").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sink_input_props() {
        let block = r#"
            Sink: 677
            Corked: no
                application.name = "Firefox"
                media.name = "YouTube"
        "#;
        assert_eq!(prop(block, "Sink:").as_deref(), Some("677"));
        assert_eq!(prop(block, "Corked:").as_deref(), Some("no"));
        assert_eq!(prop(block, "application.name").as_deref(), Some("Firefox"));
        let apps = active_apps_on_sink(&format!("Sink Input #1{block}"), "677");
        assert_eq!(apps, vec!["Firefox".to_string()]);
    }

    #[test]
    fn filters_drweb_noise() {
        let block = r#"
            Sink: 677
            Corked: no
                application.name = "Dr.Web for Linux"
                media.name = "Sound"
        "#;
        let apps = active_apps_on_sink(&format!("Sink Input #1{block}"), "677");
        assert!(apps.is_empty());
    }

    #[test]
    fn picks_default_bluez_sink() {
        let sinks = r#"
Sink #63
	State: SUSPENDED
	Name: alsa_output.pci-speaker
	Description: Speaker
Sink #677
	State: RUNNING
	Name: bluez_output.18_90_67_34_E0_B4.1
	Description: HUAWEI FreeLace Pro 2
"#;
        let bt = find_bluetooth_sink(sinks, Some("bluez_output.18_90_67_34_E0_B4.1")).unwrap();
        assert_eq!(bt.index, "677");
        assert!(bt.running);
    }
}
