//! Port of Vencord's PlainFolderIcon: a closed server folder shows the folder
//! glyph in its colour instead of its servers' small icons. The client checks
//! the plugin by [`ID`] where it draws the folder.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "PlainFolderIcon";

pub struct PlainFolderIcon;

impl Plugin for PlainFolderIcon {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Don't show the small server icons in folders",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!PlainFolderIcon.meta().default_enabled);
        assert_eq!(PlainFolderIcon.meta().vencord_equivalent, Some(ID));
    }
}
