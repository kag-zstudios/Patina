//! Port of Vencord's VcNarrator: the system's text-to-speech says when
//! someone joins or leaves the voice channel you're in. The client speaks
//! through the same voice (and Settings → Accessibility rate) as Speak
//! Message, and keeps quiet in channels of more than 25 people, where
//! Discord plays no join and leave sounds either.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "VcNarrator";

pub struct VcNarrator;

impl Plugin for VcNarrator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Says out loud when someone joins or leaves the voice channel you're in, with your system's text-to-speech.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("joinMessage", "Join message", "What's said when someone joins. {{USER}} is their name, {{CHANNEL}} the channel's.", "{{USER}} joined", false),
            SettingDef::text("leaveMessage", "Leave message", "What's said when someone leaves.", "{{USER}} left", false),
            SettingDef::bool("latinOnly", "Latin letters only", "Leave out letters that aren't Latin (and symbols and emoji) from names before saying them.", false),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Joined,
    Left,
}

/// What to say for `change` (its default message when the setting is left
/// empty), or nothing when that comes to no words.
pub fn announcement(settings: &PluginSettings, change: Change, user: &str, channel: &str) -> Option<String> {
    let (key, default) = match change {
        Change::Joined => ("joinMessage", "{{USER}} joined"),
        Change::Left => ("leaveMessage", "{{USER}} left"),
    };
    let template = settings.text(key);
    let template = if template.trim().is_empty() { default.to_string() } else { template };
    let clean = |s: &str| -> String {
        if settings.bool("latinOnly") {
            s.chars().filter(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || matches!(c, '\u{C0}'..='\u{24F}')).collect()
        } else {
            s.to_string()
        }
    };
    let text = template.replace("{{USER}}", clean(user).trim()).replace("{{CHANNEL}}", clean(channel).trim());
    Some(text).filter(|t| !t.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn fills_in_the_name_and_channel() {
        assert!(!VcNarrator.meta().default_enabled);
        let mut s = PluginSettings::new(VcNarrator.settings(), Default::default());
        assert_eq!(announcement(&s, Change::Joined, "Ana", "General").as_deref(), Some("Ana joined"));
        assert_eq!(announcement(&s, Change::Left, "Ana", "General").as_deref(), Some("Ana left"));
        s.set("joinMessage", SettingValue::Text("{{USER}} is in {{CHANNEL}}".into()));
        assert_eq!(announcement(&s, Change::Joined, "Ana", "General").as_deref(), Some("Ana is in General"));
        s.set("joinMessage", SettingValue::Text("   ".into()));
        assert_eq!(announcement(&s, Change::Joined, "Ana", "General").as_deref(), Some("Ana joined"));
    }

    #[test]
    fn latin_only_drops_the_rest() {
        let mut s = PluginSettings::new(VcNarrator.settings(), Default::default());
        s.set("latinOnly", SettingValue::Bool(true));
        assert_eq!(announcement(&s, Change::Joined, "✨Zoë✨", "x").as_deref(), Some("Zoë joined"));
        s.set("leaveMessage", SettingValue::Text("{{USER}}".into()));
        assert_eq!(announcement(&s, Change::Left, "日本", "x"), None);
    }
}
