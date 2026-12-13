//! Port of Vencord's GreetStickerPicker: right-click "Wave to …" in a new DM
//! to pick any of Discord's greet stickers (the Wumpus pack) instead of the
//! wave. It's sent through Discord's greet endpoint with the sticker chosen,
//! or as a normal sticker message. The pack's stickers come from Discord's
//! sticker pack list, which Discord's client loads too.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::Value;

pub const ID: &str = "GreetStickerPicker";

/// Discord's greet stickers: the Wumpus Beyond pack's.
pub const PACK_ID: &str = "847199849233514549";

pub struct GreetStickerPicker;

impl Plugin for GreetStickerPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Allows you to use any greet sticker instead of only the random one by right-clicking the 'Wave to say hi!' button.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "greetMode",
            "Greet mode",
            "Choose the greet mode",
            "Greet",
            &[("Greet", "Greet (you can only greet 3 times)"), ("Message", "Normal Message (you can greet spam)")],
        )]
    }
}

/// Send the pick as a normal sticker message rather than a greeting.
pub fn as_message(settings: &PluginSettings) -> bool {
    settings.text("greetMode") == "Message"
}

/// The greet stickers in Discord's pack list (`GET /sticker-packs`): (ID,
/// name, format type).
pub fn stickers(packs: &Value) -> Vec<(u64, String, u8)> {
    packs["sticker_packs"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["id"].as_str() == Some(PACK_ID))
        .and_then(|p| p["stickers"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s["id"].as_str()?.parse().ok()?, s["name"].as_str().unwrap_or("Sticker").to_string(), s["format_type"].as_u64().unwrap_or(1) as u8)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;
    use serde_json::json;

    #[test]
    fn reads_the_greet_pack() {
        assert!(!GreetStickerPicker.meta().default_enabled);
        let packs = json!({ "sticker_packs": [
            { "id": "1", "stickers": [{ "id": "9", "name": "Other" }] },
            { "id": PACK_ID, "stickers": [{ "id": "749054660769218631", "name": "Wave", "format_type": 3 }, { "id": "x", "name": "Bad" }] },
        ] });
        assert_eq!(stickers(&packs), [(749_054_660_769_218_631, "Wave".to_string(), 3)]);
        let mut s = PluginSettings::new(GreetStickerPicker.settings(), Default::default());
        assert!(!as_message(&s));
        s.set("greetMode", SettingValue::Text("Message".into()));
        assert!(as_message(&s));
    }
}
