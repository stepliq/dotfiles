use super::coerce::{as_bool, as_i64, as_string, split_options, strip_prefix};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub raw: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualDevice {
    pub addr: String,
    pub name: String,
    pub connected: Option<bool>,
    pub playing: Option<bool>,
    pub preferred: Option<bool>,
}

impl Snapshot {
    pub fn from_value(raw: Value) -> Self {
        Self { raw }
    }

    fn obj<'a>(&'a self, key: &str) -> Option<&'a Value> {
        self.raw.get(key)
    }

    pub fn battery_pct(&self) -> Option<i64> {
        self.obj("battery")
            .and_then(|b| b.get("global"))
            .and_then(as_i64)
    }

    pub fn battery_charging(&self) -> Option<bool> {
        self.obj("battery")
            .and_then(|b| b.get("is_charging"))
            .and_then(as_bool)
    }

    pub fn anc_mode(&self) -> Option<String> {
        self.obj("anc").and_then(|a| a.get("mode")).and_then(as_string)
    }

    pub fn anc_options(&self) -> Vec<String> {
        split_options(self.obj("anc").and_then(|a| a.get("mode_options")), "")
    }

    pub fn eq_preset(&self) -> Option<String> {
        self.obj("sound")
            .and_then(|s| s.get("equalizer_preset"))
            .and_then(as_string)
            .map(|s| strip_prefix(&s, "equalizer_preset_"))
    }

    pub fn eq_options(&self) -> Vec<String> {
        split_options(
            self.obj("sound")
                .and_then(|s| s.get("equalizer_preset_options")),
            "equalizer_preset_",
        )
    }

    pub fn quality(&self) -> Option<String> {
        self.obj("sound")
            .and_then(|s| s.get("quality_preference"))
            .and_then(as_string)
            .map(|s| strip_prefix(&s, "sqp_"))
    }

    pub fn quality_options(&self) -> Vec<String> {
        split_options(
            self.obj("sound")
                .and_then(|s| s.get("quality_preference_options")),
            "sqp_",
        )
    }

    pub fn low_latency(&self) -> Option<bool> {
        self.obj("config")
            .and_then(|c| c.get("low_latency"))
            .and_then(as_bool)
    }

    pub fn dual_enabled(&self) -> Option<bool> {
        self.obj("dual_connect")
            .and_then(|d| d.get("enabled"))
            .and_then(as_bool)
    }

    pub fn dual_preferred(&self) -> Option<String> {
        self.obj("dual_connect")
            .and_then(|d| d.get("preferred_device"))
            .and_then(as_string)
    }

    pub fn dual_preferred_label(&self) -> String {
        self.dual_preferred()
            .filter(|p| p != "000000000000" && !p.is_empty())
            .unwrap_or_else(|| "-".into())
    }

    pub fn dual_devices(&self) -> Vec<DualDevice> {
        let Some(dual) = self.obj("dual_connect") else {
            return Vec::new();
        };
        let Some(raw) = dual.get("devices") else {
            return Vec::new();
        };
        let Some(map) = parse_devices(raw) else {
            return Vec::new();
        };
        map.into_iter()
            .map(|(addr, info)| DualDevice {
                name: info
                    .get("name")
                    .and_then(as_string)
                    .unwrap_or_else(|| "-".into()),
                connected: info.get("connected").and_then(as_bool),
                playing: info.get("playing").and_then(as_bool),
                preferred: info.get("preferred").and_then(as_bool),
                addr,
            })
            .collect()
    }

    pub fn playing_names(&self) -> Vec<String> {
        self.dual_devices()
            .into_iter()
            .filter(|d| d.playing == Some(true))
            .map(|d| if d.name == "-" { d.addr } else { d.name })
            .collect()
    }
}

fn parse_devices(raw: &Value) -> Option<BTreeMap<String, Value>> {
    match raw {
        Value::Object(map) => Some(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()),
        Value::String(s) => {
            let parsed: Value = serde_json::from_str(s).ok()?;
            parse_devices(&parsed)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn sample() -> Snapshot {
        Snapshot::from_value(json!({
            "battery": {"global": 98, "is_charging": "false"},
            "anc": {"mode": "normal", "mode_options": "normal,cancellation,awareness"},
            "sound": {
                "equalizer_preset": "equalizer_preset_default",
                "equalizer_preset_options": "equalizer_preset_default,equalizer_preset_hi_fi_live",
                "quality_preference": "sqp_connectivity",
                "quality_preference_options": "sqp_connectivity,sqp_quality"
            },
            "config": {"low_latency": "false"},
            "dual_connect": {
                "enabled": "true",
                "preferred_device": "000000000000",
                "devices": "{\"36e47abba344\": {\"name\": \"arch\", \"preferred\": false, \"connected\": true, \"playing\": true}, \"c61745918ddc\": {\"name\": \"Infinix HOT 30i\", \"preferred\": false, \"connected\": false, \"playing\": false}}"
            }
        }))
    }

    #[test]
    fn parses_stringish_booleans_and_csv_options() {
        let s = sample();
        assert_eq!(s.battery_pct(), Some(98));
        assert_eq!(s.battery_charging(), Some(false));
        assert_eq!(s.anc_mode().as_deref(), Some("normal"));
        assert_eq!(s.anc_options(), vec!["normal", "cancellation", "awareness"]);
        assert_eq!(s.eq_preset().as_deref(), Some("default"));
        assert_eq!(s.eq_options(), vec!["default", "hi_fi_live"]);
        assert_eq!(s.quality().as_deref(), Some("connectivity"));
        assert_eq!(s.low_latency(), Some(false));
        assert_eq!(s.dual_enabled(), Some(true));
        assert_eq!(s.playing_names(), vec!["arch".to_string()]);
    }

    #[test]
    fn dual_devices_from_embedded_json_string() {
        let devices = sample().dual_devices();
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].addr, "36e47abba344");
        assert_eq!(devices[0].name, "arch");
        assert_eq!(devices[0].playing, Some(true));
        assert_eq!(devices[1].connected, Some(false));
    }
}
