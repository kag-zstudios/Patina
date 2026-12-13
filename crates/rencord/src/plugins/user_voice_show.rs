//! Port of Vencord's UserVoiceShow: a speaker beside the names of people in
//! a voice channel, in the member list and on their messages; it names the
//! channel when hovered, and on a message opens it when clicked. The client
//! draws it (it looks the plugin up by [`ID`]) from the voice states Discord
//! already sends.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "UserVoiceShow";

pub struct UserVoiceShow;

impl Plugin for UserVoiceShow {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows an indicator when a user is in a Voice Channel",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showInMemberList", "Member list", "Show a user's Voice Channel indicator in the member list", true),
            SettingDef::bool("showInMessages", "Messages", "Show a user's Voice Channel indicator in messages", true),
        ]
    }
}

/// The indicator's tooltip: the server (when there is one), then the channel.
pub fn tooltip(channel: &str, server: Option<&str>) -> String {
    match server {
        Some(s) => format!("{s}\n{channel}"),
        None => channel.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_names_server_then_channel() {
        assert!(!UserVoiceShow.meta().default_enabled);
        assert_eq!(tooltip("General", Some("Rust")), "Rust\nGeneral");
        assert_eq!(tooltip("Call", None), "Call");
    }
}
