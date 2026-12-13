//! Port of Vencord's StreamerModeOnStream: Streamer Mode turns on when your
//! Go Live stream starts and off when it ends. Streamer Mode is RustCord's
//! own setting, so nothing is sent; the client switches it.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "StreamerModeOnStream";

pub struct StreamerModeOnStream;

impl Plugin for StreamerModeOnStream {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Turns Streamer Mode on when you start streaming in a call, and off when your stream ends.",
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
        let meta = StreamerModeOnStream.meta();
        assert_eq!(meta.vencord_equivalent, Some(ID));
        assert!(!meta.default_enabled);
    }
}
