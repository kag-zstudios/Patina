//! Port of Vencord's ValidUser: a mention of someone RustCord doesn't know
//! (shown as "@unknown-user") asks Discord for their profile when hovered,
//! then shows their name and opens their profile like any other mention.
//!
//! The request is the one hovering a name already sends ahead of the click
//! (`GET /users/{id}/profile`), once per person.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ValidUser";

pub struct ValidUser;

impl Plugin for ValidUser {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ValidUser",
            description: "Fix mentions for unknown users showing up as '@unknown-user' (hover over a mention to fix it).",
            authors: &["RustCord"],
            vencord_equivalent: Some("ValidUser"),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ValidUser.meta().default_enabled);
    }
}
