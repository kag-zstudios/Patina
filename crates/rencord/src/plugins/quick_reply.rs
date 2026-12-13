//! Port of Vencord's QuickReply: Ctrl + Up / Down replies to the message
//! before / after the one being replied to, Ctrl + Shift + Up / Down edits
//! your messages the same way. Past the newest, the reply or edit ends.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "QuickReply";

pub struct QuickReply;

impl Plugin for QuickReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "QuickReply",
            description: "Reply to (Ctrl + Up/Down) and edit (Ctrl + Shift + Up/Down) messages via keybinds.",
            authors: &["RustCord"],
            vencord_equivalent: Some("QuickReply"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "shouldMention",
            "Mention",
            "Whether replies started this way ping the author.",
            "follow",
            &[("follow", "Follow NoReplyMention"), ("enabled", "Enabled"), ("disabled", "Disabled")],
        )]
    }
}

/// The "@ ON" a reply starts with: `default` is what the reply would get
/// without this plugin (Discord's, or NoReplyMention's).
pub fn mention(settings: &PluginSettings, default: bool) -> bool {
    match settings.text("shouldMention").as_str() {
        "enabled" => true,
        "disabled" => false,
        _ => default,
    }
}

/// Where Up (`older`) or Down moves in `list` (oldest first) from `current`:
/// Up from nothing starts at the newest, Down past the newest is `None`.
pub fn step<T: PartialEq>(list: &[T], current: Option<&T>, older: bool) -> Option<usize> {
    let at = current.and_then(|c| list.iter().position(|x| x == c));
    match (at, older) {
        (None, true) => list.len().checked_sub(1),
        (None, false) => None,
        (Some(i), true) => Some(i.saturating_sub(1)),
        (Some(i), false) => (i + 1 < list.len()).then_some(i + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off() {
        assert!(!QuickReply.meta().default_enabled);
    }

    #[test]
    fn walks_the_chat() {
        let list = [1, 2, 3];
        assert_eq!(step(&list, None, true), Some(2));
        assert_eq!(step(&list, Some(&3), true), Some(1));
        assert_eq!(step(&list, Some(&1), true), Some(0));
        assert_eq!(step(&list, Some(&2), false), Some(2));
        assert_eq!(step(&list, Some(&3), false), None);
        assert_eq!(step(&list, None, false), None);
        assert_eq!(step::<u8>(&[], None, true), None);
    }

    #[test]
    fn mention_follows_or_overrides() {
        let mut s = PluginSettings::new(QuickReply.settings(), Default::default());
        assert!(!mention(&s, false));
        s.set("shouldMention", SettingValue::Text("enabled".into()));
        assert!(mention(&s, false));
    }
}
