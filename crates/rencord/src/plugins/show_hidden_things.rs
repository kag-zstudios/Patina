//! Port of Vencord's ShowHiddenThings: what Discord's data already says but
//! Discord's client shows only to moderators. RustCord shows a member's
//! timeout (every member object carries `communication_disabled_until`) on
//! the member list and on their messages, and a server's paused invites,
//! discovery and onboarding in Server Info. Nothing more is asked of Discord.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ShowHiddenThings";

pub struct ShowHiddenThings;

impl Plugin for ShowHiddenThings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Displays various hidden & moderator-only things regardless of permissions.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showTimeouts", "Show timeouts", "Show member timeout icons in chat.", true),
            SettingDef::bool("showInvitesPaused", "Show invites paused", "Show whether a server's invites are paused, and its discovery and onboarding, in Server Info.", true),
        ]
    }
}

/// The hidden server flags Server Info shows, from the server's features:
/// (label, whether it's on).
pub fn server_flags(settings: &PluginSettings, features: &[String]) -> Vec<(&'static str, bool)> {
    if !settings.bool("showInvitesPaused") {
        return Vec::new();
    }
    let has = |f: &str| features.iter().any(|x| x == f);
    vec![
        ("Invites Paused", has("INVITES_DISABLED")),
        ("Discoverable", has("DISCOVERABLE")),
        ("Onboarding", has("GUILD_ONBOARDING")),
        ("Community", has("COMMUNITY")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn flags_from_features() {
        assert!(!ShowHiddenThings.meta().default_enabled);
        let mut s = PluginSettings::new(ShowHiddenThings.settings(), Default::default());
        let flags = server_flags(&s, &["INVITES_DISABLED".into(), "COMMUNITY".into()]);
        assert_eq!(flags, [("Invites Paused", true), ("Discoverable", false), ("Onboarding", false), ("Community", true)]);
        s.set("showInvitesPaused", SettingValue::Bool(false));
        assert!(server_flags(&s, &[]).is_empty());
    }
}
