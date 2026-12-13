//! Port of Vencord's FavoriteEmojiFirst: your favourite emoji lead the
//! ":name" suggestions in the message box.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "FavoriteEmojiFirst";

pub struct FavoriteEmojiFirst;

impl Plugin for FavoriteEmojiFirst {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FavoriteEmojiFirst",
            description: "Puts your favourite emoji first in the emoji autocomplete.",
            authors: &["RustCord"],
            vencord_equivalent: Some("FavoriteEmojiFirst"),
            default_enabled: false,
        }
    }
}

/// Where a suggestion goes among the others: favourites first, otherwise in
/// the order RustCord gives them (`rank`).
pub const fn order<R: Copy>(favourite: bool, rank: R) -> (bool, R) {
    (!favourite, rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favourites_lead_and_keep_their_order() {
        assert!(!FavoriteEmojiFirst.meta().default_enabled);
        let mut hits = [("exact", false, 0), ("fav-prefix", true, 1), ("prefix", false, 1), ("fav-contains", true, 2)];
        hits.sort_by_key(|h| order(h.1, h.2));
        assert_eq!(hits.map(|h| h.0), ["fav-prefix", "fav-contains", "exact", "prefix"]);
    }
}
