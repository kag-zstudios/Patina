//! Port of Vencord's QuickMention: an "@" in a message's hover bar puts a
//! mention of its author into the message box.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "QuickMention";

pub struct QuickMention;

impl Plugin for QuickMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "QuickMention",
            description: "Adds a quick mention button to the message actions bar.",
            authors: &["RustCord"],
            vencord_equivalent: Some("QuickMention"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!QuickMention.meta().default_enabled);
    }
}
