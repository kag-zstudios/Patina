//! Port of Vencord's FixSpotifyEmbeds: Spotify's embedded player plays at
//! the volume you choose instead of full blast. RustCord's embed players run
//! in their own web view; this is the script that web view runs in Spotify's
//! player frame.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "FixSpotifyEmbeds";

pub struct FixSpotifyEmbeds;

impl Plugin for FixSpotifyEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Fixes Spotify embeds being incredibly loud by letting you customise the volume.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number("volume", "Volume", "The volume % to set for Spotify embeds. Anything above 10% is veeeery loud", 10.0, 0.0, 100.0)]
    }
}

/// The volume as a fraction (Vencord's 10 % when unset or nonsense).
pub fn volume(settings: &PluginSettings) -> f64 {
    let v = settings.number("volume");
    if v.is_finite() && v > 0.0 { (v / 100.0).min(1.0) } else { 0.1 }
}

/// The page script for the embed web view: in Spotify's player frame, every
/// sound starts at the chosen volume.
pub fn script(settings: &PluginSettings) -> String {
    format!(
        "(()=>{{if(location.origin!=='https://open.spotify.com'||!location.pathname.startsWith('/embed/'))return;const v={};const play=HTMLMediaElement.prototype.play;HTMLMediaElement.prototype.play=function(){{this.volume=v;return play.apply(this,arguments)}};}})();",
        volume(settings)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn sets_spotifys_volume_in_its_frame_only() {
        assert!(!FixSpotifyEmbeds.meta().default_enabled);
        let mut s = PluginSettings::new(FixSpotifyEmbeds.settings(), Default::default());
        assert_eq!(volume(&s), 0.1);
        s.set("volume", SettingValue::Number(25.0));
        let js = script(&s);
        assert!(js.contains("const v=0.25;"));
        assert!(js.contains("'https://open.spotify.com'"));
    }
}
