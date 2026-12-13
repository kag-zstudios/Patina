//! Port of Vencord's BetterSessions, its exact times: each device under
//! Settings → My Account → Logged-in Devices shows when it was last used, from
//! the list RustCord already asks Discord for. (Vencord's custom names and
//! new-session checks are left out: the checks ask Discord for the list on a
//! timer, which Discord's own client never does.)

use crate::{Plugin, PluginMeta};
use serde_json::Value;

pub const ID: &str = "BetterSessions";

pub struct BetterSessions;

impl Plugin for BetterSessions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Shows the exact time each of your logged-in devices was last used, under Settings → My Account.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// When a device of `/auth/sessions` was last used (an ISO 8601 time), if Discord says.
pub fn last_used(session: &Value) -> Option<&str> {
    session["approx_last_used_time"].as_str().filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn starts_off_and_reads_the_last_use() {
        assert!(!BetterSessions.meta().default_enabled);
        assert_eq!(last_used(&json!({ "approx_last_used_time": "2026-12-01T10:00:00+00:00" })), Some("2026-12-01T10:00:00+00:00"));
        assert_eq!(last_used(&json!({ "id_hash": "x" })), None);
    }
}
