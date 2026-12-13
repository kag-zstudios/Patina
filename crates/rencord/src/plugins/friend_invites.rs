//! Port of Vencord's FriendInvites: `/create friend invite`, `/view friend
//! invites` and `/revoke friend invites`, through Discord's friend invite
//! endpoints (`/users/@me/invites`, which Discord's client uses for its own
//! friend invites). The answer is shown to you only, never sent.

use crate::{Plugin, PluginMeta};
use serde_json::Value;

pub const ID: &str = "FriendInvites";

/// The tag of the commands' requests (`<TAG><command>`).
pub const TAG: &str = "friendinvites:";

/// Where Discord keeps your friend invites.
pub const PATH: &str = "/users/@me/invites";

/// The commands, with Vencord's names and descriptions.
pub const COMMANDS: [(&str, &str); 3] = [
    ("create friend invite", "Generates a friend invite link."),
    ("view friend invites", "View a list of all generated friend invites."),
    ("revoke friend invites", "Revokes all generated friend invites."),
];

pub struct FriendInvites;

impl Plugin for FriendInvites {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Create and manage friend invite links via slash commands (/create friend invite, /view friend invites, /revoke friend invites).",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// What a command asks of Discord: (method, body).
pub fn request(command: &str) -> Option<(&'static str, Option<Value>)> {
    match command {
        "create friend invite" => Some(("POST", Some(serde_json::json!({})))),
        "view friend invites" => Some(("GET", None)),
        "revoke friend invites" => Some(("DELETE", None)),
        _ => None,
    }
}

/// When an invite runs out, in your time zone.
fn expiry(invite: &Value) -> String {
    invite["expires_at"]
        .as_str()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|t| t.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "never".into())
}

fn line(invite: &Value, uses: bool) -> Option<String> {
    let code = invite["code"].as_str()?;
    let max = invite["max_uses"].as_u64().map_or_else(|| "?".into(), |m| m.to_string());
    let count = if uses { format!("Uses: {}/{max}", invite["uses"].as_u64().unwrap_or(0)) } else { format!("Max uses: {max}") };
    Some(format!("discord.gg/{code} · Expires: {} · {count}", expiry(invite)))
}

/// Discord's answer to `command`, as Vencord words it.
pub fn describe(command: &str, answer: &Value) -> String {
    match command {
        "create friend invite" => line(answer, false).unwrap_or_else(|| "Discord didn't return an invite.".into()),
        "view friend invites" => {
            let lines: Vec<String> = answer.as_array().into_iter().flatten().filter_map(|i| line(i, true)).collect();
            if lines.is_empty() { "You have no active friend invites!".into() } else { lines.join("\n") }
        }
        _ => "All friend invites have been revoked.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn words_discords_answers() {
        assert!(!FriendInvites.meta().default_enabled);
        assert_eq!(request("view friend invites"), Some(("GET", None)));
        assert_eq!(request("nope"), None);
        let one = json!({ "code": "abc", "max_uses": 5, "uses": 2, "expires_at": null });
        assert_eq!(describe("create friend invite", &one), "discord.gg/abc · Expires: never · Max uses: 5");
        assert_eq!(describe("view friend invites", &json!([one])), "discord.gg/abc · Expires: never · Uses: 2/5");
        assert_eq!(describe("view friend invites", &json!([])), "You have no active friend invites!");
        assert_eq!(describe("revoke friend invites", &json!([])), "All friend invites have been revoked.");
    }
}
