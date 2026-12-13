//! Port of Vencord's PreviewMessage: a button in the message box that shows
//! what you've written as a message only you can see. Nothing is sent: the
//! preview lives in RustCord until you dismiss it.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "PreviewMessage";

pub struct PreviewMessage;

impl Plugin for PreviewMessage {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "PreviewMessage",
            description: "Lets you preview your message before sending it.",
            authors: &["RustCord", "kag-zstudios"],
            vencord_equivalent: Some("PreviewMessage"),
            default_enabled: false,
        }
    }
}

/// Whether the button shows: there's text or a file to preview.
pub fn offered(draft: &str, uploads: usize) -> bool {
    !draft.trim().is_empty() || uploads > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_with_something_to_preview() {
        assert!(!PreviewMessage.meta().default_enabled);
        assert!(!offered("", 0));
        assert!(!offered("  \n", 0));
        assert!(offered("hi", 0));
        assert!(offered("", 1));
    }
}
