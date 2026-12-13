//! Port of Vencord's BetterUploadButton: a click on the message box's "+"
//! picks files to upload at once, and a right-click opens its menu.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "BetterUploadButton";

pub struct BetterUploadButton;

impl Plugin for BetterUploadButton {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "BetterUploadButton",
            description: "Upload with a single click, open the menu with a right-click.",
            authors: &["RustCord"],
            vencord_equivalent: Some("BetterUploadButton"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!BetterUploadButton.meta().default_enabled);
    }
}
