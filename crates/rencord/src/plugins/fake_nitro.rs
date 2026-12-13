//! Port of Vencord's FakeNitro. Server emoji you can't use where you're
//! sending (Nitro-locked, or another server's where the channel forbids them)
//! can be picked anyway and go out as a link to their picture on Discord's
//! CDN, at the size chosen here and, by default, as a masked link named after
//! the emoji. Stickers you can't use go out as a link to theirs (APNG ones as
//! their still picture: Vencord re-encodes them as GIF uploads, which
//! RustCord doesn't). Go Live's resolutions and frame rates that RustCord
//! keeps for Nitro are offered to everyone.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Id;

pub const ID: &str = "FakeNitro";

/// Discord's Embed Links permission.
pub const EMBED_LINKS: u64 = 1 << 14;

pub struct FakeNitro;

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: lets you pick emoji and stickers you can't use without Nitro (or without permission) and sends them as links to their pictures, and unlocks Go Live's Nitro resolutions and frame rates. Discord's web client locks all of these, and the stream quality is something Discord sells.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enableEmojiBypass", "Allows sending fake emojis (also bypasses missing permission to use custom emojis)", "", true),
            SettingDef::number("emojiSize", "Size of the emojis when sending", "In pixels (Vencord offers 32 to 512).", 48.0, 16.0, 512.0),
            SettingDef::bool("enableStickerBypass", "Allows sending fake stickers (also bypasses missing permission to use stickers)", "", true),
            SettingDef::number("stickerSize", "Size of the stickers when sending", "In pixels (Vencord offers 32 to 512).", 160.0, 16.0, 512.0),
            SettingDef::bool("enableStreamQualityBypass", "Allow streaming in nitro quality", "", true),
            SettingDef::bool("useHyperLinks", "Whether to use hyperlinks when sending fake emojis and stickers", "", true),
            SettingDef::text(
                "hyperLinkText",
                "What text the hyperlink should use",
                "{{NAME}} will be replaced with the emoji/sticker name.",
                "{{NAME}}",
                false,
            ),
            SettingDef::bool(
                "disableEmbedPermissionCheck",
                "Whether to disable the embed permission check when sending fake emojis and stickers",
                "",
                false,
            ),
        ]
    }
}

pub fn emoji_bypass(settings: &PluginSettings) -> bool {
    settings.bool("enableEmojiBypass")
}

pub fn sticker_bypass(settings: &PluginSettings) -> bool {
    settings.bool("enableStickerBypass")
}

pub fn stream_bypass(settings: &PluginSettings) -> bool {
    settings.bool("enableStreamQualityBypass")
}

/// Warn before sending a link that won't embed (no Embed Links there).
pub fn checks_embed_permission(settings: &PluginSettings) -> bool {
    !settings.bool("disableEmbedPermissionCheck")
}

fn size(settings: &PluginSettings, key: &str, default: f64) -> u32 {
    let n = settings.number(key);
    (if n.is_finite() && n >= 16.0 { n.min(4096.0) } else { default }) as u32
}

fn encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// `url` as it goes in the message: a masked link, or bare.
fn linked(settings: &PluginSettings, name: &str, url: String) -> String {
    if !settings.bool("useHyperLinks") {
        return url;
    }
    let text = settings.text("hyperLinkText");
    let text = if text.trim().is_empty() { "{{NAME}}" } else { text.as_str() };
    // (Brackets in the text would end the link's text early.)
    let text = text.replace("{{NAME}}", name).replace(['[', ']'], "");
    format!("[{text}]({url})")
}

/// A custom emoji as its picture's link.
pub fn emoji_link(settings: &PluginSettings, id: Id, name: &str, animated: bool) -> String {
    let ext = if animated { "gif" } else { "webp" };
    let size = size(settings, "emojiSize", 48.0);
    linked(settings, name, format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&name={}&lossless=true", encode(name)))
}

/// A sticker as its picture's link (format 1 PNG, 2 APNG, 4 GIF); `None` for
/// Lottie ones (Discord's own, which everyone may send).
pub fn sticker_link(settings: &PluginSettings, id: Id, name: &str, format: u8) -> Option<String> {
    let ext = match format {
        1 | 2 => "png",
        4 => "gif",
        _ => return None,
    };
    let size = size(settings, "stickerSize", 160.0);
    Some(linked(settings, name, format!("https://media.discordapp.net/stickers/{id}.{ext}?size={size}&name={}&lossless=true", encode(name))))
}

/// `content` with every custom emoji `unusable` knows of (by id: its name
/// and whether it's animated) replaced by its link, a space kept between
/// the link and the words around it. Escaped emoji (`\<:a:1>`) stay.
/// Returns the text and whether anything was replaced.
pub fn replace_emojis(settings: &PluginSettings, content: &str, unusable: impl Fn(Id) -> Option<(String, bool)>) -> (String, bool) {
    static RE: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
    let Some(re) = RE.get_or_init(|| regex::Regex::new(r"<a?:\w+:(\d+)>").ok()).as_ref() else { return (content.to_string(), false) };
    let mut out = String::with_capacity(content.len());
    let mut last = 0;
    let mut any = false;
    for m in re.captures_iter(content) {
        let (Some(whole), Some(id)) = (m.get(0), m.get(1)) else { continue };
        if content[..whole.start()].ends_with('\\') {
            continue;
        }
        let Some(id) = id.as_str().parse().ok().map(Id) else { continue };
        let Some((name, animated)) = unusable(id) else { continue };
        out.push_str(&content[last..whole.start()]);
        if content[..whole.start()].chars().next_back().is_some_and(|c| !c.is_whitespace()) {
            out.push(' ');
        }
        out.push_str(&emoji_link(settings, id, &name, animated));
        if content[whole.end()..].chars().next().is_some_and(|c| !c.is_whitespace()) {
            out.push(' ');
        }
        last = whole.end();
        any = true;
    }
    out.push_str(&content[last..]);
    (out, any)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    fn settings() -> PluginSettings {
        PluginSettings::new(FakeNitro.settings(), Default::default())
    }

    #[test]
    fn locked_emoji_become_links_and_usable_ones_stay() {
        assert!(!FakeNitro.meta().default_enabled);
        assert!(FakeNitro.meta().description.starts_with("Risky:"));
        let s = settings();
        let unusable = |id: Id| (id == Id(7)).then(|| ("party".to_string(), true));
        let (text, any) = replace_emojis(&s, "hi<a:party:7>there <:ok:8> \\<a:party:7>", unusable);
        assert!(any);
        assert_eq!(text, "hi [party](https://cdn.discordapp.com/emojis/7.gif?size=48&name=party&lossless=true) there <:ok:8> \\<a:party:7>");
        assert_eq!(replace_emojis(&s, "<:ok:8>", unusable), ("<:ok:8>".to_string(), false));
    }

    #[test]
    fn links_follow_the_settings() {
        let mut s = settings();
        s.set("useHyperLinks", SettingValue::Bool(false));
        s.set("emojiSize", SettingValue::Number(64.0));
        assert_eq!(emoji_link(&s, Id(3), "wave", false), "https://cdn.discordapp.com/emojis/3.webp?size=64&name=wave&lossless=true");
        s.set("useHyperLinks", SettingValue::Bool(true));
        s.set("hyperLinkText", SettingValue::Text("[{{NAME}}]!".into()));
        assert_eq!(
            sticker_link(&s, Id(9), "big cat", 4),
            Some("[big cat!](https://media.discordapp.net/stickers/9.gif?size=160&name=big+cat&lossless=true)".to_string())
        );
        assert_eq!(sticker_link(&s, Id(9), "lottie", 3), None);
    }
}
