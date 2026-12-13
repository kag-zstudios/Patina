//! Port of Vencord's JumpToTop: "Jump to first message" in a channel's and
//! a DM's menu opens it at its very first message. RustCord asks Discord for
//! the page after message 0, then the next pages (`after` the last one) as
//! you scroll down, the way Discord's web client pages down from a jump; Jump
//! To Present goes back to the newest messages.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "JumpToTop";

/// The menu row's label.
pub const LABEL: &str = "Jump to first message";

pub struct JumpToTop;

impl Plugin for JumpToTop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "JumpToTop",
            description: "Adds a button to jump to the first message in a channel.",
            authors: &["RustCord"],
            vencord_equivalent: Some("JumpToTop"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        let meta = JumpToTop.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
    }
}
