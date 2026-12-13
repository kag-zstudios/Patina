//! Port of Vencord's NoServerEmojis: server emoji stay out of the ":name"
//! suggestions in the message box (the emoji picker still has them).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "NoServerEmojis";

pub struct NoServerEmojis;

impl Plugin for NoServerEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "NoServerEmojis",
            description: "Do not show server emojis in the autocomplete menu.",
            authors: &["RustCord"],
            vencord_equivalent: Some("NoServerEmojis"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "shownEmojis",
            "Shown emoji",
            "The kinds of emoji suggested in the autocomplete menu.",
            "onlyUnicode",
            &[
                ("onlyUnicode", "Only Unicode emoji"),
                ("currentServer", "Unicode emoji and this server's emoji"),
                ("all", "Unicode emoji and every server's emoji (Discord's default)"),
            ],
        )]
    }
}

/// Whether a server emoji is suggested; `here` when it's from the server
/// of the channel being written in.
pub fn shows(settings: &PluginSettings, here: bool) -> bool {
    match settings.text("shownEmojis").as_str() {
        "all" => true,
        "currentServer" => here,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn only_unicode_by_default() {
        assert!(!NoServerEmojis.meta().default_enabled);
        let mut s = PluginSettings::new(NoServerEmojis.settings(), Default::default());
        assert!(!shows(&s, true));
        s.set("shownEmojis", SettingValue::Text("currentServer".into()));
        assert!(shows(&s, true));
        assert!(!shows(&s, false));
        s.set("shownEmojis", SettingValue::Text("all".into()));
        assert!(shows(&s, false));
    }
}
