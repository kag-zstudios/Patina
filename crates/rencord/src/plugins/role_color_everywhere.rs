//! Port of Vencord's RoleColorEverywhere: people's top role colour on their
//! @mentions in chat and their names in voice channels, and each role's
//! colour on its member list heading. The client checks the plugin by [`ID`]
//! and [`shows`] where it draws each.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "RoleColorEverywhere";

pub struct RoleColorEverywhere;

impl Plugin for RoleColorEverywhere {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds the top role colour anywhere possible",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(Place::ChatMentions.key(), "Chat mentions", "Show role colours in chat mentions", true),
            SettingDef::bool(Place::MemberList.key(), "Member list", "Show role colours in member list role headers", true),
            SettingDef::bool(Place::VoiceUsers.key(), "Voice users", "Show role colours in the voice chat user list", true),
        ]
    }
}

/// Where a role colour can go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    ChatMentions,
    MemberList,
    VoiceUsers,
}

impl Place {
    /// Vencord's setting key for this place.
    pub const fn key(self) -> &'static str {
        match self {
            Self::ChatMentions => "chatMentions",
            Self::MemberList => "memberList",
            Self::VoiceUsers => "voiceUsers",
        }
    }
}

/// Whether the plugin's settings colour `place`.
pub fn shows(settings: &PluginSettings, place: Place) -> bool {
    settings.bool(place.key())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_a_setting() {
        assert!(!RoleColorEverywhere.meta().default_enabled);
        let keys: Vec<&str> = RoleColorEverywhere.settings().iter().map(|s| s.key).collect();
        for place in [Place::ChatMentions, Place::MemberList, Place::VoiceUsers] {
            assert!(keys.contains(&place.key()));
        }
    }
}
