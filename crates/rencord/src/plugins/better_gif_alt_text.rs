//! Port of Vencord's BetterGifAltText: a GIF's alt text names it by its tags
//! or file name ("cat dance GIF") instead of just "GIF".

use crate::{Plugin, PluginMeta};

pub const ID: &str = "BetterGifAltText";

pub struct BetterGifAltText;

impl Plugin for BetterGifAltText {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "BetterGifAltText",
            description: "Change GIF alt text from simply being 'GIF' to containing the gif tags / filename.",
            authors: &["RustCord"],
            vencord_equivalent: Some("BetterGifAltText"),
            default_enabled: false,
        }
    }
}

/// The alt text for the GIF at `url`, as Vencord's plugin makes it: the last
/// part of the path, without digits or ".gif", its words split at `,` `-` `_`
/// and spaces (at most 20 of them, 300 characters), then "GIF".
pub fn alt_text(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let last = decode(path.rsplit('/').next().unwrap_or(""));
    let stripped: String = last.chars().filter(|c| !c.is_ascii_digit()).collect();
    let stem = stripped.strip_suffix(".gif").unwrap_or(&stripped);
    let mut name = stem.split([',', '-', '_', ' ']).filter(|w| !w.is_empty()).take(20).collect::<Vec<_>>().join(" ");
    if name.chars().count() > 300 {
        name = name.chars().take(300).collect::<String>() + "...";
    }
    if !name.is_empty() {
        name.push(' ');
    }
    name + "GIF"
}

/// `%xx` escapes decoded (left as they are where they aren't UTF-8).
fn decode(s: &str) -> String {
    let raw = s.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let hex = (raw[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(b) => {
                bytes.push(b);
                i += 3;
            }
            None => {
                bytes.push(raw[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_spec() {
        let meta = BetterGifAltText.meta();
        assert_eq!(meta.id, ID);
        assert!(!meta.default_enabled);
    }

    #[test]
    fn names_come_from_the_link() {
        assert_eq!(alt_text("https://tenor.com/view/cat-dance-gif-12345"), "cat dance gif GIF");
        assert_eq!(alt_text("https://cdn.discordapp.com/attachments/1/2/happy_birthday2.gif?ex=abc&is=def"), "happy birthday GIF");
        assert_eq!(alt_text("https://example.com/files/party%20time.gif"), "party time GIF");
        assert_eq!(alt_text("https://example.com/12345.gif"), "GIF");
    }
}
