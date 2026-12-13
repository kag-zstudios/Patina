//! Port of Vencord's VoiceChatDoubleClick: a voice channel you aren't in
//! joins on a double click instead of a single one, so a stray click
//! doesn't put you in a call. The client checks the switch in the channel
//! list; the channel you're in still opens on a single click.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "VoiceChatDoubleClick";

pub struct VoiceChatDoubleClick;

impl Plugin for VoiceChatDoubleClick {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Join voice channels with a double click instead of a single click.",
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
        assert!(!VoiceChatDoubleClick.meta().default_enabled);
    }
}
