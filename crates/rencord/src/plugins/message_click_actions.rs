//! Port of Vencord's MessageClickActions: hold Backspace and click a message
//! to delete it, double-click one to edit it (yours) or reply to it.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "MessageClickActions";

pub struct MessageClickActions;

impl Plugin for MessageClickActions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "MessageClickActions",
            description: "Hold Backspace and click to delete, double click to edit/reply.",
            authors: &["RustCord"],
            vencord_equivalent: Some("MessageClickActions"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enableDeleteOnClick", "Delete on click", "Enable delete on click while holding Backspace.", true),
            SettingDef::bool("enableDoubleClickToEdit", "Double click to edit", "Enable double click to edit your own messages.", true),
            SettingDef::bool("enableDoubleClickToReply", "Double click to reply", "Enable double click to reply.", true),
            SettingDef::bool("requireModifier", "Require a modifier", "Only do double click actions when Shift or Ctrl is held.", false),
        ]
    }
}

/// What a double click on a message does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleClick {
    Edit,
    Reply,
    Nothing,
}

/// `editable`: your own message that can still be edited. `modifier`: Shift
/// or Ctrl held.
pub fn double_click(settings: &PluginSettings, editable: bool, modifier: bool) -> DoubleClick {
    if settings.bool("requireModifier") && !modifier {
        DoubleClick::Nothing
    } else if editable && settings.bool("enableDoubleClickToEdit") {
        DoubleClick::Edit
    } else if settings.bool("enableDoubleClickToReply") {
        DoubleClick::Reply
    } else {
        DoubleClick::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off() {
        assert!(!MessageClickActions.meta().default_enabled);
    }

    #[test]
    fn double_click_edits_yours_and_replies_to_the_rest() {
        let mut s = PluginSettings::new(MessageClickActions.settings(), Default::default());
        assert_eq!(double_click(&s, true, false), DoubleClick::Edit);
        assert_eq!(double_click(&s, false, false), DoubleClick::Reply);
        s.set("enableDoubleClickToEdit", SettingValue::Bool(false));
        assert_eq!(double_click(&s, true, false), DoubleClick::Reply);
        s.set("requireModifier", SettingValue::Bool(true));
        assert_eq!(double_click(&s, false, false), DoubleClick::Nothing);
        assert_eq!(double_click(&s, false, true), DoubleClick::Reply);
    }
}
