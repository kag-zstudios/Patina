//! Port of Vencord's VoiceDownload: a download button beside each voice
//! message. Vencord's opens the file in a browser tab; RustCord asks where
//! to save it, as DirectFileDownload does.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "VoiceDownload";

pub struct VoiceDownload;

impl Plugin for VoiceDownload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "VoiceDownload",
            description: "Adds a download to voice messages.",
            authors: &["RustCord"],
            vencord_equivalent: Some("VoiceDownload"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!VoiceDownload.meta().default_enabled);
    }
}
