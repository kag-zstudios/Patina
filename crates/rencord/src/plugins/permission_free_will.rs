//! Port of Vencord's PermissionFreeWill. Like Discord's web client, RustCord
//! won't save a channel permission change that would take away your own
//! View Channel or Manage Permissions there ("Pretty sure you don't want to
//! do this"); Discord's server allows it. This plugin lets it through.
//! RustCord has no onboarding check to bypass (it doesn't read a server's
//! onboarding), so the second setting changes nothing yet.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::permissions::{MANAGE_ROLES, VIEW_CHANNEL};

pub const ID: &str = "PermissionFreeWill";

/// What you need to keep managing a channel's permissions.
const KEEP: u64 = VIEW_CHANNEL | MANAGE_ROLES;

pub struct PermissionFreeWill;

impl Plugin for PermissionFreeWill {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: lets you save channel permission changes that lock you out of the channel (losing View Channel or Manage Permissions there), which Discord's web client refuses. Discord itself allows them, and you may need someone else to undo them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("lockout", "Bypass the permission lockout prevention (\"Pretty sure you don't want to do this\")", "", true),
            SettingDef::bool(
                "onboarding",
                "Bypass the onboarding requirements (\"Making this change will make your server incompatible [...]\")",
                "RustCord doesn't check onboarding, so this changes nothing.",
                true,
            ),
        ]
    }
}

/// Whether the lockout check is skipped (the plugin's settings, if it's on).
pub fn bypasses_lockout(settings: Option<&PluginSettings>) -> bool {
    settings.is_some_and(|s| s.bool("lockout"))
}

/// A change taking your permissions in a channel from `before` to `after`
/// locks you out: you could see it and manage its permissions, and won't.
pub fn locks_out(before: u64, after: u64) -> bool {
    before & KEEP == KEEP && after & KEEP != KEEP
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn losing_view_or_manage_permissions_locks_you_out() {
        assert!(!PermissionFreeWill.meta().default_enabled);
        assert!(PermissionFreeWill.meta().description.starts_with("Risky:"));
        assert!(locks_out(KEEP, VIEW_CHANNEL));
        assert!(locks_out(KEEP | 1, MANAGE_ROLES));
        assert!(!locks_out(KEEP, KEEP));
        // Couldn't manage it before: nothing to lose.
        assert!(!locks_out(VIEW_CHANNEL, 0));
    }

    #[test]
    fn bypass_follows_the_setting() {
        let mut settings = PluginSettings::new(PermissionFreeWill.settings(), Default::default());
        assert!(!bypasses_lockout(None));
        assert!(bypasses_lockout(Some(&settings)));
        settings.set("lockout", SettingValue::Bool(false));
        assert!(!bypasses_lockout(Some(&settings)));
    }
}
