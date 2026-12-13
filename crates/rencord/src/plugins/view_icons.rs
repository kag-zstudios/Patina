//! Port of Vencord's ViewIcons: profile banners open full size when clicked,
//! "View Avatar" joins a member's menu and "View Icon" / "View Banner" a
//! server's. The client adds them (it looks the plugin up by [`ID`]) and
//! opens the pictures in its own viewer.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ViewIcons";

pub struct ViewIcons;

impl Plugin for ViewIcons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Makes banners in user profiles clickable, and adds View Avatar, View Icon and View Banner to the user and server context menus.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "imgSize",
            "Image size",
            "The image size to use.",
            "1024",
            &[("128", "128"), ("256", "256"), ("512", "512"), ("1024", "1024"), ("2048", "2048"), ("4096", "4096")],
        )]
    }
}

/// The picture size the settings ask for (1024 when unreadable).
pub fn size(settings: &PluginSettings) -> u32 {
    settings.text("imgSize").parse().ok().filter(|n| (16..=4096).contains(n)).unwrap_or(1024)
}

/// A Discord CDN link asking for `size` pixels instead of whatever it asked for.
pub fn sized(url: &str, size: u32) -> String {
    let base = url.split_once('?').map_or(url, |(b, _)| b);
    format!("{base}?size={size}")
}

/// A server's icon or banner (`kind` "icons" or "banners"), animated when
/// its hash says so.
pub fn guild_picture(kind: &str, guild: u64, hash: &str, size: u32) -> String {
    let ext = if hash.starts_with("a_") { "gif" } else { "png" };
    format!("https://cdn.discordapp.com/{kind}/{guild}/{hash}.{ext}?size={size}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_ask_for_the_size() {
        assert!(!ViewIcons.meta().default_enabled);
        assert_eq!(sized("https://cdn.discordapp.com/banners/1/ab.png?size=600", 4096), "https://cdn.discordapp.com/banners/1/ab.png?size=4096");
        assert_eq!(sized("https://cdn.discordapp.com/avatars/1/ab.png", 128), "https://cdn.discordapp.com/avatars/1/ab.png?size=128");
        assert_eq!(guild_picture("icons", 5, "a_x", 512), "https://cdn.discordapp.com/icons/5/a_x.gif?size=512");
        assert_eq!(guild_picture("banners", 5, "x", 512), "https://cdn.discordapp.com/banners/5/x.png?size=512");
    }
}
