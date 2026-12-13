//! Port of Vencord's HideMedia: "Hide Media" in a message's menu tucks its
//! attachments and embeds away (on this PC, until RustCord closes); "Show
//! Media" brings them back. Nothing is sent: the message keeps its media on
//! Discord, and an edit only ever sends its text.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta};
use discord::model::{Attachment, Embed, Id, Message};
use std::collections::HashMap;

pub const ID: &str = "HideMedia";

#[derive(Default)]
pub struct HideMedia {
    hidden: HashMap<Id, (Vec<Attachment>, Vec<Embed>)>,
}

fn has_media(msg: &Message) -> bool {
    !msg.attachments.is_empty() || !msg.embeds.is_empty()
}

impl HideMedia {
    /// Hidden by this plugin and not loaded again since (a reloaded message
    /// brings its media back, and can be hidden again).
    fn is_hidden(&self, msg: &Message) -> bool {
        self.hidden.contains_key(&msg.id) && !has_media(msg)
    }
}

impl Plugin for HideMedia {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds \"Hide Media\" to a message's menu, which hides its attachments and embeds until you choose \"Show Media\".",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn message_update(&mut self, _cx: &Cx, _old: &Message, new: &mut Message) {
        // An edit (or a link's embed arriving) keeps a hidden message hidden.
        if let Some(stash) = self.hidden.get_mut(&new.id) {
            if !new.attachments.is_empty() {
                stash.0 = std::mem::take(&mut new.attachments);
            }
            if !new.embeds.is_empty() {
                stash.1 = std::mem::take(&mut new.embeds);
            }
        }
    }

    fn message_actions(&self, _cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        if self.is_hidden(msg) {
            vec![MessageAction { id: "show", label: "Show Media".into(), danger: false }]
        } else if has_media(msg) {
            vec![MessageAction { id: "hide", label: "Hide Media".into(), danger: false }]
        } else {
            Vec::new()
        }
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, msg: &mut Message) -> ActionOutcome {
        match action {
            "hide" if has_media(msg) => {
                self.hidden.insert(msg.id, (std::mem::take(&mut msg.attachments), std::mem::take(&mut msg.embeds)));
            }
            "show" if self.is_hidden(msg) => {
                if let Some((attachments, embeds)) = self.hidden.remove(&msg.id) {
                    msg.attachments = attachments;
                    msg.embeds = embeds;
                }
            }
            _ => {}
        }
        ActionOutcome::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingDef};

    fn msg() -> Message {
        Message { id: Id(1), attachments: vec![Attachment { filename: "cat.png".into(), ..Default::default() }], embeds: vec![Embed::default()], ..Default::default() }
    }

    fn labels(p: &HideMedia, cx: &Cx, m: &Message) -> Vec<String> {
        p.message_actions(cx, m).into_iter().map(|a| a.label).collect()
    }

    #[test]
    fn hides_and_shows_media() {
        let settings = PluginSettings::new(Vec::<SettingDef>::new(), Default::default());
        let cx = Cx { me: None, settings: &settings };
        let mut p = HideMedia::default();
        assert!(!p.meta().default_enabled);
        let mut m = msg();
        assert_eq!(labels(&p, &cx, &m), ["Hide Media"]);
        p.run_message_action(&cx, "hide", &mut m);
        assert!(m.attachments.is_empty() && m.embeds.is_empty());
        assert_eq!(labels(&p, &cx, &m), ["Show Media"]);

        // An embed arriving while hidden stays hidden, and comes back with the rest.
        let old = m.clone();
        m.embeds = vec![Embed { title: Some("new".into()), ..Default::default() }];
        p.message_update(&cx, &old, &mut m);
        assert!(m.embeds.is_empty());

        p.run_message_action(&cx, "show", &mut m);
        assert_eq!(m.attachments.len(), 1);
        assert_eq!(m.embeds[0].title.as_deref(), Some("new"));
        assert_eq!(labels(&p, &cx, &m), ["Hide Media"]);
    }

    #[test]
    fn a_reloaded_message_can_be_hidden_again() {
        let settings = PluginSettings::new(Vec::<SettingDef>::new(), Default::default());
        let cx = Cx { me: None, settings: &settings };
        let mut p = HideMedia::default();
        let mut m = msg();
        p.run_message_action(&cx, "hide", &mut m);
        let reloaded = msg();
        assert_eq!(labels(&p, &cx, &reloaded), ["Hide Media"]);
        assert!(labels(&p, &cx, &Message::default()).is_empty());
    }
}
