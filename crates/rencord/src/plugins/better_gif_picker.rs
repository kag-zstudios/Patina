//! Port of Vencord's BetterGifPicker: the GIF picker opens on Favourites
//! instead of its home page.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "BetterGifPicker";

pub struct BetterGifPicker;

impl Plugin for BetterGifPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "BetterGifPicker",
            description: "Makes the GIF picker open the Favourites category by default.",
            authors: &["RustCord"],
            vencord_equivalent: Some("BetterGifPicker"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        let meta = BetterGifPicker.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
    }
}
