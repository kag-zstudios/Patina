//! Port of Vencord's OnePingPerDM: in a direct message that's already
//! unread, more messages from the same conversation don't play the message
//! sound again. The notification itself still shows. The client asks
//! [`should_ping`] before it plays the sound.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::channel_kind;

pub const ID: &str = "OnePingPerDM";

pub struct OnePingPerDm;

impl Plugin for OnePingPerDm {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "If someone sends you several messages in a direct message, you only hear the first one. Read the conversation to hear the next.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "channelToAffect",
                "Conversations",
                "Which direct messages play only one sound.",
                "both_dms",
                &[("both_dms", "Direct messages and group DMs"), ("user_dm", "Direct messages only"), ("group_dm", "Group DMs only")],
            ),
            SettingDef::bool("allowMentions", "@mentions still play", "Hear every message that @mentions you.", false),
            SettingDef::bool("allowEveryone", "@everyone and @here still play", "Hear every message that mentions @everyone or @here.", false),
        ]
    }
}

/// Whether a message in a channel of `kind` plays the message sound:
/// `was_unread` says whether the channel was unread before it arrived.
pub fn should_ping(settings: &PluginSettings, kind: u8, was_unread: bool, mentions_me: bool, mentions_everyone: bool) -> bool {
    let affected = match settings.text("channelToAffect").as_str() {
        "user_dm" => kind == channel_kind::DM,
        "group_dm" => kind == channel_kind::GROUP_DM,
        _ => kind == channel_kind::DM || kind == channel_kind::GROUP_DM,
    };
    !affected || !was_unread || (mentions_me && settings.bool("allowMentions")) || (mentions_everyone && settings.bool("allowEveryone"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn only_the_first_unread_message_pings() {
        assert!(!OnePingPerDm.meta().default_enabled);
        let mut s = PluginSettings::new(OnePingPerDm.settings(), Default::default());
        assert!(should_ping(&s, channel_kind::DM, false, false, false));
        assert!(!should_ping(&s, channel_kind::DM, true, false, false));
        assert!(!should_ping(&s, channel_kind::GROUP_DM, true, true, true));
        assert!(should_ping(&s, channel_kind::GUILD_TEXT, true, false, false));

        s.set("allowMentions", SettingValue::Bool(true));
        assert!(should_ping(&s, channel_kind::GROUP_DM, true, true, false));
        s.set("channelToAffect", SettingValue::Text("user_dm".into()));
        assert!(should_ping(&s, channel_kind::GROUP_DM, true, false, false));
        assert!(!should_ping(&s, channel_kind::DM, true, false, false));
    }
}
