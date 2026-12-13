//! Port of Vencord's MoreQuickReactions: more than Discord's 3 frequent
//! emoji in a message's hover bar.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "MoreQuickReactions";
/// Discord's own.
pub const DISCORD_COUNT: usize = 3;
/// Vencord allows 42, which runs the bar off a normal chat; 10 still fits.
const MAX: f64 = 10.0;

pub struct MoreQuickReactions;

impl Plugin for MoreQuickReactions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "MoreQuickReactions",
            description: "Increases the number of reactions available in the Quick React hover menu.",
            authors: &["RustCord", "kag-zstudios"],
            vencord_equivalent: Some("MoreQuickReactions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number("reactionCount", "Number of reactions", "How many frequently used emoji the hover bar shows (Discord shows 3).", 5.0, 0.0, MAX)]
    }
}

/// How many quick reactions the hover bar shows, at most `room` (how many
/// fit beside its other buttons).
pub fn quick_reaction_count(settings: &PluginSettings, room: usize) -> usize {
    (settings.number("reactionCount").round().clamp(0.0, MAX) as usize).min(room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn defaults_to_vencords_five() {
        let meta = MoreQuickReactions.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
        let settings = PluginSettings::new(MoreQuickReactions.settings(), Default::default());
        assert_eq!(quick_reaction_count(&settings, 20), 5);
    }

    #[test]
    fn stays_inside_the_bar_and_the_cap() {
        let mut settings = PluginSettings::new(MoreQuickReactions.settings(), Default::default());
        assert_eq!(quick_reaction_count(&settings, 2), 2, "a narrow chat shows what fits");
        settings.set("reactionCount", SettingValue::Number(42.0));
        assert_eq!(quick_reaction_count(&settings, 99), 10);
        settings.set("reactionCount", SettingValue::Number(0.0));
        assert_eq!(quick_reaction_count(&settings, 99), 0);
        settings.set("reactionCount", SettingValue::Number(6.6));
        assert_eq!(quick_reaction_count(&settings, 99), 7);
    }
}
