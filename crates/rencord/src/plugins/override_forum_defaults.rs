//! Port of Vencord's OverrideForumDefaults: forums open in your own layout
//! and sort order instead of the ones the server picked. A choice made in a
//! forum's Sort & View menu still wins there. The client reads
//! [`defaults`] (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "OverrideForumDefaults";
pub const LAYOUT: &str = "defaultLayout";
pub const SORT_ORDER: &str = "defaultSortOrder";

pub struct OverrideForumDefaults;

impl Plugin for OverrideForumDefaults {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Allows you to override default forum layout/sort order. You can still change it on a per-channel basis.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(LAYOUT, "Default layout", "Which layout to use as default.", "list", &[("list", "List"), ("gallery", "Gallery")]),
            SettingDef::select(
                SORT_ORDER,
                "Default sort order",
                "Which sort order to use as default.",
                "activity",
                &[("activity", "Recently Active"), ("creation", "Date Posted")],
            ),
        ]
    }
}

/// The forum defaults the settings ask for: (sort by date posted, gallery).
pub fn defaults(settings: &PluginSettings) -> (bool, bool) {
    (settings.text(SORT_ORDER) == "creation", settings.text(LAYOUT) == "gallery")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn reads_the_choices() {
        assert!(!OverrideForumDefaults.meta().default_enabled);
        let mut s = PluginSettings::new(OverrideForumDefaults.settings(), Default::default());
        assert_eq!(defaults(&s), (false, false));
        s = PluginSettings::new(
            OverrideForumDefaults.settings(),
            [(LAYOUT.to_string(), SettingValue::Text("gallery".into())), (SORT_ORDER.to_string(), SettingValue::Text("creation".into()))].into(),
        );
        assert_eq!(defaults(&s), (true, true));
    }
}
