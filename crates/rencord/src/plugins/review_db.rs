//! Port of Vencord's ReviewDB: reviews of people on their profiles, from
//! ReviewDB (manti.vendicated.dev). A profile's reviews are asked for when it
//! is drawn (once every few minutes per person), which tells ReviewDB whose
//! profiles you open. Writing, deleting your own and reporting need ReviewDB's
//! token: "Authorise with ReviewDB" opens Discord's authorisation page in your
//! browser (you approve it there; RustCord never does), and you paste the
//! token ReviewDB then shows into "ReviewDB token", which RustCord keeps in
//! the OS credential store and sends to ReviewDB only.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Id;
use serde::Deserialize;
use serde_json::json;

pub const ID: &str = "ReviewDB";

pub const API_URL: &str = "https://manti.vendicated.dev/api/reviewdb";

/// Discord's authorisation page for ReviewDB's application (as Vencord's
/// modal asks: the `identify` scope, ReviewDB's redirect).
pub const AUTHORIZE_URL: &str = "https://discord.com/oauth2/authorize?client_id=915703782174752809&response_type=code&scope=identify&redirect_uri=https%3A%2F%2Fmanti.vendicated.dev%2Fapi%2Freviewdb%2Fauth";

/// Reviews asked for per profile (Vencord's page size).
pub const PER_PAGE: u32 = 50;

/// Vencord's flag for leaving out the "be respectful" review.
const WARNING_FLAG: u32 = 0b10;

pub struct ReviewDb;

impl Plugin for ReviewDb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ReviewDB",
            description: "Review other users (Adds a new settings to profiles). Reviews come from ReviewDB (manti.vendicated.dev), which is asked about the profiles you open.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ReviewDB"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::link(
                "authorize",
                "Authorise with ReviewDB",
                "Opens Discord's authorisation page for ReviewDB in your browser. Approve it there, then paste the token ReviewDB shows below.",
                AUTHORIZE_URL,
            ),
            SettingDef::secret("token", "ReviewDB token", "Needed to write, delete and report reviews. Kept in your OS credential store; sent only to ReviewDB.", "Paste ReviewDB's token (or its whole answer)"),
            SettingDef::bool("notifyReviews", "Notify about new reviews", "Notify about new reviews on startup.", true),
            SettingDef::bool("showWarning", "Show warning", "Display warning to be respectful at the top of the reviews list.", true),
            SettingDef::bool("hideTimestamps", "Hide timestamps", "Hide timestamps on reviews.", false),
            SettingDef::bool("hideBlockedUsers", "Hide blocked users", "Hide reviews from blocked users.", true),
        ]
    }
}

/// The token in what was pasted: the token itself, ReviewDB's JSON answer,
/// or an address with `token=` in it.
pub fn token(settings: &PluginSettings) -> Option<String> {
    let raw = settings.text("token");
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) {
        return v["token"].as_str().map(str::to_string).filter(|t| !t.is_empty());
    }
    if let Ok(u) = url::Url::parse(raw) {
        if let Some((_, t)) = u.query_pairs().find(|(k, _)| k == "token") {
            return Some(t.into_owned());
        }
    }
    // (A token is one word of printable ASCII.)
    raw.chars().all(|c| c.is_ascii_graphic()).then(|| raw.to_string())
}

/// Where a user's reviews are.
pub fn reviews_url(settings: &PluginSettings, user: Id) -> String {
    let mut url = format!("{API_URL}/users/{user}/reviews?");
    if !settings.bool("showWarning") {
        url.push_str(&format!("flags={WARNING_FLAG}&"));
    }
    url.push_str(&format!("limit={PER_PAGE}"));
    url
}

/// A request to ReviewDB (method, path under [`API_URL`], JSON body).
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub method: &'static str,
    pub path: String,
    pub body: Option<String>,
}

/// Write a review of `user`.
pub fn add(user: Id, comment: &str) -> Call {
    Call { method: "PUT", path: format!("/users/{user}/reviews"), body: Some(json!({ "userid": user.to_string(), "comment": comment }).to_string()) }
}

/// Delete one of your reviews (the path names the review, as Vencord's does).
pub fn delete(review: i64) -> Call {
    Call { method: "DELETE", path: format!("/users/{review}/reviews"), body: Some(json!({ "reviewid": review }).to_string()) }
}

