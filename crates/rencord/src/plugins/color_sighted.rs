//! Port of Vencord's ColorSighted: status dots are plain coloured dots, with
//! no crescent for Idle, bar for Do Not Disturb or hole for Invisible and
//! Offline, as before Discord's colour-blind shapes. The client reads the
//! plugin (by [`ID`]) when plugins change, not while drawing.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ColorSighted";

pub struct ColorSighted;

impl Plugin for ColorSighted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Removes the colourblind-friendly icons from statuses, just like 2015-2017 Discord.",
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
        assert!(!ColorSighted.meta().default_enabled);
    }
}
