//! Port of Vencord's Decor: custom avatar decorations from Decor
//! (decor.fieryflames.dev, pictures from ugc.decor.fieryflames.dev). The
//! people whose avatars are drawn are looked up in batches, each at most every
//! 4 hours, which tells Decor whose avatars you see. Picking your own needs
//! Decor's token: "Authorise with Decor" opens Discord's authorisation page in
//! your browser (you approve it there; RustCord never does), and you paste the
//! token Decor then shows into "Decor token" (kept in the OS credential
//! store, sent to Decor only). Making new decorations isn't supported.

use crate::{Plugin, PluginMeta, SettingDef};
use discord::model::Id;
use serde::Deserialize;
use std::collections::HashMap;

pub const ID: &str = "Decor";

pub const API_URL: &str = "https://decor.fieryflames.dev/api";
pub const CDN_URL: &str = "https://ugc.decor.fieryflames.dev";

/// Discord's authorisation page for Decor's application (as Vencord's modal asks).
pub const AUTHORIZE_URL: &str = "https://discord.com/oauth2/authorize?client_id=1096966363416899624&response_type=code&scope=identify&redirect_uri=https%3A%2F%2Fdecor.fieryflames.dev%2Fapi%2Fauthorize";

/// How long someone's decoration is kept before Decor is asked again (Vencord's).
pub const FETCH_COOLDOWN_SECS: u64 = 4 * 60 * 60;

/// Most users asked about in one request.
pub const MAX_BATCH: usize = 100;

pub struct Decor;

impl Plugin for Decor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "Decor",
            description: "Create and use your own custom avatar decorations, or pick your favorite from the presets. Decorations come from Decor (decor.fieryflames.dev), which is asked about the people whose avatars you see.",
            authors: &["RustCord"],
            vencord_equivalent: Some("Decor"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::link(
                "authorize",
                "Authorise with Decor",
                "To pick your own decoration (on your profile): opens Discord's authorisation page for Decor in your browser. Approve it there, then paste the token Decor shows below.",
                AUTHORIZE_URL,
            ),
            SettingDef::secret("token", "Decor token", "Kept in your OS credential store; sent only to Decor.", "Paste Decor's token"),
        ]
    }
}

/// Where these users' decorations are asked for.
pub fn users_url(ids: &[Id]) -> String {
    let list = serde_json::to_string(&ids.iter().map(Id::to_string).collect::<Vec<_>>()).unwrap_or_default();
    let enc: String = url::form_urlencoded::byte_serialize(list.as_bytes()).collect();
    format!("{API_URL}/users?ids={enc}")
}

/// Decor's answer: each user's decoration asset ("a_<hash>" when animated), or none.
pub fn parse_users(body: &str) -> Option<HashMap<Id, Option<String>>> {
    let map: HashMap<String, Option<String>> = serde_json::from_str(body).ok()?;
    Some(map.into_iter().filter_map(|(k, v)| Some((Id(k.parse().ok()?), v.filter(|a| valid_asset(a))))).collect())
}

fn valid_asset(a: &str) -> bool {
    !a.is_empty() && a.len() <= 80 && a.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// A decoration's picture: the moving one when `animate` and it has one.
pub fn asset_url(asset: &str, animate: bool) -> String {
    let still = asset.strip_prefix("a_").unwrap_or(asset);
    if animate && asset.starts_with("a_") { format!("{CDN_URL}/{asset}.png") } else { format!("{CDN_URL}/{still}.png") }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Decoration {
    pub hash: String,
    pub animated: bool,
    pub alt: Option<String>,
}

impl Decoration {
    pub fn asset(&self) -> String {
        format!("{}{}", if self.animated { "a_" } else { "" }, self.hash)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub decorations: Vec<Decoration>,
}

pub fn parse_decorations(body: &str) -> Option<Vec<Decoration>> {
    let mut d: Vec<Decoration> = serde_json::from_str(body).ok()?;
    d.retain(|d| valid_asset(&d.hash));
    Some(d)
}

pub fn parse_presets(body: &str) -> Option<Vec<Preset>> {
    let mut p: Vec<Preset> = serde_json::from_str(body).ok()?;
    for preset in &mut p {
        preset.decorations.retain(|d| valid_asset(&d.hash));
    }
    Some(p)
}

/// The token in what was pasted (Decor answers with the token as plain text).
pub fn token(settings: &crate::PluginSettings) -> Option<String> {
    let t = settings.text("token");
    let t = t.trim().trim_matches('"');
    (!t.is_empty() && t.chars().all(|c| c.is_ascii_graphic())).then(|| t.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingValue};

    #[test]
    fn decorations_are_looked_up_in_batches_and_drawn_from_decors_cdn() {
        assert!(!Decor.meta().default_enabled);
        assert_eq!(users_url(&[Id(1), Id(2)]), "https://decor.fieryflames.dev/api/users?ids=%5B%221%22%2C%222%22%5D");
        let m = parse_users(r#"{"1":"a_abc","2":null,"3":"../x"}"#).unwrap();
        assert_eq!(m[&Id(1)].as_deref(), Some("a_abc"));
        assert_eq!(m[&Id(2)], None);
        assert_eq!(m[&Id(3)], None, "not a hash");
        assert_eq!(asset_url("a_abc", true), "https://ugc.decor.fieryflames.dev/a_abc.png");
        assert_eq!(asset_url("a_abc", false), "https://ugc.decor.fieryflames.dev/abc.png");
        let d = parse_decorations(r#"[{"hash":"h1","animated":true,"alt":null}]"#).unwrap();
        assert_eq!(d[0].asset(), "a_h1");
        let mut s = PluginSettings::new(Decor.settings(), Default::default());
        s.set("token", SettingValue::Text(" \"tok\" ".into()));
        assert_eq!(token(&s).as_deref(), Some("tok"));
        assert!(!s.saved_values().contains_key("token"));
    }
}
