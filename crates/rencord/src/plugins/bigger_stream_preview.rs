//! Port of Vencord's BiggerStreamPreview: "View Stream Preview" in the menu
//! of someone who is streaming opens the stream's picture at full size. The
//! channel list's "Streaming Now" card also draws the picture bigger. The
//! client does both; the picture is the one RustCord already asks Discord for.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "BiggerStreamPreview";

/// Discord's own card width.
const NORMAL_WIDTH: f32 = 256.0;

const SIZES: &[(&str, &str)] = &[("normal", "Normal (256 px)"), ("medium", "Medium (384 px)"), ("large", "Large (512 px)"), ("huge", "Huge (640 px)")];

pub struct BiggerStreamPreview;

impl Plugin for BiggerStreamPreview {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Draws stream previews bigger in the \"Streaming Now\" card, and adds \"View Stream Preview\" to the menu of someone who is streaming, which opens the preview at full size.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select("cardSize", "Card size", "How wide the \"Streaming Now\" card and its preview are.", "large", SIZES)]
    }
}

/// How wide the "Streaming Now" card is drawn (its preview fills the width at 16:9).
pub fn card_width(settings: &PluginSettings) -> f32 {
    match settings.text("cardSize").as_str() {
        "medium" => 384.0,
        "large" => 512.0,
        "huge" => 640.0,
        _ => NORMAL_WIDTH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off_and_large() {
        assert!(!BiggerStreamPreview.meta().default_enabled);
        let settings = PluginSettings::new(BiggerStreamPreview.settings(), Default::default());
        assert_eq!(card_width(&settings), 512.0);
    }

    #[test]
    fn every_size_has_a_width_and_unknown_ones_are_discords() {
        let mut settings = PluginSettings::new(BiggerStreamPreview.settings(), Default::default());
        for (value, width) in [("normal", 256.0), ("medium", 384.0), ("large", 512.0), ("huge", 640.0), ("gigantic", 256.0)] {
            settings.set("cardSize", SettingValue::Text(value.into()));
            assert_eq!(card_width(&settings), width, "{value}");
        }
    }
}
