//! Port of Vencord's RelationshipNotifier: a notice when a friend removes
//! you, a friend request to you is withdrawn, or a server or group removes
//! you. Removals RustCord made itself are left out. The client watches the
//! gateway's removals (it looks the plugin up by [`ID`]); while RustCord is
//! closed nothing is watched, so Vencord's "offline removals" isn't ported.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "RelationshipNotifier";
pub const FRIENDS: &str = "friends";
pub const FRIEND_REQUEST_CANCELS: &str = "friendRequestCancels";
pub const SERVERS: &str = "servers";
pub const GROUPS: &str = "groups";

pub struct RelationshipNotifier;

impl Plugin for RelationshipNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Notifies you when a friend, group chat, or server removes you.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(SERVERS, "Notify when removed from servers", "", true),
            SettingDef::bool(GROUPS, "Notify when removed from group chats", "", true),
            SettingDef::bool(FRIENDS, "Notify when removed from friends", "", true),
            SettingDef::bool(FRIEND_REQUEST_CANCELS, "Notify when a friend request is cancelled", "", true),
        ]
    }
}

/// What was taken away, for the notice's wording.
pub enum Removal<'a> {
    Friend(&'a str),
    FriendRequest(&'a str),
    Server(&'a str),
    Group(&'a str),
}

impl Removal<'_> {
    /// The setting that turns this kind of notice on.
    pub fn setting(&self) -> &'static str {
        match self {
            Self::Friend(_) => FRIENDS,
            Self::FriendRequest(_) => FRIEND_REQUEST_CANCELS,
            Self::Server(_) => SERVERS,
            Self::Group(_) => GROUPS,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::Friend(who) => format!("{who} removed you as a friend."),
            Self::FriendRequest(who) => format!("A friend request from {who} has been removed."),
            Self::Server(name) => format!("You were removed from the server {name}."),
            Self::Group(name) => format!("You were removed from the group {name}."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn notices_read_and_default_on() {
        assert!(!RelationshipNotifier.meta().default_enabled);
        let s = PluginSettings::new(RelationshipNotifier.settings(), Default::default());
        for r in [Removal::Friend("a"), Removal::FriendRequest("a"), Removal::Server("a"), Removal::Group("a")] {
            assert!(s.bool(r.setting()));
        }
        assert_eq!(Removal::Friend("wumpus").text(), "wumpus removed you as a friend.");
        assert_eq!(Removal::Server("Cats").text(), "You were removed from the server Cats.");
    }
}
