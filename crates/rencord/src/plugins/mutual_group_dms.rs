//! Port of Vencord's MutualGroupDMs: a "Mutual Groups" tab in someone's full
//! profile listing the group DMs you're both in. The client builds it (it
//! looks the plugin up by [`ID`]) from the channels RustCord already has.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "MutualGroupDMs";

pub struct MutualGroupDms;

impl Plugin for MutualGroupDms {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows mutual group dms in profiles",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// The tab's name for `n` shared groups, as Vencord words it.
pub fn tab_label(n: usize) -> String {
    match n {
        0 => "No Mutual Groups".into(),
        1 => "1 Mutual Group".into(),
        _ => format!("{n} Mutual Groups"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_count_groups() {
        assert!(!MutualGroupDms.meta().default_enabled);
        assert_eq!(tab_label(0), "No Mutual Groups");
        assert_eq!(tab_label(1), "1 Mutual Group");
        assert_eq!(tab_label(3), "3 Mutual Groups");
    }
}