pub fn report(review: i64) -> Call {
    Call { method: "PUT", path: "/reports".into(), body: Some(json!({ "reviewid": review }).to_string()) }
}

/// You, as ReviewDB knows you (blocked users, your newest review, a notice).
pub fn me() -> Call {
    Call { method: "POST", path: "/users".into(), body: None }
}

/// Mark ReviewDB's notice read.
pub fn read_notification(id: i64) -> Call {
    Call { method: "PATCH", path: format!("/notifications?id={id}"), body: None }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Sender {
    #[serde(rename = "discordID")]
    pub discord_id: String,
    pub username: String,
    #[serde(rename = "profilePhoto")]
    pub profile_photo: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Review {
    pub id: i64,
    pub comment: String,
    pub sender: Sender,
    pub timestamp: i64,
    #[serde(rename = "type")]
    pub kind: Option<u8>,
}

impl Review {
    /// ReviewDB's own notices (the "be respectful" one): not deletable or reportable.
    pub fn is_system(&self) -> bool {
        self.id == 0 || self.kind == Some(3)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Reviews {
    pub reviews: Vec<Review>,
    #[serde(rename = "reviewCount")]
    pub review_count: u64,
    #[serde(rename = "hasOptedOut")]
    pub has_opted_out: bool,
    pub message: Option<String>,
}

pub fn parse_reviews(body: &str) -> Option<Reviews> {
    serde_json::from_str(body).ok()
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Notification {
    pub id: i64,
    pub title: String,
    pub content: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Me {
    #[serde(rename = "lastReviewID")]
    pub last_review_id: i64,
    #[serde(rename = "blockedUsers")]
    pub blocked_users: Option<Vec<String>>,
    pub notification: Option<Notification>,
}

pub fn parse_me(body: &str) -> Option<Me> {
    serde_json::from_str(body).ok()
}

/// ReviewDB's message in an answer (`{"message": …}`), if any.
pub fn message(body: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(body).ok()?["message"].as_str().map(str::to_string).filter(|m| !m.is_empty())
}

/// The reviews to show: blocked authors' left out if asked.
pub fn shown<'a>(settings: &PluginSettings, reviews: &'a Reviews, blocked: &[String]) -> Vec<&'a Review> {
    let hide = settings.bool("hideBlockedUsers");
    reviews.reviews.iter().filter(|r| !(hide && blocked.contains(&r.sender.discord_id))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn reviews_are_read_and_written_as_vencord_does() {
        assert!(!ReviewDb.meta().default_enabled);
        let mut s = PluginSettings::new(ReviewDb.settings(), Default::default());
        assert_eq!(reviews_url(&s, Id(5)), "https://manti.vendicated.dev/api/reviewdb/users/5/reviews?limit=50");
        s.set("showWarning", SettingValue::Bool(false));
        assert!(reviews_url(&s, Id(5)).contains("flags=2&"));
        assert_eq!(token(&s), None);
        s.set("token", SettingValue::Text(r#" {"token":"abc.def"} "#.into()));
        assert_eq!(token(&s).as_deref(), Some("abc.def"));
        s.set("token", SettingValue::Text("https://reviewdb.mantikafasi.dev/api/redirect?token=xyz".into()));
        assert_eq!(token(&s).as_deref(), Some("xyz"));
        assert!(!s.saved_values().contains_key("token"));
        let body: serde_json::Value = serde_json::from_str(&add(Id(5), "nice").body.unwrap()).unwrap();
        assert_eq!(body, json!({ "userid": "5", "comment": "nice" }));
        assert_eq!(delete(9).path, "/users/9/reviews");
        let body = r#"{"reviews":[{"id":0,"comment":"Be nice","type":3,"sender":{"discordID":"1","username":"ReviewDB"}},{"id":9,"comment":"hi","timestamp":1700000000,"sender":{"discordID":"7","username":"bob","profilePhoto":"x"}}],"reviewCount":2,"hasOptedOut":false}"#;
        let r = parse_reviews(body).unwrap();
        assert!(r.reviews[0].is_system() && !r.reviews[1].is_system());
        assert_eq!(shown(&s, &r, &["7".into()]).len(), 1);
        s.set("hideBlockedUsers", SettingValue::Bool(false));
        assert_eq!(shown(&s, &r, &["7".into()]).len(), 2);
    }
}
