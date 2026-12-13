//! Port of Vencord's FakeProfileThemes: two colours hidden in a bio as
//! invisible "3y3" text (Unicode tag characters spelling `[#rrggbb,#rrggbb]`)
//! theme that profile for everyone using the plugin, Nitro or not. The
//! profile editor's Profile Theme can write them into your bio, only when you
//! press its button; nothing changes until you save your profile.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use std::borrow::Cow;

pub const ID: &str = "FakeProfileThemes";

/// Tag characters: ASCII moved up to U+E0000.
const TAGS: std::ops::RangeInclusive<u32> = 0xe0000..=0xe007f;

pub struct FakeProfileThemes;

impl Plugin for FakeProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: themes profiles with colours hidden in their bio as invisible text (Vencord's 3y3), and lets the profile editor write your own colours into your bio, so you get a profile theme without Nitro. Discord's web client shows neither, and the hidden text stays in your bio.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "nitroFirst",
            "Default color source if both are present",
            "",
            "true",
            &[("true", "Nitro colors"), ("false", "Fake colors")],
        )]
    }
}

/// Nitro colours win over the bio's when a profile has both.
pub fn nitro_first(settings: &PluginSettings) -> bool {
    settings.text("nitroFirst") != "false"
}

/// The colours as invisible text, a space before them (as Vencord writes it).
pub fn encode(primary: u32, accent: u32) -> String {
    let message = format!("[#{:06x},#{:06x}]", primary & 0xff_ffff, accent & 0xff_ffff);
    let hidden: String = message.chars().filter_map(|c| char::from_u32(c as u32 + 0xe0000)).collect();
    format!(" {hidden}")
}

/// The colours hidden in a bio, if any.
pub fn decode(bio: &str) -> Option<(u32, u32)> {
    let ascii: String = bio.chars().filter(|c| TAGS.contains(&(*c as u32))).filter_map(|c| char::from_u32(c as u32 - 0xe0000)).collect();
    static RE: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"\[#([a-fA-F0-9]{1,6}),#([a-fA-F0-9]{1,6})\]").ok()).as_ref()?;
    let m = re.captures(&ascii)?;
    Some((u32::from_str_radix(&m[1], 16).ok()?, u32::from_str_radix(&m[2], 16).ok()?))
}

/// The bio without its hidden text (which shows as boxes otherwise).
pub fn visible(bio: &str) -> Cow<'_, str> {
    if bio.chars().any(|c| TAGS.contains(&(c as u32))) {
        Cow::Owned(bio.chars().filter(|c| !TAGS.contains(&(*c as u32))).collect())
    } else {
        Cow::Borrowed(bio)
    }
}

/// `bio` with these colours hidden at its end, in place of any it had.
pub fn with_colours(bio: &str, primary: u32, accent: u32) -> String {
    let had = bio.chars().any(|c| TAGS.contains(&(c as u32)));
    let mut out = visible(bio).into_owned();
    if had {
        // (The space written before the old colours.)
        if let Some(stripped) = out.strip_suffix(' ') {
            out.truncate(stripped.len());
        }
    }
    out.push_str(&encode(primary, accent));
    out
}

/// The colours a profile shows: its Nitro ones and the bio's, in the order
/// the setting picks.
pub fn pick(settings: &PluginSettings, nitro: Option<(u32, u32)>, bio: Option<&str>) -> Option<(u32, u32)> {
    if nitro_first(settings) && nitro.is_some() {
        return nitro;
    }
    bio.and_then(decode).or(nitro)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn round_trips_vencords_encoding() {
        assert!(!FakeProfileThemes.meta().default_enabled);
        assert!(FakeProfileThemes.meta().description.starts_with("Risky:"));
        let hidden = encode(0x123456, 0xabcdef);
        assert_eq!(hidden.chars().next(), Some(' '));
        assert_eq!(hidden.chars().nth(1), Some('\u{e005b}'));
        assert_eq!(decode(&format!("hello{hidden}")), Some((0x123456, 0xabcdef)));
        assert_eq!(visible(&format!("hello{hidden}")), "hello ");
        assert_eq!(decode("plain bio"), None);
    }

    #[test]
    fn writing_replaces_old_colours() {
        let once = with_colours("hi", 1, 2);
        let twice = with_colours(&once, 3, 4);
        assert_eq!(twice, format!("hi{}", encode(3, 4)));
        assert_eq!(decode(&twice), Some((3, 4)));
    }

    #[test]
    fn nitro_colours_first_unless_asked() {
        let mut settings = PluginSettings::new(FakeProfileThemes.settings(), Default::default());
        let bio = with_colours("", 5, 6);
        assert_eq!(pick(&settings, Some((1, 2)), Some(&bio)), Some((1, 2)));
        assert_eq!(pick(&settings, None, Some(&bio)), Some((5, 6)));
        settings.set("nitroFirst", SettingValue::Text("false".into()));
        assert_eq!(pick(&settings, Some((1, 2)), Some(&bio)), Some((5, 6)));
        assert_eq!(pick(&settings, Some((1, 2)), Some("x")), Some((1, 2)));
    }
}
