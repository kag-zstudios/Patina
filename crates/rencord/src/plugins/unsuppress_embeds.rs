//! Port of Vencord's UnsuppressEmbeds: "Unsuppress Embeds" in the message
//! menu brings back embeds someone removed (and "Suppress Embeds" removes
//! them), on your own messages or where you may manage messages.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "UnsuppressEmbeds";

/// Discord's SUPPRESS_EMBEDS message flag.
pub const SUPPRESS_EMBEDS: u64 = 1 << 2;

pub struct UnsuppressEmbeds;

impl Plugin for UnsuppressEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "UnsuppressEmbeds",
            description: "Allows you to unsuppress embeds in messages. Unsuppressing is a request Discord's own client never makes (it only removes embeds).",
            authors: &["RustCord"],
            vencord_equivalent: Some("UnsuppressEmbeds"),
            default_enabled: false,
        }
    }
}

/// The menu row for a message with these `flags`: its label, and whether it
/// shows as dangerous. None when there's nothing to suppress or bring back.
pub fn menu_row(flags: u64, has_embeds: bool) -> Option<(&'static str, bool)> {
    if flags & SUPPRESS_EMBEDS != 0 {
        Some(("Unsuppress Embeds", false))
    } else if has_embeds {
        Some(("Suppress Embeds", true))
    } else {
        None
    }
}

/// The message's flags with its embeds' suppression flipped.
pub fn toggled(flags: u64) -> u64 {
    flags ^ SUPPRESS_EMBEDS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!UnsuppressEmbeds.meta().default_enabled);
    }

    #[test]
    fn offers_the_right_row() {
        assert_eq!(menu_row(SUPPRESS_EMBEDS | 1, false), Some(("Unsuppress Embeds", false)));
        assert_eq!(menu_row(0, true), Some(("Suppress Embeds", true)));
        assert_eq!(menu_row(0, false), None);
    }

    #[test]
    fn flips_only_the_suppression() {
        assert_eq!(toggled(SUPPRESS_EMBEDS | 1), 1);
        assert_eq!(toggled(1), SUPPRESS_EMBEDS | 1);
    }
}
