//! Port of Vencord's AddAttachments: while you edit a message, "Add files"
//! under the edit box adds new attachments, uploaded with the edit; the
//! message's attachments stay.

use crate::{Plugin, PluginMeta};
use discord::model::Id;
use serde_json::{json, Value};

pub const ID: &str = "AddAttachments";

/// Discord's limit of files on one message.
pub const MAX_FILES: usize = 10;

pub struct AddAttachments;

impl Plugin for AddAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "AddAttachments",
            description: "Allows you to add new attachments while editing messages. Uploading files with an edit is a request Discord's own client doesn't make.",
            authors: &["RustCord"],
            vencord_equivalent: Some("AddAttachments"),
            default_enabled: false,
        }
    }
}

/// How many more files a message with `existing` attachments and `added`
/// new ones can take.
pub fn room(existing: usize, added: usize) -> usize {
    MAX_FILES.saturating_sub(existing + added)
}

/// The edit's `attachments`: the ones the message keeps (by id), then the
/// newly stored files (Discord's upload entries).
pub fn attachments(keep: &[Id], stored: Vec<Value>) -> Value {
    Value::Array(keep.iter().map(|id| json!({ "id": id.to_string() })).chain(stored).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!AddAttachments.meta().default_enabled);
    }

    #[test]
    fn keeps_the_old_and_adds_the_new() {
        let v = attachments(&[Id(5)], vec![json!({ "id": "0", "filename": "a.png", "uploaded_filename": "x" })]);
        assert_eq!(v, json!([{ "id": "5" }, { "id": "0", "filename": "a.png", "uploaded_filename": "x" }]));
    }

    #[test]
    fn counts_room_left() {
        assert_eq!(room(3, 2), 5);
        assert_eq!(room(9, 4), 0);
    }
}
