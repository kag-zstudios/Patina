//! Port of Vencord's ServerListIndicators: how many friends are online and
//! how many servers you're in, under Home in the server list. The client
//! counts and draws them (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ServerListIndicators";

pub struct ServerListIndicators;

impl Plugin for ServerListIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Add online friend count or server count in the server list",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "mode",
            "Mode",
            "Which counts to show.",
            "both",
            &[("friends", "Only online friend count"), ("servers", "Only server count"), ("both", "Both server and online friend counts")],
        )]
    }
}

/// Which counts the settings ask for: (online friends, servers).
pub fn shows(settings: &PluginSettings) -> (bool, bool) {
    mode_shows(&settings.text("mode"))
}

fn mode_shows(mode: &str) -> (bool, bool) {
    match mode {
        "friends" => (true, false),
        "servers" => (false, true),
        _ => (true, true),
    }
}

/// The lines under Home, in Vencord's words.
pub fn lines(friends: Option<usize>, servers: Option<usize>) -> Vec<String> {
    friends.map(|n| format!("{n} online")).into_iter().chain(servers.map(|n| format!("{n} servers"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_pick_the_counts() {
        assert!(!ServerListIndicators.meta().default_enabled);
        assert_eq!(mode_shows("friends"), (true, false));
        assert_eq!(mode_shows("servers"), (false, true));
        assert_eq!(mode_shows("both"), (true, true));
        assert_eq!(lines(Some(3), Some(12)), vec!["3 online".to_string(), "12 servers".to_string()]);
        assert_eq!(lines(None, Some(1)), vec!["1 servers".to_string()]);
    }
}
