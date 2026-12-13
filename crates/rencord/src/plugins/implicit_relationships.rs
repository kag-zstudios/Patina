//! Port of Vencord's ImplicitRelationships: an "Implicit" tab on the Friends
//! page lists the people Discord reckons you talk to (its user affinities,
//! which the web client fetches too) who aren't on your friend list. Only
//! people RustCord already knows are listed: nobody is looked up one by one.
//! The client draws the tab (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "ImplicitRelationships";
pub const SORT_BY_AFFINITY: &str = "sortByAffinity";
/// Discord's relationship type for an implicit relationship.
pub const KIND: u8 = 5;

pub struct ImplicitRelationships;

impl Plugin for ImplicitRelationships {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows your implicit relationships in the Friends tab.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(SORT_BY_AFFINITY, "Sort by affinity", "Whether to sort implicit relationships by their affinity to you.", true)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn sorts_by_affinity_by_default() {
        assert!(!ImplicitRelationships.meta().default_enabled);
        assert!(PluginSettings::new(ImplicitRelationships.settings(), Default::default()).bool(SORT_BY_AFFINITY));
    }
}
