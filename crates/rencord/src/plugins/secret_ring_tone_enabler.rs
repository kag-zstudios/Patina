//! Port of Vencord's SecretRingToneEnabler: an incoming call always rings
//! with one of Discord's secret ringtones (the beat, or the Snow Halation
//! theme), which Discord itself plays once in a thousand calls. Each file is
//! fetched once from Discord's own asset host, as Discord's client fetches
//! it, and kept with RustCord's other sounds. Sound packs (Halloween, winter)
//! aren't affected, as in Vencord.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "SecretRingToneEnabler";

/// Discord's secret ringtones: their name in Discord's client and their file
/// under `discord.com/assets` (Discord web's sound table, canary 355878).
pub const SECRET_RINGS: [(&str, &str); 2] = [
    ("call_ringing_beat", "https://discord.com/assets/3b3a2f5f29b9cb656efb.mp3"),
    ("call_ringing_snow_halation", "https://discord.com/assets/99b1d8a6fe0b95e99827.mp3"),
];

pub struct SecretRingToneEnabler;

impl Plugin for SecretRingToneEnabler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Always play the secret version of the Discord ringtone (except during special ringtone events).",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool("onlySnow", "Only Snow Halation", "Only play the Snow Halation Theme", false)]
    }
}

/// The secret ringtones a ring may pick from (their names).
pub fn rings(settings: &PluginSettings) -> Vec<&'static str> {
    SECRET_RINGS
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !settings.bool("onlySnow") || *name == "call_ringing_snow_halation")
        .collect()
}

/// The secret ringtone whose file `url` is.
pub fn ring_for_url(url: &str) -> Option<&'static str> {
    SECRET_RINGS.iter().find(|(_, u)| *u == url).map(|(name, _)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn both_rings_unless_only_snow() {
        assert!(!SecretRingToneEnabler.meta().default_enabled);
        let mut s = PluginSettings::new(SecretRingToneEnabler.settings(), Default::default());
        assert_eq!(rings(&s), ["call_ringing_beat", "call_ringing_snow_halation"]);
        s.set("onlySnow", SettingValue::Bool(true));
        assert_eq!(rings(&s), ["call_ringing_snow_halation"]);
        assert_eq!(ring_for_url(SECRET_RINGS[0].1), Some("call_ringing_beat"));
        assert_eq!(ring_for_url("https://discord.com/assets/x.mp3"), None);
    }
}
