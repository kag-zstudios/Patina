//! Port of Vencord's RevealAllSpoilers: Ctrl + click on a spoiler opens all
//! of the message's, Ctrl + Shift + click all of the chat's.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "RevealAllSpoilers";

pub struct RevealAllSpoilers;

impl Plugin for RevealAllSpoilers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "RevealAllSpoilers",
            description: "Reveal all spoilers in a message by Ctrl-clicking a spoiler, or in the chat with Ctrl+Shift-click.",
            authors: &["RustCord"],
            vencord_equivalent: Some("RevealAllSpoilers"),
            default_enabled: false,
        }
    }
}

/// At least as many as the `||…||` spoilers in `content` (markdown numbers
/// them from 0; an unclosed `||` still opens one).
pub fn text_spoilers(content: &str) -> usize {
    content.matches("||").count().div_ceil(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!RevealAllSpoilers.meta().default_enabled);
    }

    #[test]
    fn counts_every_spoiler() {
        assert_eq!(text_spoilers("no spoilers"), 0);
        assert_eq!(text_spoilers("||a|| and ||b||"), 2);
        assert_eq!(text_spoilers("||a|| and ||b"), 2);
    }
}
