//! Port of Vencord's AlwaysExpandRoles: a profile card shows all of a
//! member's roles instead of three and "+N". The client checks the plugin by
//! [`ID`] where it draws the roles.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "AlwaysExpandRoles";

pub struct AlwaysExpandRoles;

impl Plugin for AlwaysExpandRoles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Always expands the role list in profile popouts",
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
        assert!(!AlwaysExpandRoles.meta().default_enabled);
        assert_eq!(AlwaysExpandRoles.meta().vencord_equivalent, Some(ID));
    }
}
