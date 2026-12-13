//! Port of Vencord's MentionAvatars: a user's avatar inside their @mention
//! in chat. The client draws it (it looks the plugin up by [`ID`]) with the
//! picture it already shows for them elsewhere.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "MentionAvatars";

pub struct MentionAvatars;

impl Plugin for MentionAvatars {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows user avatars inside mentions",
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
        assert!(!MentionAvatars.meta().default_enabled);
        assert_eq!(MentionAvatars.meta().vencord_equivalent, Some(ID));
    }
}
