//! Port of Vencord's FullSearchContext: right-clicking a search result opens
//! the message's own menu. For a message in a channel RustCord hasn't
//! loaded, the menu offers what works from the message alone (copying its
//! text, link and ID, pinning and deleting it).

use crate::{Plugin, PluginMeta};

pub const ID: &str = "FullSearchContext";

pub struct FullSearchContext;

impl Plugin for FullSearchContext {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FullSearchContext",
            description: "Makes the message context menu in message search results have all options you'd expect.",
            authors: &["RustCord"],
            vencord_equivalent: Some("FullSearchContext"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!FullSearchContext.meta().default_enabled);
    }
}
