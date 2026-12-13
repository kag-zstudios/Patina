//! Port of Vencord's ValidReply: a reply whose original RustCord doesn't
//! have ("Original message was deleted") asks Discord for that one message
//! when you hover it, once, and shows it if it's still there.

use crate::{Plugin, PluginMeta};
use discord::model::Id;

pub const ID: &str = "ValidReply";

pub struct ValidReply;

impl Plugin for ValidReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ValidReply",
            description: "Fixes \"Message could not be loaded\" upon hovering over the reply. Hovering asks Discord for that one message (once), which Discord's own client doesn't.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ValidReply"),
            default_enabled: false,
        }
    }
}

/// The tag of the one request for a reply's original.
pub fn tag(msg: Id) -> String {
    format!("valid-reply:{msg}")
}

/// Which message a tag from [`tag`] asked for.
pub fn tagged(tag: &str) -> Option<Id> {
    tag.strip_prefix("valid-reply:")?.parse().ok().map(Id)
}

/// The request: the page of one message around it, as Discord's web client
/// asks for a message it jumps to.
pub fn path(channel: Id, msg: Id) -> String {
    format!("/channels/{channel}/messages?limit=1&around={msg}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ValidReply.meta().default_enabled);
    }

    #[test]
    fn tags_round_trip() {
        assert_eq!(tagged(&tag(Id(42))), Some(Id(42)));
        assert_eq!(tagged("who:42"), None);
        assert_eq!(path(Id(1), Id(2)), "/channels/1/messages?limit=1&around=2");
    }
}
