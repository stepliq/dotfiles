#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum AncMode {
    Normal,
    Cancellation,
    Awareness,
}

impl AncMode {
    pub fn as_rpc(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Cancellation => "cancellation",
            Self::Awareness => "awareness",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "cancellation" => Some(Self::Cancellation),
            "awareness" => Some(Self::Awareness),
            _ => None,
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::Normal, Self::Cancellation, Self::Awareness]
    }
}

impl std::fmt::Display for AncMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_rpc())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum EqPreset {
    Default,
    Hardbass,
    Treble,
    Voices,
    Symphony,
    #[value(name = "hi_fi_live")]
    HiFiLive,
}

impl EqPreset {
    pub fn as_rpc(self) -> &'static str {
        match self {
            Self::Default => "equalizer_preset_default",
            Self::Hardbass => "equalizer_preset_hardbass",
            Self::Treble => "equalizer_preset_treble",
            Self::Voices => "equalizer_preset_voices",
            Self::Symphony => "equalizer_preset_symphony",
            Self::HiFiLive => "equalizer_preset_hi_fi_live",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Hardbass => "hardbass",
            Self::Treble => "treble",
            Self::Voices => "voices",
            Self::Symphony => "symphony",
            Self::HiFiLive => "hi_fi_live",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s
            .trim()
            .strip_prefix("equalizer_preset_")
            .unwrap_or(s.trim());
        match s {
            "default" => Some(Self::Default),
            "hardbass" => Some(Self::Hardbass),
            "treble" => Some(Self::Treble),
            "voices" => Some(Self::Voices),
            "symphony" => Some(Self::Symphony),
            "hi_fi_live" => Some(Self::HiFiLive),
            _ => None,
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Default,
            Self::Hardbass,
            Self::Treble,
            Self::Voices,
            Self::Symphony,
            Self::HiFiLive,
        ]
    }
}

impl std::fmt::Display for EqPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.short())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum QualityPref {
    Connectivity,
    Quality,
}

impl QualityPref {
    pub fn as_rpc(self) -> &'static str {
        match self {
            Self::Connectivity => "sqp_connectivity",
            Self::Quality => "sqp_quality",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::Connectivity => "connectivity",
            Self::Quality => "quality",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().strip_prefix("sqp_").unwrap_or(s.trim());
        match s {
            "connectivity" => Some(Self::Connectivity),
            "quality" => Some(Self::Quality),
            _ => None,
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::Connectivity, Self::Quality]
    }
}

impl std::fmt::Display for QualityPref {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.short())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum LatencyAction {
    On,
    Off,
    Toggle,
    #[value(name = "enable")]
    EnableShortcut,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_roundtrip() {
        for p in EqPreset::all() {
            assert_eq!(EqPreset::parse(p.short()), Some(*p));
            assert_eq!(EqPreset::parse(p.as_rpc()), Some(*p));
        }
    }

    #[test]
    fn quality_roundtrip() {
        for q in QualityPref::all() {
            assert_eq!(QualityPref::parse(q.short()), Some(*q));
            assert_eq!(QualityPref::parse(q.as_rpc()), Some(*q));
        }
    }
}
