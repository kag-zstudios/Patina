//! Port of Vencord's ShikiCodeblocks: code blocks in Visual Studio Code's
//! colours, with the language's name above the code and a Copy button.
//!
//! Shiki runs VS Code's grammars in JavaScript; RustCord keeps its own
//! native highlighter (the same tokens Discord's highlight.js finds) and
//! paints them with the VS Code theme's colours instead of Discord's.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "ShikiCodeblocks";

pub struct ShikiCodeblocks;

impl Plugin for ShikiCodeblocks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ShikiCodeblocks",
            description: "Brings vscode-style codeblocks into Discord.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ShikiCodeblocks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select("theme", "Theme", "The Visual Studio Code theme code blocks are coloured with.", "dark-plus", &[("dark-plus", "Dark+"), ("light-plus", "Light+")]),
            SettingDef::number("bgOpacity", "Background opacity", "How opaque the theme's background is, in percent.", 100.0, 0.0, 100.0),
        ]
    }
}

/// A theme's colours (0xRRGGBB), by what the highlighter found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: u32,
    pub text: u32,
    pub keyword: u32,
    pub r#type: u32,
    pub function: u32,
    pub attribute: u32,
    pub string: u32,
    pub number: u32,
    pub comment: u32,
    pub addition: u32,
    pub deletion: u32,
}

/// VS Code's Dark+ (its default dark theme, and Vencord's default here).
const DARK_PLUS: Palette = Palette {
    background: 0x1e1e1e,
    text: 0xd4d4d4,
    keyword: 0x569cd6,
    r#type: 0x4ec9b0,
    function: 0xdcdcaa,
    attribute: 0x9cdcfe,
    string: 0xce9178,
    number: 0xb5cea8,
    comment: 0x6a9955,
    addition: 0xb5cea8,
    deletion: 0xce9178,
};

/// VS Code's Light+.
const LIGHT_PLUS: Palette = Palette {
    background: 0xffffff,
    text: 0x000000,
    keyword: 0x0000ff,
    r#type: 0x267f99,
    function: 0x795e26,
    attribute: 0xe50000,
    string: 0xa31515,
    number: 0x098658,
    comment: 0x008000,
    addition: 0x098658,
    deletion: 0xa31515,
};

/// The palette for the `theme` setting's value (Dark+ for anything unknown).
pub fn palette(theme: &str) -> &'static Palette {
    match theme {
        "light-plus" => &LIGHT_PLUS,
        _ => &DARK_PLUS,
    }
}

/// The background's alpha for the `bgOpacity` setting (a percentage).
pub fn background_alpha(percent: f64) -> u8 {
    (percent.clamp(0.0, 100.0) * 255.0 / 100.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ShikiCodeblocks.meta().default_enabled);
    }

    #[test]
    fn themes_and_opacity() {
        assert_eq!(palette("light-plus").background, 0xffffff);
        assert_eq!(palette("dark-plus"), palette("no such theme"));
        assert_eq!(background_alpha(100.0), 255);
        assert_eq!(background_alpha(0.0), 0);
        assert_eq!(background_alpha(250.0), 255);
        assert_eq!(background_alpha(50.0), 128);
    }
}
