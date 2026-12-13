//! Port of Vencord's ReplyTimestamp: the replied-to message's time at the
//! start of a reply's preview line.

use crate::{Plugin, PluginMeta};
use chrono::{DateTime, Local};

pub const ID: &str = "ReplyTimestamp";

pub struct ReplyTimestamp;

impl Plugin for ReplyTimestamp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ReplyTimestamp",
            description: "Shows a timestamp on replied-message previews.",
            authors: &["RustCord", "kag-zstudios"],
            vencord_equivalent: Some("ReplyTimestamp"),
            default_enabled: false,
        }
    }
}

/// Whether the replied-to message (`replied`) was sent the same local day
/// as the reply (`reply`), both ISO 8601: then only its time shows, as
/// Vencord does, else the day too.
pub fn same_day(replied: &str, reply: &str) -> bool {
    let day = |ts: &str| DateTime::parse_from_rfc3339(ts).ok().map(|d| d.with_timezone(&Local).date_naive());
    day(replied).is_some_and(|d| Some(d) == day(reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!ReplyTimestamp.meta().default_enabled);
    }

    #[test]
    fn the_same_day_shows_just_the_time() {
        // (Minutes apart at midday: the same day in every time zone.)
        assert!(same_day("2026-12-05T12:00:00+00:00", "2026-12-05T12:05:00.123000+00:00"));
        assert!(!same_day("2026-12-02T12:00:00+00:00", "2026-12-05T12:00:00+00:00"));
        assert!(!same_day("not a time", "2026-12-05T12:00:00+00:00"));
    }
}
