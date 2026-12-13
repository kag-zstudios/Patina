//! Port of Vencord's SpotifyShareCommands: `/track`, `/album` and `/artist`
//! send a link to what you're listening to on Spotify, as you could paste it.
//! What's playing comes from your own presence (any of your sessions), so
//! RustCord asks nobody for it. The client lists the commands and sends.

use crate::{Plugin, PluginMeta};
use serde_json::Value;

pub const ID: &str = "SpotifyShareCommands";

/// (name, description) of each command.
pub const COMMANDS: [(&str, &str); 3] = [
    ("track", "Send your current Spotify track to chat"),
    ("album", "Send your current Spotify album to chat"),
    ("artist", "Send your current Spotify artist to chat"),
];

pub struct SpotifyShareCommands;

impl Plugin for SpotifyShareCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Adds /track, /album and /artist, which send a link to the Spotify track, album or artist you're listening to.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// What Spotify plays for you, by Spotify ID.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playing {
    track: String,
    album: Option<String>,
    artist: Option<String>,
}

/// A Spotify ID: base 62, so it can only ever make a plain link.
fn spotify_id(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric())).map(String::from)
}

impl Playing {
    /// The first Spotify activity among your sessions (SESSIONS_REPLACE's list).
    pub fn from_sessions(sessions: &Value) -> Option<Self> {
        sessions.as_array()?.iter().flat_map(|s| s["activities"].as_array().into_iter().flatten()).find_map(|a| {
            if a["type"].as_u64() != Some(2) || !a["party"]["id"].as_str().is_some_and(|p| p.starts_with("spotify:")) {
                return None;
            }
            Some(Self {
                track: spotify_id(&a["sync_id"])?,
                album: spotify_id(&a["metadata"]["album_id"]),
                artist: a["metadata"]["artist_ids"].get(0).and_then(spotify_id),
            })
        })
    }

    /// The link `/track`, `/album` or `/artist` sends.
    pub fn link(&self, command: &str) -> Option<String> {
        let (kind, id) = match command {
            "track" => ("track", Some(&self.track)),
            "album" => ("album", self.album.as_ref()),
            "artist" => ("artist", self.artist.as_ref()),
            _ => return None,
        };
        id.map(|id| format!("https://open.spotify.com/{kind}/{id}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn starts_off() {
        assert!(!SpotifyShareCommands.meta().default_enabled);
    }

    #[test]
    fn links_what_any_session_plays() {
        let sessions = json!([
            { "session_id": "a", "activities": [{ "type": 0, "name": "Game" }] },
            { "session_id": "b", "activities": [{ "type": 2, "name": "Spotify", "sync_id": "4uLU6hMCjMI75M1A2tKUQC", "party": { "id": "spotify:1" }, "metadata": { "album_id": "6N9PS4QXF1D0OWPk0Sxtb4", "artist_ids": ["0gxyHStUsqpMadRV0Di1Qt", "x"] } }] },
        ]);
        let p = Playing::from_sessions(&sessions).unwrap();
        assert_eq!(p.link("track").as_deref(), Some("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC"));
        assert_eq!(p.link("album").as_deref(), Some("https://open.spotify.com/album/6N9PS4QXF1D0OWPk0Sxtb4"));
        assert_eq!(p.link("artist").as_deref(), Some("https://open.spotify.com/artist/0gxyHStUsqpMadRV0Di1Qt"));
    }

    #[test]
    fn nothing_without_spotify_or_with_odd_ids() {
        assert_eq!(Playing::from_sessions(&json!([{ "activities": [{ "type": 2, "name": "Music", "sync_id": "1" }] }])), None);
        let odd = json!([{ "activities": [{ "type": 2, "sync_id": "a/../b", "party": { "id": "spotify:1" } }] }]);
        assert_eq!(Playing::from_sessions(&odd), None);
        let no_album = json!([{ "activities": [{ "type": 2, "sync_id": "abc", "party": { "id": "spotify:1" } }] }]);
        assert_eq!(Playing::from_sessions(&no_album).unwrap().link("album"), None);
    }
}
