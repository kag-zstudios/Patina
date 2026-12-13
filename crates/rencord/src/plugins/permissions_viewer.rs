//! Port of Vencord's PermissionsViewer: "View Permissions" in a member's,
//! a channel's and a server's menu lists what someone may do there and
//! which roles (or channel overwrites) let them. Read only: nothing is
//! changed or asked of Discord. The client draws it (it looks the plugin up
//! by [`ID`]); this carries the switch and the setting.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "PermissionsViewer";

pub struct PermissionsViewer;

impl Plugin for PermissionsViewer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "View the permissions a member has in a server or a channel, and which roles give them.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "permissionsSortOrder",
            "Permissions sort order",
            "The sort method used for defining which role grants a user a certain permission",
            "highestRole",
            &[("highestRole", "Highest Role"), ("lowestRole", "Lowest Role")],
        )]
    }
}

/// The roles granting a permission are listed lowest first, so the one
/// credited first is the lowest.
pub fn lowest_first(settings: &PluginSettings) -> bool {
    settings.text("permissionsSortOrder") == "lowestRole"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn the_highest_role_comes_first_by_default() {
        assert!(!PermissionsViewer.meta().default_enabled);
        let mut s = PluginSettings::new(PermissionsViewer.settings(), Default::default());
        assert!(!lowest_first(&s));
        s.set("permissionsSortOrder", SettingValue::Text("lowestRole".into()));
        assert!(lowest_first(&s));
    }
}
