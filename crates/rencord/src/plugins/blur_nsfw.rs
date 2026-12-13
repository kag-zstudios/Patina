//! Port of Vencord's BlurNSFW: pictures and videos in age-restricted
//! channels stay blurred until the pointer is on them. The client draws the
//! blur from a tiny copy of the picture, like Discord's spoilers.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "BlurNSFW";

pub struct BlurNsfw;

impl Plugin for BlurNsfw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Blurs pictures and videos in age-restricted channels until you hover over them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::number("blurAmount", "Blur amount", "How strongly they're blurred.", 10.0, 2.0, 40.0),
            SettingDef::bool("blurAllChannels", "Blur in all channels", "Blur pictures and videos everywhere, not only in age-restricted channels.", false),
        ]
    }
}

/// How wide (in pixels) the tiny copy the blur is drawn from is: the
/// stronger the blur, the smaller. 10 matches Discord's spoilers.
pub fn thumbnail_size(settings: &PluginSettings) -> u32 {
    let amount = settings.number("blurAmount");
    let amount = if amount.is_finite() { amount.clamp(2.0, 40.0) } else { 10.0 };
    (240.0 / amount).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off_like_a_spoiler() {
        assert!(!BlurNsfw.meta().default_enabled);
        let settings = PluginSettings::new(BlurNsfw.settings(), Default::default());
        assert_eq!(thumbnail_size(&settings), 24);
        assert!(!settings.bool("blurAllChannels"));
    }

    #[test]
    fn stronger_blurs_use_smaller_copies() {
        let mut settings = PluginSettings::new(BlurNsfw.settings(), Default::default());
        for (amount, size) in [(2.0, 120), (40.0, 6), (1000.0, 6), (0.0, 120), (f64::NAN, 24)] {
            settings.set("blurAmount", SettingValue::Number(amount));
            assert_eq!(thumbnail_size(&settings), size, "{amount}");
        }
    }
}
