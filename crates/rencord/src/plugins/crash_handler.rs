//! Port of Vencord's CrashHandler: a crash while RustCord draws its window is
//! survived instead of closing RustCord. The client catches it around the
//! frame's drawing, closes menus, popouts and dialogs, optionally goes home,
//! and says so. The panic is logged as any other. [`Recoveries`] keeps a crash
//! that comes back at once (every frame, say) from looping: it then closes
//! RustCord as it would without the plugin.

use crate::{Plugin, PluginMeta, SettingDef};
use std::time::{Duration, Instant};

pub const ID: &str = "CrashHandler";

/// No second recovery this soon after one.
const MIN_GAP: Duration = Duration::from_secs(5);
/// At most [`MAX_PER_WINDOW`] recoveries in this long (Vencord's five a minute).
const WINDOW: Duration = Duration::from_secs(60);
const MAX_PER_WINDOW: usize = 5;

pub struct CrashHandler;

impl Plugin for CrashHandler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "If drawing RustCord's window crashes, RustCord recovers instead of closing: open menus, popouts and dialogs close and a notice says so. A crash that comes straight back closes RustCord as usual.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        // Vencord's is off by default; RustCord draws every frame, so a crash tied
        // to what's open would come straight back unless something else is shown.
        vec![SettingDef::bool(
            "attemptToNavigateToHome",
            "Go home",
            "After recovering, go to Direct Messages, away from whatever crashed.",
            true,
        )]
    }
}

/// When RustCord recovered from crashes, to decide whether it may again.
#[derive(Default)]
pub struct Recoveries {
    at: Vec<Instant>,
}

impl Recoveries {
    /// Whether a crash at `now` may be recovered from (and if so, it counts).
    pub fn allow(&mut self, now: Instant) -> bool {
        self.at.retain(|t| now.saturating_duration_since(*t) < WINDOW);
        let too_soon = self.at.last().is_some_and(|t| now.saturating_duration_since(*t) < MIN_GAP);
        if too_soon || self.at.len() >= MAX_PER_WINDOW {
            return false;
        }
        self.at.push(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn starts_off_and_goes_home() {
        assert!(!CrashHandler.meta().default_enabled);
        assert!(PluginSettings::new(CrashHandler.settings(), Default::default()).bool("attemptToNavigateToHome"));
    }

    #[test]
    fn a_crash_straight_after_a_recovery_is_not_recovered_from() {
        let start = Instant::now();
        let mut r = Recoveries::default();
        assert!(r.allow(start));
        assert!(!r.allow(start + Duration::from_millis(16)), "the next frame");
        assert!(!r.allow(start + Duration::from_secs(4)));
        assert!(r.allow(start + Duration::from_secs(6)));
    }

    #[test]
    fn at_most_five_recoveries_a_minute() {
        let start = Instant::now();
        let mut r = Recoveries::default();
        for i in 0..5 {
            assert!(r.allow(start + Duration::from_secs(10 * i)), "recovery {i}");
        }
        assert!(!r.allow(start + Duration::from_secs(55)), "a sixth within the minute");
        assert!(r.allow(start + Duration::from_secs(70)), "the first has aged out");
    }
}
