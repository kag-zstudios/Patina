//! Port of Vencord's TypingTweaks: avatars and role colours in the
//! "… is typing…" line, and names instead of "Several people are typing…".
//! The client draws the line (it looks the plugin up by [`ID`]) from
//! [`typing_line`].

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "TypingTweaks";

pub struct TypingTweaks;

impl Plugin for TypingTweaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Show avatars and role colours in the typing indicator",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showAvatars", "Show avatars", "Show avatars in the typing indicator", true),
            SettingDef::bool("showRoleColors", "Show role colours", "Show role colours in the typing indicator", true),
            SettingDef::bool("alternativeFormatting", "Alternative formatting", "Show a more useful message when several users are typing", true),
        ]
    }
}

/// One piece of the typing line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The name of the typist at this index.
    Name(usize),
    /// Joining words.
    Text(&'static str),
    /// Words in the names' bold ("3 others").
    Strong(String),
}

/// The typing line for `n` typists, in Discord's words; with `alternative`,
/// more than three read "A, B, and N others are typing…" like Vencord's.
pub fn typing_line(n: usize, alternative: bool) -> Vec<Part> {
    use Part::{Name, Strong, Text};
    match n {
        0 => Vec::new(),
        1 => vec![Name(0), Text(" is typing…")],
        2 => vec![Name(0), Text(" and "), Name(1), Text(" are typing…")],
        3 => vec![Name(0), Text(", "), Name(1), Text(", and "), Name(2), Text(" are typing…")],
        _ if alternative => vec![Name(0), Text(", "), Name(1), Text(", and "), Strong(format!("{} others", n - 2)), Text(" are typing…")],
        _ => vec![Text("Several people are typing…")],
    }
}

#[cfg(test)]
mod tests {
    use super::Part::{Name, Strong, Text};
    use super::*;

    #[test]
    fn lines_follow_the_count() {
        assert!(!TypingTweaks.meta().default_enabled);
        assert!(typing_line(0, true).is_empty());
        assert_eq!(typing_line(1, true), vec![Name(0), Text(" is typing…")]);
        assert_eq!(typing_line(3, false).len(), 6);
        assert_eq!(typing_line(5, false), vec![Text("Several people are typing…")]);
        assert_eq!(typing_line(5, true)[4], Strong("3 others".into()));
    }
}
