//! Port of Vencord's AutoDNDWhilePlaying: while RustCord's game detection
//! (Settings → Experimental → Detect Running Games) finds a game running,
//! your status becomes the one chosen here, and the one you had comes back
//! when the game closes. One status change per start or stop, sent the way
//! the status menu sends it.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "AutoDNDWhilePlaying";

const STATUSES: &[(&str, &str)] = &[("online", "Online"), ("idle", "Idle"), ("dnd", "Do Not Disturb"), ("invisible", "Invisible")];

pub struct AutoDndWhilePlaying;

impl Plugin for AutoDndWhilePlaying {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: changes your status by itself (to Do Not Disturb, or the one you pick) while RustCord's game detection finds a game running, and puts it back when the game closes. Discord's web client never changes your status for you. Needs Detect Running Games (Settings → Experimental).",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select("statusToSet", "Status to set while playing a game", "", "dnd", STATUSES)]
    }
}

/// The status to set while playing (Do Not Disturb when the stored one is unknown).
pub fn playing_status(settings: &PluginSettings) -> &'static str {
    let chosen = settings.text("statusToSet");
    STATUSES.iter().map(|(v, _)| *v).find(|v| *v == chosen).unwrap_or("dnd")
}

/// A game started (`playing`) or every game stopped: the status to send, if
/// any, as Vencord decides it. `current` is your status now ("" counts as
/// online), `saved` the status to restore, kept between calls. Invisible
/// stays invisible, and a status you picked yourself meanwhile isn't undone.
pub fn transition(playing: bool, current: &str, target: &str, saved: &mut Option<String>) -> Option<String> {
    let current = if current.is_empty() { "online" } else { current };
    if playing {
        if current != target && current != "invisible" && saved.is_none() {
            *saved = Some(current.to_string());
            return Some(target.to_string());
        }
        return None;
    }
    let restore = saved.take()?;
    (current == target && restore != current).then_some(restore)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off_and_sets_dnd() {
        assert!(!AutoDndWhilePlaying.meta().default_enabled);
        assert!(AutoDndWhilePlaying.meta().description.starts_with("Risky:"));
        let settings = PluginSettings::new(AutoDndWhilePlaying.settings(), Default::default());
        assert_eq!(playing_status(&settings), "dnd");
    }

    #[test]
    fn one_change_each_way_and_back_to_what_you_had() {
        let mut saved = None;
        assert_eq!(transition(true, "idle", "dnd", &mut saved), Some("dnd".into()));
        // A second game, or the same one polled again: nothing more.
        assert_eq!(transition(true, "dnd", "dnd", &mut saved), None);
        assert_eq!(transition(false, "dnd", "dnd", &mut saved), Some("idle".into()));
        assert_eq!(transition(false, "idle", "dnd", &mut saved), None);
    }

    #[test]
    fn invisible_and_your_own_choices_are_left_alone() {
        let mut saved = None;
        assert_eq!(transition(true, "invisible", "dnd", &mut saved), None);
        assert_eq!(transition(true, "", "dnd", &mut saved), Some("dnd".into()));
        // You went Idle while playing: closing the game keeps Idle.
        assert_eq!(transition(false, "idle", "dnd", &mut saved), None);
        assert_eq!(saved, None);
    }
}
