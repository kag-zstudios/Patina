//! Port of Vencord's WhoReacted: the avatars of the people who reacted,
//! beside each reaction's count.
//!
//! Discord shows them without being hovered, so RustCord asks Discord who
//! reacted for every reaction on screen, once each: the avatars come from
//! those answers, kept per reaction and brought up to date as people react
//! and take their reactions back ([`Reactors::note`]).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::{Id, User};

pub const ID: &str = "WhoReacted";
/// At most this many avatars per reaction, the rest as a "+N" badge: Discord
/// shows four and counts the rest (measured on its client, 2026-12-13).
pub const MAX_AVATARS: usize = 4;

pub struct WhoReacted;

impl Plugin for WhoReacted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "WhoReacted",
            description: "Shows the avatars of the people who reacted beside each reaction's count, as Discord's do: RustCord asks who reacted for the reactions on screen, and keeps the answers as people react and take their reactions back.",
            authors: &["RustCord", "kag-zstudios"],
            vencord_equivalent: Some("WhoReacted"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("clickableAvatars", "Clickable avatars", "Clicking an avatar opens that person's profile instead of adding the reaction.", true),
            SettingDef::number("reactionLimit", "Reaction limit", "Only show avatars on messages with at most this many reactions.", 8.0, 1.0, 10.0),
            SettingDef::number("reactorLimit", "Reactor limit", "Only show avatars on reactions with at most this many people (0 shows them always).", 0.0, 0.0, 100.0),
            SettingDef::bool("disableReadOnlyChannels", "Not in read-only channels", "Don't show avatars in channels you can't send messages in, such as announcement channels.", false),
        ]
    }
}

/// Whether a message with `reactions` reactions shows avatars at all.
pub fn shows_on_message(settings: &PluginSettings, reactions: usize) -> bool {
    reactions as f64 <= settings.number("reactionLimit").round()
}

/// Whether a reaction used `count` times shows its avatars.
pub fn shows_on_reaction(settings: &PluginSettings, count: u32) -> bool {
    let limit = settings.number("reactorLimit").round();
    limit <= 0.0 || f64::from(count) <= limit
}

/// One person who reacted, with their avatar's address worked out once.
#[derive(Clone, Debug)]
pub struct Reactor {
    pub user: User,
    pub avatar: String,
}

impl Reactor {
    pub fn new(user: User) -> Self {
        let avatar = user.avatar_or_default(32);
        Self { user, avatar }
    }
}

/// Some of the people who used a reaction, while it was used `count` times.
#[derive(Clone, Debug)]
pub struct Reactors {
    pub count: u32,
    pub users: Vec<Reactor>,
}

impl Reactors {
    pub fn new(count: u32, users: Vec<User>) -> Self {
        Self { count, users: users.into_iter().map(Reactor::new).collect() }
    }

    /// Whether a lookup that found `found` people while the reaction was
    /// used `count` times tells more than `known`.
    pub fn is_news(known: Option<&Self>, count: u32, found: usize) -> bool {
        known.is_none_or(|k| k.count != count || k.users.len() < found)
    }

    /// `user` reacted (`add`) or took their reaction back, which moved its
    /// count from `before` to `after` (the same when Discord confirms your
    /// own, already counted). `who` is them, if known. False when this list
    /// missed an earlier change and should be forgotten.
    pub fn note(&mut self, before: u32, after: u32, user: Id, add: bool, who: Option<&User>) -> bool {
        if self.count != before {
            return false;
        }
        if !add {
            self.users.retain(|r| r.user.id != user);
        } else if let Some(who) = who.filter(|_| !self.users.iter().any(|r| r.user.id == user)) {
            self.users.insert(0, Reactor::new(who.clone()));
        }
        self.count = after;
        true
    }

    /// The avatars to show while the reaction is used `count` times; none
    /// when this list is from another count.
    pub fn shown(&self, count: u32) -> &[Reactor] {
        if self.count == count {
            &self.users[..self.users.len().min(MAX_AVATARS)]
        } else {
            &[]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: u64) -> User {
        User { id: Id(id), username: format!("user{id}"), ..Default::default() }
    }

    fn ids(r: &Reactors, count: u32) -> Vec<u64> {
        r.shown(count).iter().map(|r| r.user.id.0).collect()
    }

    #[test]
    fn defaults_match_vencord() {
        let meta = WhoReacted.meta();
        assert_eq!(meta.id, ID);
        assert!(meta.default_enabled, "Discord shows them, so RustCord does too");
        let settings = PluginSettings::new(WhoReacted.settings(), Default::default());
        assert!(settings.bool("clickableAvatars"));
        assert!(!settings.bool("disableReadOnlyChannels"));
        assert!(shows_on_message(&settings, 8));
        assert!(!shows_on_message(&settings, 9));
        assert!(shows_on_reaction(&settings, 5000), "a reactor limit of 0 always shows");
    }

    #[test]
    fn the_reactor_limit_hides_busy_reactions() {
        let mut settings = PluginSettings::new(WhoReacted.settings(), Default::default());
        settings.set("reactorLimit", crate::SettingValue::Number(3.0));
        assert!(shows_on_reaction(&settings, 3));
        assert!(!shows_on_reaction(&settings, 4));
    }

    #[test]
    fn shows_at_most_four_and_only_for_its_count() {
        let r = Reactors::new(7, (1..=7).map(user).collect());
        assert_eq!(ids(&r, 7), [1, 2, 3, 4]);
        assert!(r.shown(8).is_empty(), "a count it doesn't know about shows nothing");
    }

    #[test]
    fn a_longer_lookup_or_a_new_count_is_news() {
        let r = Reactors::new(5, (1..=3).map(user).collect());
        assert!(Reactors::is_news(None, 5, 3));
        assert!(!Reactors::is_news(Some(&r), 5, 3));
        assert!(Reactors::is_news(Some(&r), 5, 5), "the Reactions dialog's longer list");
        assert!(Reactors::is_news(Some(&r), 6, 3));
    }

    #[test]
    fn follows_reactions_coming_and_going() {
        let mut r = Reactors::new(2, vec![user(1), user(2)]);
        assert!(r.note(2, 3, Id(3), true, Some(&user(3))));
        assert_eq!(ids(&r, 3), [3, 1, 2], "the newest first");
        assert!(r.note(3, 2, Id(1), false, None));
        assert_eq!(ids(&r, 2), [3, 2]);
        // Someone RustCord knows nothing of: still counted, just not shown.
        assert!(r.note(2, 3, Id(9), true, None));
        assert_eq!(ids(&r, 3), [3, 2]);
    }

    #[test]
    fn your_own_reaction_counts_once() {
        let mut r = Reactors::new(1, vec![user(1)]);
        // Shown at once, then Discord's echo with the count already moved.
        assert!(r.note(1, 2, Id(5), true, Some(&user(5))));
        assert!(r.note(2, 2, Id(5), true, Some(&user(5))));
        assert_eq!(ids(&r, 2), [5, 1]);
    }

    #[test]
    fn a_missed_change_forgets_the_list() {
        let mut r = Reactors::new(2, vec![user(1), user(2)]);
        assert!(!r.note(4, 5, Id(3), true, Some(&user(3))));
    }
}
