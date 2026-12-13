//! Port of Vencord's ReplaceGoogleSearch: "Search with …" in the message
//! box's right-click menu looks the selected text up with the search engine
//! you pick (Discord's desktop app only offers Google). It opens in your
//! browser; RustCord sends nothing itself.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ReplaceGoogleSearch";

/// (setting value, name, search address the query is appended to).
const ENGINES: &[(&str, &str, &str)] = &[
    ("google", "Google", "https://www.google.com/search?q="),
    ("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q="),
    ("brave", "Brave", "https://search.brave.com/search?q="),
    ("bing", "Bing", "https://www.bing.com/search?q="),
    ("yahoo", "Yahoo", "https://search.yahoo.com/search?p="),
    ("yandex", "Yandex", "https://yandex.com/search/?text="),
    ("github", "GitHub", "https://github.com/search?q="),
    ("reddit", "Reddit", "https://www.reddit.com/search?q="),
    ("wikipedia", "Wikipedia", "https://wikipedia.org/w/index.php?search="),
    ("startpage", "Startpage", "https://www.startpage.com/sp/search?query="),
];

const CHOICES: &[(&str, &str)] = &[
    ("google", "Google"),
    ("duckduckgo", "DuckDuckGo"),
    ("brave", "Brave"),
    ("bing", "Bing"),
    ("yahoo", "Yahoo"),
    ("yandex", "Yandex"),
    ("github", "GitHub"),
    ("reddit", "Reddit"),
    ("wikipedia", "Wikipedia"),
    ("startpage", "Startpage"),
    ("custom", "Your own (below)"),
];

pub struct ReplaceGoogleSearch;

impl Plugin for ReplaceGoogleSearch {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds \"Search with …\" to the message box's right-click menu: the selected text opens in your browser on the search engine you pick.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select("engine", "Search engine", "Where the selected text is searched.", "duckduckgo", CHOICES),
            SettingDef::text("customEngineName", "Custom engine name", "Its name in the menu.", "Kagi", false),
            SettingDef::text("customEngineURL", "Custom engine URL", "An https address the search is added to the end of.", "https://kagi.com/search?q=", false),
        ]
    }
}

/// The engine's name, and the address that searches `text` on it; None
/// for a custom engine without a name or an https address.
pub fn search(settings: &PluginSettings, text: &str) -> Option<(String, String)> {
    let choice = settings.text("engine");
    let (name, base) = match ENGINES.iter().find(|(id, _, _)| *id == choice) {
        Some((_, name, base)) => (name.to_string(), base.to_string()),
        None => {
            let name = settings.text("customEngineName").trim().to_string();
            let base = settings.text("customEngineURL").trim().to_string();
            if name.is_empty() || !base.starts_with("https://") {
                return None;
            }
            (name, base)
        }
    };
    // (Long selections are cut so the address stays a size browsers take.)
    let text: String = text.trim().chars().take(2000).collect();
    let query: String = url::form_urlencoded::byte_serialize(text.as_bytes()).collect();
    Some((name, format!("{base}{query}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off_and_searches_the_engine_picked() {
        assert!(!ReplaceGoogleSearch.meta().default_enabled);
        let mut settings = PluginSettings::new(ReplaceGoogleSearch.settings(), Default::default());
        assert_eq!(search(&settings, " rust & egui "), Some(("DuckDuckGo".into(), "https://duckduckgo.com/?q=rust+%26+egui".into())));
        settings.set("engine", SettingValue::Text("wikipedia".into()));
        assert_eq!(search(&settings, "Ferris").unwrap().1, "https://wikipedia.org/w/index.php?search=Ferris");
    }

    #[test]
    fn a_custom_engine_needs_a_name_and_an_https_address() {
        let mut settings = PluginSettings::new(ReplaceGoogleSearch.settings(), Default::default());
        settings.set("engine", SettingValue::Text("custom".into()));
        assert_eq!(search(&settings, "x"), None);
        settings.set("customEngineName", SettingValue::Text("Kagi".into()));
        settings.set("customEngineURL", SettingValue::Text("http://kagi.com/search?q=".into()));
        assert_eq!(search(&settings, "x"), None);
        settings.set("customEngineURL", SettingValue::Text("https://kagi.com/search?q=".into()));
        assert_eq!(search(&settings, "x"), Some(("Kagi".into(), "https://kagi.com/search?q=x".into())));
    }
}
