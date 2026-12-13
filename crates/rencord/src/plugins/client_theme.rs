//! Port of Vencord's ClientTheme: tints all of RustCord with one colour of
//! your choice, as Discord's custom colour themes do, without Nitro. A light
//! colour gets the light theme. It's RustCord's alone (nothing is saved to
//! the account), and a Vencord / BetterDiscord theme still wins. The client
//! applies it when the setting changes, not every frame.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ClientTheme";

pub struct ClientTheme;

impl Plugin for ClientTheme {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Tints RustCord with a colour you pick, like Discord's colour themes. A light colour gives a light theme.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text("color", "Colour", "A hex colour, like 313338 or #5865f2.", "313338", false)]
    }
}

/// The colour picked, if it's a hex colour (`rgb` or `rrggbb`, with or without `#`).
pub fn colour(settings: &PluginSettings) -> Option<[u8; 3]> {
    let text = settings.text("color");
    let hex = text.trim().trim_start_matches('#');
    let digit = |i: usize| u8::from_str_radix(hex.get(i..i + 1)?, 16).ok();
    match hex.len() {
        3 => Some([digit(0)? * 17, digit(1)? * 17, digit(2)? * 17]),
        6 => Some([digit(0)? * 16 + digit(1)?, digit(2)? * 16 + digit(3)?, digit(4)? * 16 + digit(5)?]),
        _ => None,
    }
}

/// Whether `rgb` is light enough for the light theme (relative luminance over a half).
pub fn is_light(rgb: [u8; 3]) -> bool {
    let lin = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2]) > 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off_and_reads_hex_colours() {
        assert!(!ClientTheme.meta().default_enabled);
        let mut settings = PluginSettings::new(ClientTheme.settings(), Default::default());
        assert_eq!(colour(&settings), None, "nothing picked yet");
        for (text, rgb) in [("313338", Some([0x31, 0x33, 0x38])), ("#5865F2", Some([0x58, 0x65, 0xf2])), ("#fff", Some([255, 255, 255])), ("blue", None), ("12345", None), ("ééé", None)] {
            settings.set("color", SettingValue::Text(text.into()));
            assert_eq!(colour(&settings), rgb, "{text}");
        }
    }

    #[test]
    fn light_colours_get_the_light_theme() {
        assert!(is_light([0xff, 0xff, 0xff]));
        assert!(is_light([0xf2, 0xf3, 0xf5]));
        assert!(!is_light([0x31, 0x33, 0x38]));
        assert!(!is_light([0x58, 0x65, 0xf2]));
    }
}
