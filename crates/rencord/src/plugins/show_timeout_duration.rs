//! Port of Vencord's ShowTimeoutDuration: a timeout icon beside the names
//! of people who are timed out, with how much longer it lasts beside it or
//! in its tooltip. RustCord keeps when each timeout ends from the member
//! objects Discord already sends (with messages, member updates and chunks)
//! and asks for nothing more.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "ShowTimeoutDuration";

pub struct ShowTimeoutDuration;

impl Plugin for ShowTimeoutDuration {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ShowTimeoutDuration",
            description: "Shows how much longer a user's timeout will last, either in the timeout icon tooltip or next to it.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ShowTimeoutDuration"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "displayStyle",
            "Display style",
            "How to display the timeout duration.",
            "ssr",
            &[("tooltip", "In the tooltip"), ("ssr", "Next to the timeout icon")],
        )]
    }
}

/// Whether the time left goes next to the icon (else in its tooltip).
pub fn inline(settings: &PluginSettings) -> bool {
    settings.text("displayStyle") != "tooltip"
}

/// The time left until `until` (Unix seconds) at `now`, as Discord's
/// countdowns write it ("1d 2h 5m 9s", the leading zero units left out).
/// None once it's over.
pub fn remaining(until: i64, now: i64) -> Option<String> {
    let left = until - now;
    if left <= 0 {
        return None;
    }
    let parts = [(left / 86_400, "d"), (left / 3_600 % 24, "h"), (left / 60 % 60, "m"), (left % 60, "s")];
    let first = parts.iter().position(|(n, _)| *n > 0).unwrap_or(3);
    Some(parts[first..].iter().map(|(n, unit)| format!("{n}{unit}")).collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_vencord() {
        assert!(!ShowTimeoutDuration.meta().default_enabled);
        let s = PluginSettings::new(ShowTimeoutDuration.settings(), Default::default());
        assert!(inline(&s));
    }

    #[test]
    fn writes_the_time_left() {
        assert_eq!(remaining(100, 100), None);
        assert_eq!(remaining(130, 100).as_deref(), Some("30s"));
        assert_eq!(remaining(100 + 3_600 + 5, 100).as_deref(), Some("1h 0m 5s"));
        assert_eq!(remaining(100 + 2 * 86_400 + 61, 100).as_deref(), Some("2d 0h 1m 1s"));
    }
}
