//! Port of Vencord's ShowConnections: someone's connected accounts in their
//! profile popout, not only in the full profile. The client draws them (it
//! looks the plugin up by [`ID`]) from the profile Discord already sent.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ShowConnections";

pub struct ShowConnections;

impl Plugin for ShowConnections {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Show connected accounts in user popouts",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ShowConnections.meta().default_enabled);
        assert_eq!(ShowConnections.meta().vencord_equivalent, Some(ID));
    }
}
