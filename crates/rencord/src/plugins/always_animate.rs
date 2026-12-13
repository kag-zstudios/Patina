//! Port of Vencord's AlwaysAnimate: animated avatars and avatar decorations
//! play all the time instead of only on hover. The client reads the switch
//! once when it changes; RustCord's own rules still apply (nothing plays
//! with Reduced Motion on or while the window isn't focused).

use crate::{Plugin, PluginMeta};

pub const ID: &str = "AlwaysAnimate";

pub struct AlwaysAnimate;

impl Plugin for AlwaysAnimate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Animated avatars and avatar decorations play all the time, not only when you hover over them. Uses more CPU.",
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
        assert!(!AlwaysAnimate.meta().default_enabled);
    }
}
