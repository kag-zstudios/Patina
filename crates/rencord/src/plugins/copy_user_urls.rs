//! Port of Vencord's CopyUserURLs: "Copy User URL" in a user's menu. The
//! client adds the row (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta};

pub const ID: &str = "CopyUserURLs";

pub struct CopyUserUrls;

impl Plugin for CopyUserUrls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds a \"Copy User URL\" option to the user context menu.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// A user's profile link, in angle brackets like Vencord's so pasting it
/// doesn't embed.
pub fn user_url(user: u64) -> String {
    format!("<https://discord.com/users/{user}>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_is_bracketed() {
        assert!(!CopyUserUrls.meta().default_enabled);
        assert_eq!(user_url(42), "<https://discord.com/users/42>");
    }
}
