//! Port of Vencord's GifPaste: picking a GIF puts its link in the message
//! box instead of sending it straight away.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "GifPaste";

pub struct GifPaste;

impl Plugin for GifPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "GifPaste",
            description: "Makes picking a GIF in the GIF picker insert a link into the message box instead of instantly sending it.",
            authors: &["RustCord"],
            vencord_equivalent: Some("GifPaste"),
            default_enabled: false,
        }
    }
}

/// `draft` with `text` added, a space apart from what's already there and
/// one after it, so typing carries on after it.
pub fn insert(draft: &mut String, text: &str) {
    if !draft.is_empty() && !draft.ends_with(char::is_whitespace) {
        draft.push(' ');
    }
    draft.push_str(text);
    draft.push(' ');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!GifPaste.meta().default_enabled);
    }

    #[test]
    fn inserts_a_word_apart() {
        let mut d = String::new();
        insert(&mut d, "https://a/b.gif");
        assert_eq!(d, "https://a/b.gif ");
        let mut d = String::from("look");
        insert(&mut d, "https://a/b.gif");
        assert_eq!(d, "look https://a/b.gif ");
        let mut d = String::from("look\n");
        insert(&mut d, "x");
        assert_eq!(d, "look\nx ");
    }
}
