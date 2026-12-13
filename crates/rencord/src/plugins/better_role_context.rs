//! Port of Vencord's BetterRoleContext: right-clicking a role in a profile
//! opens a menu to copy its colour, edit it in Server Settings (when you may)
//! and view its icon. The client draws the menu (it looks the plugin up by
//! [`ID`]).

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "BetterRoleContext";
pub const ICON_FORMAT: &str = "roleIconFileFormat";

pub struct BetterRoleContext;

impl Plugin for BetterRoleContext {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds options to copy role colour / edit role / view role icon when right clicking roles in the user profile.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            ICON_FORMAT,
            "File format to use when viewing role icons",
            "",
            "png",
            &[("png", "png"), ("webp", "webp"), ("jpg", "jpg")],
        )]
    }
}

/// A role icon on Discord's CDN at full size, in `format`.
pub fn icon_url(role: u64, hash: &str, format: &str) -> String {
    let format = if matches!(format, "png" | "webp" | "jpg") { format } else { "png" };
    format!("https://cdn.discordapp.com/role-icons/{role}/{hash}.{format}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_urls() {
        assert!(!BetterRoleContext.meta().default_enabled);
        assert_eq!(icon_url(1, "abc", "webp"), "https://cdn.discordapp.com/role-icons/1/abc.webp");
        assert_eq!(icon_url(1, "abc", "gif"), "https://cdn.discordapp.com/role-icons/1/abc.png");
    }
}
