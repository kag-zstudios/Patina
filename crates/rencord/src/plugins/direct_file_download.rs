//! Port of Vencord's DirectFileDownload: clicking a file attachment's name
//! saves the file (RustCord asks where) instead of opening it in the browser.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "DirectFileDownload";

pub struct DirectFileDownload;

impl Plugin for DirectFileDownload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "DirectFileDownload",
            description: "Directly download files from Discord instead of opening them in the browser.",
            authors: &["RustCord"],
            vencord_equivalent: Some("DirectFileDownload"),
            default_enabled: false,
        }
    }
}

/// An attachment's name as the save dialog's suggestion: no folders, no
/// control characters, none of the characters Windows refuses, and never
/// empty or only dots.
pub fn file_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let clean: String = name.chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*')).collect();
    let clean = clean.trim();
    if clean.trim_matches('.').is_empty() { "file".into() } else { clean.into() }
}

/// Whether `url` is a Discord attachment, the only kind saved this way.
pub fn is_attachment(url: &str) -> bool {
    ["https://cdn.discordapp.com/", "https://media.discordapp.net/"].iter().any(|p| url.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!DirectFileDownload.meta().default_enabled);
    }

    #[test]
    fn names_are_safe_to_suggest() {
        assert_eq!(file_name("report.pdf"), "report.pdf");
        assert_eq!(file_name("../../evil.txt"), "evil.txt");
        assert_eq!(file_name("a\\b\\c.zip"), "c.zip");
        assert_eq!(file_name("what?.txt"), "what.txt");
        assert_eq!(file_name(".."), "file");
        assert_eq!(file_name(""), "file");
    }

    #[test]
    fn only_discord_attachments() {
        assert!(is_attachment("https://cdn.discordapp.com/attachments/1/2/a.zip?ex=1"));
        assert!(!is_attachment("https://example.com/a.zip"));
        assert!(!is_attachment("http://cdn.discordapp.com/attachments/1/2/a.zip"));
        assert!(!is_attachment("https://cdn.discordapp.com.evil.example/a.zip"));
    }
}
