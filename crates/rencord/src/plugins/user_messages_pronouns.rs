//! Port of Vencord's UserMessagesPronouns: people's pronouns after their
//! name on their messages. RustCord asks Discord for no profiles for this:
//! the pronouns show once a profile has been looked at (as Vencord's do).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "UserMessagesPronouns";

pub struct UserMessagesPronouns;

impl Plugin for UserMessagesPronouns {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "UserMessagesPronouns",
            description: "Adds pronouns to chat user messages.",
            authors: &["RustCord"],
            vencord_equivalent: Some("UserMessagesPronouns"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "pronounsFormat",
                "Format",
                "How the pronouns are written.",
                "LOWERCASE",
                &[("LOWERCASE", "Lowercase"), ("CAPITALIZED", "Capitalised")],
            ),
            SettingDef::bool("showSelf", "Show your own", "Show your own pronouns on your messages.", true),
        ]
    }
}

/// `pronouns` written as the settings ask.
pub fn format(settings: &PluginSettings, pronouns: &str) -> String {
    let lower = pronouns.trim().to_lowercase();
    if settings.text("pronounsFormat") != "CAPITALIZED" {
        return lower;
    }
    let mut start = true;
    lower
        .chars()
        .map(|c| {
            let out = if start { c.to_uppercase().next().unwrap_or(c) } else { c };
            start = !c.is_alphanumeric();
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn lowercase_or_capitalised() {
        assert!(!UserMessagesPronouns.meta().default_enabled);
        let mut s = PluginSettings::new(UserMessagesPronouns.settings(), Default::default());
        assert_eq!(format(&s, " They/Them "), "they/them");
        s.set("pronounsFormat", SettingValue::Text("CAPITALIZED".into()));
        assert_eq!(format(&s, "she/her any pronouns"), "She/Her Any Pronouns");
    }
}
