//! Port of Vencord's MessageLatency: a clock beside the time of a message
//! that took a while to reach Discord. A client picks a message's nonce
//! (a snowflake of when it was sent) and Discord its ID (when it arrived),
//! so the gap between the two is how long sending took.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "MessageLatency";

/// Discord's epoch (2015), in Unix milliseconds.
const DISCORD_EPOCH: u64 = 1_420_070_400_000;
/// A day: gaps beyond it are no delay but a nonce that isn't a snowflake.
const DAY_MS: i64 = 86_400_000;

pub struct MessageLatency;

impl Plugin for MessageLatency {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "MessageLatency",
            description: "Displays an indicator for messages that took at least a few seconds to send.",
            authors: &["RustCord"],
            vencord_equivalent: Some("MessageLatency"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::number("latency", "Threshold", "Show the indicator for messages that took at least this many seconds to send.", 2.0, 0.0, 60.0),
            SettingDef::bool("detectDiscordKotlin", "Detect old Discord Android clients", "Their nonces are Unix times rather than snowflakes, so they're read as such.", true),
            SettingDef::bool("showMillis", "Show milliseconds", "Show the delay to the millisecond.", false),
            SettingDef::bool("ignoreSelf", "Ignore your own messages", "Don't show the indicator on your messages.", false),
        ]
    }
}

/// How long a message took to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delay {
    pub ms: u64,
    /// The nonce was an old Discord Android client's Unix time.
    pub kotlin: bool,
}

/// The delay of the message `id` with `nonce`, if it's at least the
/// threshold in `settings`.
pub fn delay(settings: &PluginSettings, id: u64, nonce: u64) -> Option<Delay> {
    let arrived = (id >> 22) + DISCORD_EPOCH;
    let gap = |sent: u64| Some(arrived as i64 - sent as i64).filter(|d| d.abs() < DAY_MS);
    let (gap, kotlin) = match gap((nonce >> 22) + DISCORD_EPOCH) {
        Some(d) => (d, false),
        None if settings.bool("detectDiscordKotlin") => (gap(nonce)?, true),
        None => return None,
    };
    let mut ms = u64::try_from(gap).ok()?;
    if !settings.bool("showMillis") {
        ms = (ms + 500) / 1000 * 1000;
    }
    let threshold = (settings.number("latency").max(0.0) * 1000.0) as u64;
    (ms > 0 && ms >= threshold).then_some(Delay { ms, kotlin })
}

/// "1 minute, 5 seconds": the delay in words.
pub fn describe(ms: u64) -> String {
    let units = [(86_400_000, "day"), (3_600_000, "hour"), (60_000, "minute"), (1000, "second"), (1, "millisecond")];
    let mut left = ms;
    let mut parts = Vec::new();
    for (size, name) in units {
        let n = left / size;
        left %= size;
        if n > 0 {
            parts.push(format!("{n} {name}{}", if n == 1 { "" } else { "s" }));
        }
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    fn snowflake(unix_ms: u64) -> u64 {
        (unix_ms - DISCORD_EPOCH) << 22
    }

    fn settings() -> PluginSettings {
        PluginSettings::new(MessageLatency.settings(), Default::default())
    }

    #[test]
    fn only_slow_messages() {
        assert!(!MessageLatency.meta().default_enabled);
        let s = settings();
        let sent = 1_700_000_000_000;
        let id = snowflake(sent + 2_400);
        assert_eq!(delay(&s, id, snowflake(sent)), Some(Delay { ms: 2_000, kotlin: false }));
        assert_eq!(delay(&s, snowflake(sent + 900), snowflake(sent)), None);
        // Clocks running ahead.
        assert_eq!(delay(&s, snowflake(sent), snowflake(sent + 5_000)), None);
    }

    #[test]
    fn old_android_nonces_are_unix_times() {
        let mut s = settings();
        let sent = 1_700_000_000_000;
        let id = snowflake(sent + 3_000);
        assert_eq!(delay(&s, id, sent), Some(Delay { ms: 3_000, kotlin: true }));
        s.set("detectDiscordKotlin", SettingValue::Bool(false));
        assert_eq!(delay(&s, id, sent), None);
    }

    #[test]
    fn milliseconds_when_asked() {
        let mut s = settings();
        s.set("showMillis", SettingValue::Bool(true));
        let sent = 1_700_000_000_000;
        assert_eq!(delay(&s, snowflake(sent + 2_345), snowflake(sent)).map(|d| d.ms), Some(2_345));
        assert_eq!(describe(2_345), "2 seconds, 345 milliseconds");
        assert_eq!(describe(61_000), "1 minute, 1 second");
    }
}
