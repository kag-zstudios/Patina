//! Port of Vencord's NoTypingAnimation: the "… is typing…" dots stand still,
//! so the window doesn't redraw 20 times a second while someone types.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "NoTypingAnimation";

pub struct NoTypingAnimation;

impl Plugin for NoTypingAnimation {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "NoTypingAnimation",
            description: "Disables the CPU-intensive typing dots animation.",
            authors: &["RustCord"],
            vencord_equivalent: Some("NoTypingAnimation"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!NoTypingAnimation.meta().default_enabled);
    }
}
