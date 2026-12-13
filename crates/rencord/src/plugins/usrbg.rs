//! Port of Vencord's USRBG: banners from USRBG's database
//! (usrbg.is-hardly.online) on profiles. The database (every user with a
//! USRBG banner) is downloaded once each time the plugin starts; the banners
//! themselves are pictures on USRBG's storage, fetched like any other picture
//! when a profile with one is drawn. Nothing is sent about you or whose
//! profiles you open.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Id;
use serde::Deserialize;
use std::collections::HashMap;

pub const ID: &str = "USRBG";

/// USRBG's database: every user with a banner.
pub const API_URL: &str = "https://usrbg.is-hardly.online/users";

/// Where USRBG's page explains how to get a banner of your own.
pub const GET_YOURS: &str = "https://github.com/AutumnVN/usrbg#how-to-request-your-own-usrbg-banner";

pub struct Usrbg;

impl Plugin for Usrbg {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "USRBG",
            description: "Displays user banners from USRBG, allowing anyone to get a banner without Nitro. Downloads USRBG's list of banners (usrbg.is-hardly.online) once when switched on.",
            authors: &["RustCord"],
            vencord_equivalent: Some("USRBG"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "nitroFirst",
            "Banner to use",
            "Banner to use if both Nitro and USRBG banners are present.",
            "true",
            &[("true", "Nitro banner"), ("false", "USRBG banner")],
        )]
    }
}

/// USRBG's answer: where the pictures are, and each user's picture version.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Database {
    endpoint: String,
    bucket: String,
    prefix: String,
    users: HashMap<String, String>,
}

impl Database {
    pub fn parse(json: &str) -> Option<Database> {
        let db: Database = serde_json::from_str(json).ok()?;
        // (Only https pictures: anything else isn't USRBG's storage.)
        db.endpoint.starts_with("https://").then_some(db)
    }

    /// `user`'s USRBG banner, if they have one.
    pub fn banner(&self, user: Id) -> Option<String> {
        let etag = self.users.get(&user.to_string())?;
        let etag: String = url::form_urlencoded::byte_serialize(etag.as_bytes()).collect();
        // (As Vencord builds it: the prefix is a path, slashes and all.)
        Some(format!("{}/{}/{}{user}?{etag}", self.endpoint.trim_end_matches('/'), self.bucket, self.prefix))
    }

    pub fn len(&self) -> usize {
        self.users.len()
    }

    pub fn is_empty(&self) -> bool {
        self.users.is_empty()
    }
}

/// The banner a profile shows: USRBG's unless "Nitro banner" is picked and
/// the profile has its own.
pub fn pick(settings: &PluginSettings, nitro: Option<String>, usrbg: Option<String>) -> Option<String> {
    let nitro_first = settings.text("nitroFirst") != "false";
    match (nitro, usrbg) {
        (Some(n), _) if nitro_first => Some(n),
        (n, u) => u.or(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn banners_come_from_usrbgs_storage_and_nitro_wins_unless_asked() {
        assert!(!Usrbg.meta().default_enabled);
        let db = Database::parse(r#"{"endpoint":"https://cdn.example","bucket":"usrbg","prefix":"v2/","users":{"42":"abc"}}"#).unwrap();
        assert_eq!(db.banner(Id(42)).as_deref(), Some("https://cdn.example/usrbg/v2/42?abc"));
        assert_eq!(db.banner(Id(7)), None);
        assert!(Database::parse(r#"{"endpoint":"http://x","bucket":"","prefix":"","users":{}}"#).is_none());
        let mut s = PluginSettings::new(Usrbg.settings(), Default::default());
        let (n, u) = (Some("nitro".to_string()), Some("usrbg".to_string()));
        assert_eq!(pick(&s, n.clone(), u.clone()).as_deref(), Some("nitro"));
        assert_eq!(pick(&s, None, u.clone()).as_deref(), Some("usrbg"));
        s.set("nitroFirst", SettingValue::Text("false".into()));
        assert_eq!(pick(&s, n.clone(), u).as_deref(), Some("usrbg"));
        assert_eq!(pick(&s, n, None).as_deref(), Some("nitro"));
    }
}
