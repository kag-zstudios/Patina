//! Port of Vencord's ViewRaw: "View Raw" in a message's menu shows its text
//! as written (markdown, mentions and emoji as Discord stores them) and the
//! message's data as JSON, each with a copy button.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta};
use discord::model::Message;

pub const ID: &str = "ViewRaw";

pub struct ViewRaw;

impl Plugin for ViewRaw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ViewRaw",
            description: "Copy and view the raw content and data of any message.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ViewRaw"),
            default_enabled: false,
        }
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction { id: "view", label: "View Raw".into(), danger: false }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, msg: &mut Message) -> ActionOutcome {
        match action {
            "view" => ActionOutcome::ViewRaw { content: msg.content.clone(), json: json(msg) },
            _ => ActionOutcome::Nothing,
        }
    }
}

/// The message as indented JSON.
pub fn json(msg: &Message) -> String {
    serde_json::to_string_pretty(msg).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use discord::model::Id;

    #[test]
    fn shows_the_message_as_json() {
        assert!(!ViewRaw.meta().default_enabled);
        let msg = Message { id: Id(42), content: "**hi** <@1>".into(), ..Default::default() };
        let json = json(&msg);
        let back: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(back["content"], "**hi** <@1>");
        assert!(json.contains("\n  \"id\""), "indented");
    }
}
