//! Port of Vencord's PictureInPicture: a button in a video's controls (beside
//! the volume) moves it into a small window over everything, which keeps
//! playing while you move between channels and can be dragged anywhere.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "PictureInPicture";

pub struct PictureInPicture;

impl Plugin for PictureInPicture {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "PictureInPicture",
            description: "Adds picture in picture to videos.",
            authors: &["RustCord"],
            vencord_equivalent: Some("PictureInPicture"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!PictureInPicture.meta().default_enabled);
    }
}
