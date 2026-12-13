//! Port of Vencord's NewGuildSettings: when you join a server from RustCord
//! (an invite, once the server arrives over the gateway), your notification
//! settings for it are set to the ones chosen here in one settings request.
//! "Apply NewGuildSettings" in a server's menu applies them to any server.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::{json, Value};

pub const ID: &str = "NewGuildSettings";

/// Discord's user guild settings flag: only opted-in channels show.
const OPT_IN_CHANNELS_ON: u64 = 1 << 14;

pub struct NewGuildSettings;

impl Plugin for NewGuildSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: changes your notification settings for a server by itself as soon as you join it (mute, @everyone and role mentions, highlights, events, Show All Channels), which Discord's web client never does without you.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("guild", "Mute Guild automatically", "", true),
            SettingDef::select(
                "messages",
                "Server Notification Settings",
                "",
                "3",
                &[("0", "All messages"), ("1", "Only @mentions"), ("2", "Nothing"), ("3", "Server default")],
            ),
            SettingDef::bool("everyone", "Suppress @everyone and @here", "", true),
            SettingDef::bool("role", "Suppress All Role @mentions", "", true),
            SettingDef::bool("highlights", "Suppress Highlights automatically", "", true),
            SettingDef::bool("events", "Mute New Events automatically", "", true),
            SettingDef::bool("showAllChannels", "Show all channels automatically", "", true),
        ]
    }
}

/// The settings PATCH for one server. `flags` are its current user guild
/// settings flags, which only change to show every channel when the server
/// shows opted-in channels alone.
pub fn patch(settings: &PluginSettings, flags: u64) -> Value {
    let mut p = json!({
        "muted": settings.bool("guild"),
        "suppress_everyone": settings.bool("everyone"),
        "suppress_roles": settings.bool("role"),
        "mute_scheduled_events": settings.bool("events"),
        // Discord's highlight levels: 1 off, 0 the default.
        "notify_highlights": u8::from(settings.bool("highlights")),
    });
    if let Ok(level @ 0..=2) = settings.text("messages").parse::<u8>() {
        p["message_notifications"] = json!(level);
    }
    if settings.bool("showAllChannels") && flags & OPT_IN_CHANNELS_ON != 0 {
        p["flags"] = json!(flags & !OPT_IN_CHANNELS_ON);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn vencords_defaults_in_one_patch() {
        assert!(!NewGuildSettings.meta().default_enabled);
        assert!(NewGuildSettings.meta().description.starts_with("Risky:"));
        let settings = PluginSettings::new(NewGuildSettings.settings(), Default::default());
        assert_eq!(
            patch(&settings, 0),
            json!({ "muted": true, "suppress_everyone": true, "suppress_roles": true, "mute_scheduled_events": true, "notify_highlights": 1 })
        );
        assert_eq!(patch(&settings, OPT_IN_CHANNELS_ON | 1)["flags"], json!(1));
    }

    #[test]
    fn a_chosen_level_is_sent_and_server_default_is_not() {
        let mut settings = PluginSettings::new(NewGuildSettings.settings(), Default::default());
        settings.set("messages", SettingValue::Text("1".into()));
        settings.set("highlights", SettingValue::Bool(false));
        settings.set("showAllChannels", SettingValue::Bool(false));
        let p = patch(&settings, OPT_IN_CHANNELS_ON);
        assert_eq!(p["message_notifications"], json!(1));
        assert_eq!(p["notify_highlights"], json!(0));
        assert!(p.get("flags").is_none());
    }
}
