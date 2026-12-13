//! Port of Vencord's CharacterCounter: how long the message being written
//! is, against Discord's limit, under the message box's right edge.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "CharacterCounter";

pub struct CharacterCounter;

impl Plugin for CharacterCounter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CharacterCounter",
            description: "Adds a character counter to the chat input.",
            authors: &["RustCord"],
            vencord_equivalent: Some("CharacterCounter"),
            default_enabled: false,
        }
    }
}

/// How close a message of `len` is to `limit`: the counter's colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Fine,
    /// Three quarters of the way there.
    Near,
    /// Nine tenths of the way there, or over.
    Close,
}

pub fn level(len: usize, limit: usize) -> Level {
    if len * 10 >= limit * 9 {
        Level::Close
    } else if len * 4 >= limit * 3 {
        Level::Near
    } else {
        Level::Fine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!CharacterCounter.meta().default_enabled);
    }

    #[test]
    fn the_colour_warms_up_towards_the_limit() {
        assert_eq!(level(0, 2000), Level::Fine);
        assert_eq!(level(1499, 2000), Level::Fine);
        assert_eq!(level(1500, 2000), Level::Near);
        assert_eq!(level(1800, 2000), Level::Close);
        assert_eq!(level(2500, 2000), Level::Close);
    }
}
