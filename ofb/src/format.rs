use crate::domain::{yn, Snapshot};

fn field(name: &str, value: impl AsRef<str>, options: &[String]) -> String {
    let mut out = format!("{name:<8} {}", value.as_ref());
    if !options.is_empty() {
        out.push_str(&format!("\noptions  {}", options.join(", ")));
    }
    out
}

pub fn battery(s: &Snapshot) -> String {
    format!(
        "battery  {}%  charging={}",
        s.battery_pct()
            .map(|n| n.to_string())
            .unwrap_or_else(|| "?".into()),
        yn(s.battery_charging())
    )
}

pub fn anc(s: &Snapshot) -> String {
    field("anc", s.anc_mode().unwrap_or_else(|| "?".into()), &s.anc_options())
}

pub fn eq(s: &Snapshot) -> String {
    field("eq", s.eq_preset().unwrap_or_else(|| "?".into()), &s.eq_options())
}

pub fn quality(s: &Snapshot) -> String {
    field(
        "quality",
        s.quality().unwrap_or_else(|| "?".into()),
        &s.quality_options(),
    )
}

pub fn latency(s: &Snapshot) -> String {
    format!("latency  {}", yn(s.low_latency()))
}

pub fn dual(s: &Snapshot) -> String {
    let mut lines = vec![format!(
        "dual     enabled={}  preferred={}",
        yn(s.dual_enabled()),
        s.dual_preferred_label()
    )];
    let rows = s.dual_devices();
    if rows.is_empty() {
        lines.push("devices  (none)".into());
        return lines.join("\n");
    }
    let w_addr = rows.iter().map(|r| r.addr.len()).max().unwrap_or(4).max(4);
    let w_name = rows.iter().map(|r| r.name.len()).max().unwrap_or(4).max(4);
    lines.push(format!(
        "{:<w_addr$}  {:<w_name$}  conn  play  pref",
        "addr",
        "name",
        w_addr = w_addr,
        w_name = w_name
    ));
    for r in rows {
        lines.push(format!(
            "{:<w_addr$}  {:<w_name$}  {:<4}  {:<4}  {}",
            r.addr,
            r.name,
            yn(r.connected),
            yn(r.playing),
            yn(r.preferred),
            w_addr = w_addr,
            w_name = w_name
        ));
    }
    lines.join("\n")
}

pub fn watch_line(s: &Snapshot) -> String {
    let playing = s.playing_names();
    format!(
        "bat={}%  charge={}  anc={}  eq={}  latency={}  quality={}  playing={}",
        s.battery_pct()
            .map(|n| n.to_string())
            .unwrap_or_else(|| "?".into()),
        yn(s.battery_charging()),
        s.anc_mode().unwrap_or_else(|| "?".into()),
        s.eq_preset().unwrap_or_else(|| "?".into()),
        yn(s.low_latency()),
        s.quality().unwrap_or_else(|| "?".into()),
        if playing.is_empty() {
            "-".into()
        } else {
            playing.join(",")
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn snap() -> Snapshot {
        Snapshot::from_value(json!({
            "battery": {"global": 87, "is_charging": false},
            "anc": {"mode": "cancellation", "mode_options": ["normal", "cancellation"]},
            "sound": {
                "equalizer_preset": "equalizer_preset_hi_fi_live",
                "equalizer_preset_options": ["equalizer_preset_default", "equalizer_preset_hi_fi_live"],
                "quality_preference": "sqp_quality",
                "quality_preference_options": ["sqp_connectivity", "sqp_quality"]
            },
            "config": {"low_latency": false},
            "dual_connect": {
                "enabled": true,
                "preferred_device": "AA:BB",
                "devices": {
                    "AA:BB": {"name": "Phone", "connected": true, "playing": false, "preferred": true},
                    "CC:DD": {"name": "Laptop", "connected": true, "playing": true, "preferred": false}
                }
            }
        }))
    }

    #[test]
    fn formats_are_stable() {
        let s = snap();
        assert_eq!(battery(&s), "battery  87%  charging=no");
        assert_eq!(anc(&s), "anc      cancellation\noptions  normal, cancellation");
        assert_eq!(eq(&s), "eq       hi_fi_live\noptions  default, hi_fi_live");
        assert_eq!(quality(&s), "quality  quality\noptions  connectivity, quality");
        assert_eq!(latency(&s), "latency  no");
        assert!(dual(&s).contains("Laptop"));
        assert!(watch_line(&s).contains("playing=Laptop"));
    }
}
