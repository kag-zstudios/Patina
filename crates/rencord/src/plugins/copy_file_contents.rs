//! Port of Vencord's CopyFileContents: a button on text file attachments
//! copies what's in them. The client downloads the file (as Discord's own
//! text preview does) only when the button is pressed.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "CopyFileContents";

/// Bigger files keep only Discord's download link: their text is no use on
/// the clipboard and would sit in memory.
pub const MAX_SIZE: u64 = 1024 * 1024;

const TEXT_TYPES: &[&str] = &["application/json", "application/xml", "application/javascript", "application/x-sh", "application/toml", "application/yaml"];

const TEXT_EXTENSIONS: &[&str] = &[
    "txt", "md", "log", "csv", "tsv", "json", "xml", "yml", "yaml", "toml", "ini", "cfg", "conf", "rs", "py", "js", "ts", "jsx", "tsx", "c", "h", "cpp", "hpp", "cs", "java",
    "kt", "go", "rb", "php", "lua", "sh", "ps1", "bat", "html", "css", "sql", "diff", "patch",
];

pub struct CopyFileContents;

impl Plugin for CopyFileContents {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds a button to text file attachments that copies what's in them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// Whether an attachment is text that can go on the clipboard.
pub fn is_text_file(filename: &str, content_type: Option<&str>, size: u64) -> bool {
    if size == 0 || size > MAX_SIZE {
        return false;
    }
    match content_type.map(|c| c.split(';').next().unwrap_or(c).trim().to_ascii_lowercase()) {
        Some(c) if c.starts_with("text/") || TEXT_TYPES.contains(&c.as_str()) => true,
        Some(c) if c != "application/octet-stream" => false,
        _ => filename.rsplit_once('.').is_some_and(|(_, ext)| TEXT_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!CopyFileContents.meta().default_enabled);
    }

    #[test]
    fn text_is_told_by_type_then_extension() {
        assert!(is_text_file("notes", Some("text/plain; charset=utf-8"), 10));
        assert!(is_text_file("data", Some("application/json"), 10));
        assert!(is_text_file("main.RS", None, 10));
        assert!(is_text_file("main.rs", Some("application/octet-stream"), 10));
        assert!(!is_text_file("song.txt", Some("audio/mpeg"), 10));
        assert!(!is_text_file("archive.zip", None, 10));
        assert!(!is_text_file("big.txt", Some("text/plain"), MAX_SIZE + 1));
        assert!(!is_text_file("empty.txt", Some("text/plain"), 0));
    }
}
