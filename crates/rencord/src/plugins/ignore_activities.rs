//! Port of Vencord's IgnoreActivities: games, Rich Presence and Spotify you
//! pick stay off your own status. Others see nothing of them; RustCord still
//! detects them. The client's presence leaves them out of what it sends.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::Value;

pub const ID: &str = "IgnoreActivities";

pub struct IgnoreActivities;

impl Plugin for IgnoreActivities {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Keeps the activities you pick (by type, application ID or name) off your status. Only your status: RustCord still detects them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("ignorePlaying", "Ignore playing", "Every \"Playing\" activity: detected games and Rich Presence.", false),
            SettingDef::bool("ignoreListening", "Ignore listening", "Every \"Listening to\" activity, such as Spotify.", false),
            SettingDef::bool("ignoreWatching", "Ignore watching", "Every \"Watching\" activity.", false),
            SettingDef::bool("ignoreCompeting", "Ignore competing", "Every \"Competing in\" activity.", false),
            SettingDef::text("idsList", "Ignored activities", "Application IDs or names, separated by commas or new lines.", "Minecraft, 356875570916753438", true),
        ]
    }
}

/// What to leave out of your status.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules {
    /// Activity types left out (0 playing, 2 listening, 3 watching, 5 competing).
    types: Vec<u64>,
    /// Application IDs and lowercase names.
    names: Vec<String>,
}

impl Rules {
    pub fn from_settings(settings: &PluginSettings) -> Self {
        let types = [("ignorePlaying", 0), ("ignoreListening", 2), ("ignoreWatching", 3), ("ignoreCompeting", 5)]
            .into_iter()
            .filter(|(key, _)| settings.bool(key))
            .map(|(_, kind)| kind)
            .collect();
        let names = settings.text("idsList").split([',', '\n']).map(str::trim).filter(|s| !s.is_empty()).map(str::to_lowercase).collect();
        Self { types, names }
    }

    /// Whether this presence activity stays off your status (a custom status never does).
    pub fn hides(&self, activity: &Value) -> bool {
        let kind = activity["type"].as_u64().unwrap_or(0);
        if kind == 4 {
            return false;
        }
        if self.types.contains(&kind) {
            return true;
        }
        let app = activity["application_id"].as_str().unwrap_or("");
        let name = activity["name"].as_str().unwrap_or("").to_lowercase();
        self.names.iter().any(|n| (!app.is_empty() && n == app) || *n == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;
    use serde_json::json;

    fn rules(values: &[(&str, SettingValue)]) -> Rules {
        let mut settings = PluginSettings::new(IgnoreActivities.settings(), Default::default());
        for (k, v) in values {
            settings.set(k, v.clone());
        }
        Rules::from_settings(&settings)
    }

    #[test]
    fn starts_off_and_hides_nothing() {
        assert!(!IgnoreActivities.meta().default_enabled);
        assert!(!rules(&[]).hides(&json!({ "type": 0, "name": "Minecraft" })));
    }

    #[test]
    fn by_type_by_name_and_by_application_never_the_custom_status() {
        let r = rules(&[
            ("ignoreListening", SettingValue::Bool(true)),
            ("idsList", SettingValue::Text("Team Fortress 2,\n 42".into())),
        ]);
        assert!(r.hides(&json!({ "type": 2, "name": "Spotify" })));
        assert!(r.hides(&json!({ "type": 0, "name": "team fortress 2" })));
        assert!(r.hides(&json!({ "type": 0, "name": "Some RPC", "application_id": "42" })));
        assert!(!r.hides(&json!({ "type": 0, "name": "Minecraft", "application_id": "7" })));
        assert!(!rules(&[("idsList", SettingValue::Text("Custom Status".into()))]).hides(&json!({ "type": 4, "name": "Custom Status" })));
    }
}
