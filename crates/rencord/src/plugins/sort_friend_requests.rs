//! Port of Vencord's SortFriendRequests: Pending lists the newest requests
//! first instead of by name, optionally with when each arrived. The client
//! sorts (it looks the plugin up by [`ID`]) with [`newest_first`].

use std::cmp::Ordering;

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "SortFriendRequests";
pub const SHOW_DATES: &str = "showDates";

pub struct SortFriendRequests;

impl Plugin for SortFriendRequests {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Sorts friend requests by date of receipt.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(SHOW_DATES, "Show dates on friend requests", "", false)]
    }
}

/// Orders two requests' `since` times (Discord's ISO 8601, which sorts as
/// text) newest first, with requests of unknown age last.
pub fn newest_first(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => b.cmp(a),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn newest_comes_first() {
        assert!(!SortFriendRequests.meta().default_enabled);
        assert!(!PluginSettings::new(SortFriendRequests.settings(), Default::default()).bool(SHOW_DATES));
        let mut v = vec![Some("2024-01-02T00:00:00+00:00"), None, Some("2025-03-01T00:00:00+00:00")];
        v.sort_by(|a, b| newest_first(*a, *b));
        assert_eq!(v, [Some("2025-03-01T00:00:00+00:00"), Some("2024-01-02T00:00:00+00:00"), None]);
    }
}
