//! Port of Vencord's VolumeBooster: the "User Volume" and "Stream Volume"
//! sliders go past Discord's 200 %. The client reads the top of the sliders
//! from [`max_percent`]; the voice engine still limits the mix so a boosted
//! voice can't clip past full scale.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "VolumeBooster";

/// Discord's own top.
pub const NORMAL_MAX: f32 = 200.0;

pub struct VolumeBooster;

impl Plugin for VolumeBooster {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Lets you turn people and streams up past 200 %.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number("multiplier", "Volume multiplier", "How far past the usual top the sliders go: 2 makes it 400 %, 5 makes it 1000 %.", 2.0, 1.0, 5.0)]
    }
}

/// The top of the volume sliders, in percent.
pub fn max_percent(settings: &PluginSettings) -> f32 {
    let multiplier = settings.number("multiplier");
    let multiplier = if multiplier.is_finite() { multiplier.clamp(1.0, 5.0) } else { 2.0 };
    (NORMAL_MAX * multiplier as f32).round()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn doubles_discords_top_by_default() {
        assert!(!VolumeBooster.meta().default_enabled);
        let mut settings = PluginSettings::new(VolumeBooster.settings(), Default::default());
        assert_eq!(max_percent(&settings), 400.0);
        for (multiplier, top) in [(1.0, 200.0), (5.0, 1000.0), (9.0, 1000.0), (0.0, 200.0), (f64::NAN, 400.0)] {
            settings.set("multiplier", SettingValue::Number(multiplier));
            assert_eq!(max_percent(&settings), top, "{multiplier}");
        }
    }
}
