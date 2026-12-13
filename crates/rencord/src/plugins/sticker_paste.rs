//! Port of Vencord's StickerPaste: picking a sticker puts it in the message
//! box, and it goes with the next message you send, instead of being sent
//! straight away.

use crate::{Plugin, PluginMeta};
use discord::model::Id;

pub const ID: &str = "StickerPaste";

/// Discord's limit of stickers on one message.
pub const MAX_STICKERS: usize = 3;

pub struct StickerPaste;

impl Plugin for StickerPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "StickerPaste",
            description: "Makes picking a sticker in the sticker picker insert it into the chatbox instead of instantly sending.",
            authors: &["RustCord"],
            vencord_equivalent: Some("StickerPaste"),
            default_enabled: false,
        }
    }
}

/// Add a picked sticker (its id and format) to a draft's: once each, and
/// the oldest gives way past Discord's limit.
pub fn add(draft: &mut Vec<(Id, u8)>, sticker: (Id, u8)) {
    draft.retain(|s| s.0 != sticker.0);
    draft.push(sticker);
    if draft.len() > MAX_STICKERS {
        draft.remove(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!StickerPaste.meta().default_enabled);
    }

    #[test]
    fn keeps_three_once_each() {
        let mut d = Vec::new();
        for id in [1, 2, 1, 3, 4] {
            add(&mut d, (Id(id), 1));
        }
        // (Picking 1 again moved it last, so 2 gave way.)
        assert_eq!(d.iter().map(|s| s.0 .0).collect::<Vec<_>>(), [1, 3, 4]);
    }
}
