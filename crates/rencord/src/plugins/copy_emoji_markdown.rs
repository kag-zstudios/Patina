//! Port of Vencord's CopyEmojiMarkdown: right-clicking a custom emoji in a
//! message adds "Copy Emoji Markdown" to the message menu. The client adds
//! the row (it looks the plugin up by [`ID`]) and copies [`markdown`].

use crate::{Plugin, PluginMeta};

pub const ID: &str = "CopyEmojiMarkdown";

pub struct CopyEmojiMarkdown;

impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Allows you to copy emojis as formatted string (<:blobcatcozy:1026533070955872337>)",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// A custom emoji as Discord writes it in a message.
pub fn markdown(name: &str, id: u64, animated: bool) -> String {
    format!("<{}:{name}:{id}>", if animated { "a" } else { "" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_and_animated() {
        assert!(!CopyEmojiMarkdown.meta().default_enabled);
        assert_eq!(markdown("blobcatcozy", 1026533070955872337, false), "<:blobcatcozy:1026533070955872337>");
        assert_eq!(markdown("wave", 5, true), "<a:wave:5>");
    }
}
