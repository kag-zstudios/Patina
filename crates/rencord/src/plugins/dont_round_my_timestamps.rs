//! Port of Vencord's DontRoundMyTimestamps: relative times ("3 years ago")
//! count down to whole units, as moment.js does with `Math.floor` rounding,
//! instead of to the nearest.

use crate::{Cx, Plugin, PluginMeta};
use std::sync::atomic::{AtomicBool, Ordering};

pub const ID: &str = "DontRoundMyTimestamps";

/// Read wherever RustCord words a relative time, which has no plugin list
/// at hand (markdown's `<t:…:R>`).
static ACTIVE: AtomicBool = AtomicBool::new(false);

pub struct DontRoundMyTimestamps;

impl Plugin for DontRoundMyTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "DontRoundMyTimestamps",
            description: "Always rounds relative timestamps down, so 7.6y becomes 7y instead of 8y.",
            authors: &["RustCord"],
            vencord_equivalent: Some("DontRoundMyTimestamps"),
            default_enabled: false,
        }
    }

    fn start(&mut self, _cx: &Cx) {
        ACTIVE.store(true, Ordering::Relaxed);
    }

    fn stop(&mut self, _cx: &Cx) {
        ACTIVE.store(false, Ordering::Relaxed);
    }
}

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// A relative time's wording: "a few seconds", "a minute", "5 minutes"…
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Seconds,
    Minute,
    Minutes(i64),
    Hour,
    Hours(i64),
    Day,
    Days(i64),
    Month,
    Months(i64),
    Year,
    Years(i64),
}

/// moment.js's `relativeTime` thresholds over units counted down, for a
/// time `secs` away (either way).
pub fn floored(secs: f64) -> Span {
    let s = secs.abs();
    let days = s / 86_400.0;
    // moment's months from days: 400 years of them over 400 years of days.
    let months = days * 4800.0 / 146_097.0;
    let [minutes, hours, days, years, months] = [s / 60.0, s / 3600.0, days, months / 12.0, months].map(|n| n.floor() as i64);
    if s < 45.0 {
        Span::Seconds
    } else if minutes <= 1 {
        Span::Minute
    } else if minutes < 45 {
        Span::Minutes(minutes)
    } else if hours <= 1 {
        Span::Hour
    } else if hours < 22 {
        Span::Hours(hours)
    } else if days <= 1 {
        Span::Day
    } else if days < 26 {
        Span::Days(days)
    } else if months <= 1 {
        Span::Month
    } else if months < 11 {
        Span::Months(months)
    } else if years <= 1 {
        Span::Year
    } else {
        Span::Years(years)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!DontRoundMyTimestamps.meta().default_enabled);
    }

    #[test]
    fn units_count_down() {
        const DAY: f64 = 86_400.0;
        assert_eq!(floored(30.0), Span::Seconds);
        assert_eq!(floored(-110.0), Span::Minute);
        assert_eq!(floored(44.0 * 60.0 + 59.0), Span::Minutes(44));
        assert_eq!(floored(5.9 * 3600.0), Span::Hours(5));
        assert_eq!(floored(25.9 * DAY), Span::Days(25));
        assert_eq!(floored(7.6 * 365.25 * DAY), Span::Years(7));
        assert_eq!(floored(1.9 * 365.25 * DAY), Span::Year);
    }
}
