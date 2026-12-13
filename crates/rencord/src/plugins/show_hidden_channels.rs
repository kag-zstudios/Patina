//! Port of Vencord's ShowHiddenChannels: channels you can't see stay in the
//! channel list, and opening one shows what RustCord knows of it instead of
//! its messages. The client lists and draws them (it looks the plugin up by
//! [`ID`]); this carries the switch, the settings and the rules below.
//!
//! Discord sends the channels you can't see obfuscated (flag 1 << 17): named
//! "___hidden___", without a topic, and with one overwrite denying @everyone.
//! Only channels sent in full still show their name, topic and who may see them.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ShowHiddenChannels";

pub struct ShowHiddenChannels;

impl Plugin for ShowHiddenChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows the channels you can't see in the channel list. Discord now hides most of what they hold, \
                so they usually show as \"No Access\", but voice channels still show who's connected.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "channelFilter",
                "Which hidden channels to show",
                "Other hidden channels only show their name and topic if Discord didn't hide them, but in voice channels you can still see who's connected.",
                "all",
                &[
                    ("all", "All hidden channels"),
                    ("voice", "Only voice and stage channels"),
                    ("voiceWithUsers", "Only voice and stage channels with users connected"),
                ],
            ),
            SettingDef::select(
                "showMode",
                "Show mode",
                "The mode used to display hidden channels.",
                "lockIcon",
                &[("lockIcon", "Plain style with Lock Icon instead"), ("muted", "Muted style with hidden eye icon on the right")],
            ),
        ]
    }
}

/// Whether a hidden channel shows in the list under the `channelFilter`
/// setting. `voice`: a voice or stage channel; `connected`: people in it.
pub fn shows(settings: &PluginSettings, voice: bool, connected: usize) -> bool {
    match settings.text("channelFilter").as_str() {
        "voice" => voice,
        "voiceWithUsers" => voice && connected > 0,
        _ => true,
    }
}

/// Hidden channels drawn muted, with an eye on the right, instead of with a lock.
pub fn muted_style(settings: &PluginSettings) -> bool {
    settings.text("showMode") == "muted"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    fn with(key: &str, value: &str) -> PluginSettings {
        let mut s = PluginSettings::new(ShowHiddenChannels.settings(), Default::default());
        s.set(key, SettingValue::Text(value.into()));
        s
    }

    #[test]
    fn every_hidden_channel_shows_with_a_lock_by_default() {
        assert!(!ShowHiddenChannels.meta().default_enabled);
        let s = PluginSettings::new(ShowHiddenChannels.settings(), Default::default());
        assert!(shows(&s, false, 0) && shows(&s, true, 0));
        assert!(!muted_style(&s));
        assert!(muted_style(&with("showMode", "muted")));
    }

    #[test]
    fn the_filter_keeps_voice_channels_and_those_with_people() {
        let voice = with("channelFilter", "voice");
        assert!(!shows(&voice, false, 3) && shows(&voice, true, 0));
        let busy = with("channelFilter", "voiceWithUsers");
        assert!(!shows(&busy, false, 3) && !shows(&busy, true, 0) && shows(&busy, true, 2));
    }
}
