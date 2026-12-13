//! Port of Vencord's AccountPanelServerProfile: right-clicking your account
//! panel (bottom left) shows your profile as the open server sees it. The
//! client handles the clicks (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "AccountPanelServerProfile";
pub const PRIORITIZE: &str = "prioritizeServerProfile";

pub struct AccountPanelServerProfile;

impl Plugin for AccountPanelServerProfile {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Right click your account panel in the bottom left to view your profile in the current server.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            PRIORITIZE,
            "Prioritise Server Profile when left clicking your account panel",
            "Right click then opens the usual menu.",
            false,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn starts_off() {
        assert!(!AccountPanelServerProfile.meta().default_enabled);
        assert!(!PluginSettings::new(AccountPanelServerProfile.settings(), Default::default()).bool(PRIORITIZE));
    }
}
