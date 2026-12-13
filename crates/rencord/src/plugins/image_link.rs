//! Port of Vencord's ImageLink: a message that's just a link to a picture
//! or GIF keeps showing the link above it, which Discord hides.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ImageLink";

pub struct ImageLink;

impl Plugin for ImageLink {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ImageLink",
            description: "Never hide image links in messages, even if it's the only content.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ImageLink"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ImageLink.meta().default_enabled);
    }
}
