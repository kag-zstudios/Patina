//! Port of Vencord's OpenInApp: Spotify, Steam, Epic Games, Tidal and Apple
//! Music links open in their desktop apps (through each app's own link
//! scheme) instead of the browser. RustCord refuses every other app scheme;
//! only the addresses built here get through, and only with the plugin on.
//! Short links (spotify.link, s.team) open in the browser as before, since
//! following them would mean asking those sites where they lead.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use regex::Regex;

pub const ID: &str = "OpenInApp";

/// The link schemes this plugin may hand to the system.
pub const APP_SCHEMES: [&str; 5] = ["spotify", "steam", "com.epicgames.launcher", "tidal", "itunes"];

pub struct OpenInApp;

impl Plugin for OpenInApp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Open Spotify, Steam, Epic Games, Tidal and Apple Music links in their apps instead of your browser.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("spotify", "Spotify", "Open Spotify links in the Spotify app", true),
            SettingDef::bool("steam", "Steam", "Open Steam links in the Steam app", true),
            SettingDef::bool("epic", "Epic Games", "Open Epic Games links in the Epic Games Launcher", true),
            SettingDef::bool("tidal", "Tidal", "Open Tidal links in the Tidal app", true),
            SettingDef::bool("itunes", "Apple Music", "Open Apple Music links in the iTunes app", true),
        ]
    }
}

/// The app address for a web link, as Vencord's rules build it, when that
/// service's setting is on; None for every other link.
pub fn app_uri(url: &str, settings: &PluginSettings) -> Option<String> {
    let on = |key: &str| settings.bool(key);
    if on("spotify") {
        let re = Regex::new(r"^https://open\.spotify\.com/(?:intl-[a-z]{2}/)?(track|album|artist|playlist|user|episode|prerelease)/([^?#]+)").ok()?;
        if let Some(c) = re.captures(url) {
            return Some(format!("spotify://{}/{}", &c[1], &c[2]));
        }
    }
    if on("steam") {
        let re = Regex::new(r"^https://(steamcommunity\.com|(?:help|store)\.steampowered\.com)/.+$").ok()?;
        if re.is_match(url) {
            return Some(format!("steam://openurl/{url}"));
        }
    }
    if on("epic") {
        let re = Regex::new(r"^https://store\.epicgames\.com/(.+)$").ok()?;
        if let Some(c) = re.captures(url) {
            return Some(format!("com.epicgames.launcher://store/{}", &c[1]));
        }
    }
    if on("tidal") {
        let re = Regex::new(r"^https://(?:listen\.)?tidal\.com/(?:browse/)?(track|album|artist|playlist|user|video|mix)/([a-f0-9-]+)").ok()?;
        if let Some(c) = re.captures(url) {
            return Some(format!("tidal://{}/{}", &c[1], &c[2]));
        }
    }
    if on("itunes") {
        let re = Regex::new(r"^https://music\.apple\.com/(?:[a-z]{2}/)?(album|artist|playlist|song|curator)/([^/?#]+)/?([^/?#]+)?(?:\?[^#]*)?(?:#.*)?$").ok()?;
        if let Some(c) = re.captures(url) {
            return Some(match c.get(3) {
                Some(id) => format!("itunes://music.apple.com/us/{}/{}/{}", &c[1], &c[2], id.as_str()),
                None => format!("itunes://music.apple.com/us/{}/{}", &c[1], &c[2]),
            });
        }
    }
    None
}

/// Is `uri` one this plugin builds (one of its schemes, nothing that could
/// carry a command line or a path)?
pub fn is_app_uri(uri: &str) -> bool {
    let Some((scheme, rest)) = uri.split_once("://") else { return false };
    APP_SCHEMES.contains(&scheme) && !rest.is_empty() && !uri.chars().any(|c| c.is_control() || c == '"' || c == ' ')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    fn settings() -> PluginSettings {
        PluginSettings::new(OpenInApp.settings(), Default::default())
    }

    #[test]
    fn builds_vencords_app_links() {
        let s = settings();
        assert!(!OpenInApp.meta().default_enabled);
        assert_eq!(app_uri("https://open.spotify.com/intl-de/track/abc123?si=x", &s).as_deref(), Some("spotify://track/abc123"));
        assert_eq!(app_uri("https://store.steampowered.com/app/10/", &s).as_deref(), Some("steam://openurl/https://store.steampowered.com/app/10/"));
        assert_eq!(app_uri("https://store.epicgames.com/en-US/p/fortnite", &s).as_deref(), Some("com.epicgames.launcher://store/en-US/p/fortnite"));
        assert_eq!(app_uri("https://tidal.com/browse/track/12345?u", &s).as_deref(), Some("tidal://track/12345"));
        assert_eq!(app_uri("https://music.apple.com/gb/album/name/123?i=4", &s).as_deref(), Some("itunes://music.apple.com/us/album/name/123"));
        assert_eq!(app_uri("https://example.com/track/1", &s), None);
        assert_eq!(app_uri("https://open.spotify.com.evil.example/track/1", &s), None);
    }

    #[test]
    fn a_service_turned_off_stays_in_the_browser() {
        let mut s = settings();
        s.set("steam", SettingValue::Bool(false));
        assert_eq!(app_uri("https://steamcommunity.com/id/x", &s), None);
    }

    #[test]
    fn only_its_own_schemes_pass() {
        assert!(is_app_uri("spotify://track/abc"));
        assert!(!is_app_uri("file://c:/windows"));
        assert!(!is_app_uri("steam://openurl/a b"));
        assert!(!is_app_uri("ms-settings://x"));
    }
}
