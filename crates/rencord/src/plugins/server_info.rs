//! Port of Vencord's ServerInfo: "Server Info" in a server's menu opens
//! what RustCord knows of it (owner, age, boosts, counts, features). The
//! client draws it (it looks the plugin up by [`ID`]) from what Discord
//! already sent, asking for nothing more.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ServerInfo";

pub struct ServerInfo;

impl Plugin for ServerInfo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Allows you to view info about a server: \"Server Info\" in its menu.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// Discord's name for a server's verification level.
pub fn verification_level(level: u8) -> &'static str {
    match level {
        0 => "None",
        1 => "Low",
        2 => "Medium",
        3 => "High",
        4 => "Highest",
        _ => "?",
    }
}

/// A server feature flag as words: "ANIMATED_ICON" reads "Animated Icon".
pub fn feature_name(flag: &str) -> String {
    flag.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_features_read_as_words() {
        assert!(!ServerInfo.meta().default_enabled);
        assert_eq!(verification_level(0), "None");
        assert_eq!(verification_level(4), "Highest");
        assert_eq!(verification_level(9), "?");
        assert_eq!(feature_name("ANIMATED_ICON"), "Animated Icon");
        assert_eq!(feature_name("VANITY_URL"), "Vanity Url");
        assert_eq!(feature_name("COMMUNITY"), "Community");
    }
}
