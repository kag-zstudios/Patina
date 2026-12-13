//! Port of Vencord's UnlockedAvatarZoom: the "Edit Image" dialog zooms
//! further in than Discord's 2×.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "UnlockedAvatarZoom";
pub const ZOOM_MULTIPLIER: &str = "zoomMultiplier";

pub struct UnlockedAvatarZoom;

impl Plugin for UnlockedAvatarZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "UnlockedAvatarZoom",
            description: "Allows you to zoom in further in the image crop tool when changing your avatar.",
            authors: &["RustCord"],
            vencord_equivalent: Some("UnlockedAvatarZoom"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number(ZOOM_MULTIPLIER, "Zoom multiplier", "How far the crop tool's slider zooms in.", 4.0, 1.0, 50.0)]
    }
}

/// The crop tool's furthest zoom (at least 1×).
pub fn max_zoom(settings: &PluginSettings) -> f32 {
    settings.number(ZOOM_MULTIPLIER).clamp(1.0, 50.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_spec() {
        let meta = UnlockedAvatarZoom.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
        let settings = PluginSettings::new(UnlockedAvatarZoom.settings(), Default::default());
        assert_eq!(max_zoom(&settings), 4.0);
    }
}
