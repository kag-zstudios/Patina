//! Port of Vencord's SuperReactionTweaks: the reaction picker starts on
//! Super Reaction, and more (or all) super reaction bursts play at once.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "SuperReactionTweaks";
pub const SUPER_REACT_BY_DEFAULT: &str = "superReactByDefault";
pub const UNLIMITED_PLAYING: &str = "unlimitedSuperReactionPlaying";
pub const PLAYING_LIMIT: &str = "superReactionPlayingLimit";

pub struct SuperReactionTweaks;

impl Plugin for SuperReactionTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "SuperReactionTweaks",
            description: "Customize the limit of Super Reactions playing at once, and super react by default.",
            authors: &["RustCord"],
            vencord_equivalent: Some("SuperReactionTweaks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(SUPER_REACT_BY_DEFAULT, "Super react by default", "Reaction picker will default to Super Reactions.", true),
            SettingDef::bool(UNLIMITED_PLAYING, "Unlimited Super Reactions playing", "Remove the limit on Super Reactions playing at once.", false),
            SettingDef::number(PLAYING_LIMIT, "Super Reactions playing limit", "Max Super Reactions to play at once. 0 to disable playing Super Reactions.", 20.0, 0.0, 100.0),
        ]
    }
}

/// How many super reaction bursts play at once (`None`: no limit).
pub fn playing_limit(settings: &PluginSettings) -> Option<usize> {
    (!settings.bool(UNLIMITED_PLAYING)).then(|| settings.number(PLAYING_LIMIT).clamp(0.0, 100.0) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn defaults_match_spec() {
        let meta = SuperReactionTweaks.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
        let settings = PluginSettings::new(SuperReactionTweaks.settings(), Default::default());
        assert!(settings.bool(SUPER_REACT_BY_DEFAULT));
        assert_eq!(playing_limit(&settings), Some(20));
    }

    #[test]
    fn unlimited_playing_has_no_limit() {
        let values = [(UNLIMITED_PLAYING.to_string(), SettingValue::Bool(true))].into_iter().collect();
        let settings = PluginSettings::new(SuperReactionTweaks.settings(), values);
        assert_eq!(playing_limit(&settings), None);
    }
}
