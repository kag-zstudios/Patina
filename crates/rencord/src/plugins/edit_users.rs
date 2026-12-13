//! Port of Vencord's EditUsers: how someone looks on this computer only, a
//! name, an avatar and a banner of your choosing, and their server or friend
//! nicknames ignored if you like. Set from "Edit User" in a member's menu.
//! The overrides live in the discord crate's name and picture getters, so
//! every place that asks those shows them. Pictures are https addresses you
//! type; RustCord fetches them like any picture, without your login.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::{Id, UserOverride};
use std::collections::{BTreeMap, HashMap};

pub const ID: &str = "EditUsers";

pub struct EditUsers;

impl Plugin for EditUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Customise how users appear in your Discord client. Avatar and banner URLs you enter are fetched from their sites.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text("users", "Edited users", "The edits, as JSON by user ID (Edit User in a member's menu writes them).", "{}", true)]
    }
}

/// The edits in the settings, by user (bad entries and non-https pictures dropped).
pub fn overrides(settings: &PluginSettings) -> HashMap<Id, UserOverride> {
    let map: BTreeMap<String, UserOverride> = serde_json::from_str(&settings.text("users")).unwrap_or_default();
    map.into_iter()
        .filter_map(|(id, mut o)| {
            let https = |u: &Option<String>| u.as_ref().filter(|u| u.starts_with("https://") && !u.contains(char::is_whitespace)).cloned();
            o.avatar_url = https(&o.avatar_url);
            o.banner_url = https(&o.banner_url);
            for name in [&mut o.username, &mut o.global_name] {
                *name = name.take().map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
            }
            Some((Id(id.parse().ok()?), o)).filter(|(_, o)| *o != UserOverride::default())
        })
        .collect()
}

/// The settings' JSON with `user`'s edit set (or removed when empty).
pub fn with_override(settings: &PluginSettings, user: Id, edit: UserOverride) -> String {
    let mut map: BTreeMap<String, UserOverride> = serde_json::from_str(&settings.text("users")).unwrap_or_default();
    if edit == UserOverride::default() {
        map.remove(&user.to_string());
    } else {
        map.insert(user.to_string(), edit);
    }
    serde_json::to_string_pretty(&map).unwrap_or_else(|_| "{}".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn edits_round_trip_and_unsafe_pictures_are_dropped() {
        assert!(!EditUsers.meta().default_enabled);
        let mut s = PluginSettings::new(EditUsers.settings(), Default::default());
        assert!(overrides(&s).is_empty());
        let edit = UserOverride { global_name: Some(" Ferris ".into()), avatar_url: Some("file:///c:/x.png".into()), banner_url: Some("https://example.com/b.png".into()), ..Default::default() };
        s.set("users", SettingValue::Text(with_override(&s, Id(42), edit)));
        let got = &overrides(&s)[&Id(42)];
        assert_eq!(got.global_name.as_deref(), Some("Ferris"));
        assert_eq!(got.avatar_url, None);
        assert_eq!(got.banner_url.as_deref(), Some("https://example.com/b.png"));
        s.set("users", SettingValue::Text(with_override(&s, Id(42), UserOverride::default())));
        assert!(overrides(&s).is_empty());
    }
}
