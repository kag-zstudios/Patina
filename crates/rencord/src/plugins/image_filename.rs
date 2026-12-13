//! Port of Vencord's ImageFilename: a picture's file name as its tooltip.
//! The client adds the tooltip to attachments and embed pictures.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "ImageFilename";

pub struct ImageFilename;

impl Plugin for ImageFilename {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows the file name of pictures and GIFs as a tooltip when you hover over them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool("showFullUrl", "Show full link", "For pictures that aren't attachments, show the whole link instead of the file name.", false)]
    }
}

/// The tooltip for a picture at `url` that isn't an attachment: its whole
/// link, or the last part of its path (none when that's empty).
pub fn link_tooltip(url: &str, full_url: bool) -> Option<String> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    if full_url {
        return Some(path.to_string()).filter(|p| !p.is_empty());
    }
    let rest = path.split_once("://").map_or(path, |(_, rest)| rest);
    rest.split_once('/').and_then(|(_, p)| p.rsplit('/').next()).filter(|name| !name.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ImageFilename.meta().default_enabled);
    }

    #[test]
    fn names_come_from_the_path() {
        assert_eq!(link_tooltip("https://i.example.com/a/cat.png?width=40", false).as_deref(), Some("cat.png"));
        assert_eq!(link_tooltip("https://i.example.com/a/", false), None);
        assert_eq!(link_tooltip("https://i.example.com", false), None);
        assert_eq!(link_tooltip("https://i.example.com/a/cat.png?width=40#x", true).as_deref(), Some("https://i.example.com/a/cat.png"));
    }
}
