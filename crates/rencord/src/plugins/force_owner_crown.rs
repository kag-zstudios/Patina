//! Port of Vencord's ForceOwnerCrown. Discord leaves the owner's crown out
//! of the member list when a hoisted role grants Administrator; with this on,
//! the client draws it for the owner anyway (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ForceOwnerCrown";

pub struct ForceOwnerCrown;

impl Plugin for ForceOwnerCrown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Force the owner crown next to usernames even if the server is large.",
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
        assert!(!ForceOwnerCrown.meta().default_enabled);
        assert_eq!(ForceOwnerCrown.meta().vencord_equivalent, Some(ID));
    }
}
