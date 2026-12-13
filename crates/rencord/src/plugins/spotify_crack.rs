//! Part of Vencord's SpotifyCrack: Spotify kept in your status while you're
//! idle (Discord's clients drop it then, and so does RustCord). Its "no
//! auto-pause" needs nothing: RustCord never pauses Spotify while you talk in
//! voice. Vencord's free listen-along is left out on purpose: it tells
//! Discord your Spotify account is Premium, which gets around Spotify's paid
//! subscription check.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "SpotifyCrack";

pub struct SpotifyCrack;

impl Plugin for SpotifyCrack {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: can keep \"Listening to Spotify\" in your status while you're idle, which Discord's clients remove. RustCord never auto-pauses Spotify in voice chat anyway. Vencord's free listen-along isn't included: it fakes Spotify Premium to get around Spotify's paid subscription check.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "noSpotifyAutoPause",
                "Disable Spotify auto-pause",
                "Always the case in RustCord, which doesn't pause Spotify while you talk in voice chat.",
                true,
            ),
            SettingDef::bool("keepSpotifyActivityOnIdle", "Keep Spotify activity playing when idling", "", false),
        ]
    }
}

pub fn keeps_activity_on_idle(settings: &PluginSettings) -> bool {
    settings.bool("keepSpotifyActivityOnIdle")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn keeps_nothing_until_asked() {
        assert!(!SpotifyCrack.meta().default_enabled);
        assert!(SpotifyCrack.meta().description.starts_with("Risky:"));
        let mut settings = PluginSettings::new(SpotifyCrack.settings(), Default::default());
        assert!(!keeps_activity_on_idle(&settings));
        settings.set("keepSpotifyActivityOnIdle", SettingValue::Bool(true));
        assert!(keeps_activity_on_idle(&settings));
    }
}
