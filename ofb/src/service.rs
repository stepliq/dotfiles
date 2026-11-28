use crate::domain::{as_bool, AncMode, EqPreset, LatencyAction, QualityPref, Snapshot};
use crate::format;
use crate::rpc::Rpc;
use anyhow::{bail, Result};
use serde_json::Value;

pub struct DeviceService<R: Rpc> {
    rpc: R,
}

impl<R: Rpc> DeviceService<R> {
    pub fn new(rpc: R) -> Self {
        Self { rpc }
    }

    pub fn rpc(&self) -> &R {
        &self.rpc
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        self.rpc.snapshot()
    }

    pub fn status_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(&self.rpc.get_property()?)?)
    }

    pub fn show_battery(&self) -> Result<String> {
        Ok(format::battery(&self.snapshot()?))
    }

    pub fn show_anc(&self) -> Result<String> {
        Ok(format::anc(&self.snapshot()?))
    }

    pub fn set_anc(&self, mode: AncMode) -> Result<String> {
        self.rpc.set_property(&["anc", "mode", mode.as_rpc()])?;
        Ok(format!("anc={mode}"))
    }

    pub fn show_eq(&self) -> Result<String> {
        Ok(format::eq(&self.snapshot()?))
    }

    pub fn set_eq(&self, preset: EqPreset) -> Result<String> {
        self.rpc
            .set_property(&["sound", "equalizer_preset", preset.as_rpc()])?;
        Ok(format!("eq={preset}"))
    }

    pub fn show_quality(&self) -> Result<String> {
        Ok(format::quality(&self.snapshot()?))
    }

    pub fn set_quality(&self, pref: QualityPref) -> Result<String> {
        self.rpc
            .set_property(&["sound", "quality_preference", pref.as_rpc()])?;
        Ok(format!("quality={pref}"))
    }

    pub fn show_latency(&self) -> Result<String> {
        Ok(format::latency(&self.snapshot()?))
    }

    pub fn set_latency(&self, action: LatencyAction) -> Result<String> {
        match action {
            LatencyAction::On => {
                self.rpc.set_property(&["config", "low_latency", "true"])?;
                Ok("latency=on".into())
            }
            LatencyAction::Off => {
                self.rpc.set_property(&["config", "low_latency", "false"])?;
                Ok("latency=off".into())
            }
            LatencyAction::Toggle => {
                let cur = self.rpc.get_path(&["config", "low_latency"])?;
                let on = as_bool(&cur).unwrap_or(false);
                let next = if on { "false" } else { "true" };
                self.rpc.set_property(&["config", "low_latency", next])?;
                Ok(if on {
                    "latency=off".into()
                } else {
                    "latency=on".into()
                })
            }
            LatencyAction::EnableShortcut => {
                let out = self.rpc.shortcut("enable_low_latency")?;
                Ok(if out.is_empty() { "ok".into() } else { out })
            }
        }
    }

    pub fn show_dual(&self) -> Result<String> {
        Ok(format::dual(&self.snapshot()?))
    }

    pub fn list_actions(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(&self.rpc.list_shortcuts()?)?)
    }

    pub fn run_shortcut(&self, name: &str) -> Result<String> {
        if name.is_empty() {
            bail!("missing shortcut name");
        }
        let out = self.rpc.shortcut(name)?;
        Ok(if out.is_empty() { "ok".into() } else { out })
    }

    pub fn watch_line(&self) -> Result<String> {
        Ok(format::watch_line(&self.snapshot()?))
    }

    pub fn raw_property(&self) -> Result<Value> {
        self.rpc.get_property()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpc::MockRpc;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn service() -> DeviceService<MockRpc> {
        DeviceService::new(MockRpc::with_property(json!({
            "battery": {"global": 50, "is_charging": false},
            "anc": {"mode": "normal", "mode_options": "normal,cancellation,awareness"},
            "sound": {
                "equalizer_preset": "equalizer_preset_default",
                "equalizer_preset_options": "equalizer_preset_default,equalizer_preset_treble",
                "quality_preference": "sqp_connectivity",
                "quality_preference_options": "sqp_connectivity,sqp_quality"
            },
            "config": {"low_latency": "false"},
            "dual_connect": {"enabled": "true", "preferred_device": "", "devices": "{}"}
        })))
    }

    #[test]
    fn set_anc_and_toggle_latency() {
        let svc = service();
        assert_eq!(svc.set_anc(AncMode::Cancellation).unwrap(), "anc=cancellation");
        assert_eq!(svc.set_latency(LatencyAction::Toggle).unwrap(), "latency=on");
        assert_eq!(svc.set_latency(LatencyAction::Toggle).unwrap(), "latency=off");
        assert_eq!(svc.set_eq(EqPreset::Treble).unwrap(), "eq=treble");
        assert_eq!(
            svc.set_quality(QualityPref::Quality).unwrap(),
            "quality=quality"
        );

        let sets = svc.rpc().sets();
        assert!(sets.iter().any(|p| p == &["anc".to_string(), "mode".into(), "cancellation".into()]));
    }
}
