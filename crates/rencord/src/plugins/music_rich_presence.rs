//! Port of Vencord's MusicRichPresence: what you're scrobbling on Last.fm
//! (ws.audioscrobbler.com, with your API key) or ListenBrainz
//! (api.listenbrainz.org, or your own instance) shows as an activity in the
//! presence RustCord already sends. Asked every 16 seconds while the plugin is
//! on and has a username; the album art is handed to Discord as Vencord does
//! (Discord fetches it). Without an API key Last.fm isn't asked: Vencord reads
//! Last.fm's web page instead, which RustCord doesn't.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::{json, Value};

pub const ID: &str = "MusicRichPresence";

/// The Discord application Vencord's activity is shown as (its pictures:
/// "lastfm-large", "placeholder"…).
pub const APP_ID: &str = "1108588077900898414";

/// How often the scrobbler is asked (Vencord's interval).
pub const EVERY_SECS: u64 = 16;

/// Last.fm's placeholder cover: no album art.
const LASTFM_PLACEHOLDER: &str = "2a96cbd8b46e442fc41c2b86b821562f";

pub struct MusicRichPresence;

impl Plugin for MusicRichPresence {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "MusicRichPresence",
            description: "Rich Presence for Last.FM/Listenbrainz. Asks Last.fm (ws.audioscrobbler.com) or ListenBrainz (api.listenbrainz.org, or your instance) what you're playing every 16 seconds while on.",
            authors: &["RustCord"],
            vencord_equivalent: Some("MusicRichPresence"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "scrobblerBackend",
                "Scrobbler",
                "The scrobbler backend to use.",
                "lastfm",
                &[("lastfm", "Last.FM"), ("listenbrainz", "ListenBrainz"), ("listenbrainz-compatible", "ListenBrainz Compatible (self-hosted)")],
            ),
            SettingDef::text("instanceBaseURL", "Instance base URL", "The base url of your ListenBrainz instance (self-hosted only).", "https://example.org", false),
            SettingDef::text("instanceAPIBaseUrl", "Instance API base URL", "The base url of your ListenBrainz API (self-hosted only).", "https://api.example.org", false),
            SettingDef::secret("apiKey", "API Key", "Last.fm API key (kept in your OS credential store). Make one at last.fm/api/account/create.", "Last.fm API key"),
            SettingDef::text("username", "Username", "Username.", "", false),
            SettingDef::bool("shareUsername", "Share username", "Show link to scrobbler profile.", false),
            SettingDef::bool("clickableLinks", "Clickable links", "Make track, artist and album names clickable links.", true),
            SettingDef::bool("hideWithSpotify", "Hide with Spotify", "Hide presence if Spotify is running.", true),
            SettingDef::bool("hideWithActivity", "Hide with activity", "Hide presence if you have any other presence.", false),
            SettingDef::text("statusName", "Status name", "Custom status text. You can use the following variables: {artist} | {album} | {title}", "some music", false),
            SettingDef::select(
                "statusDisplayType",
                "Status display",
                "Show the track / artist name in the member list.",
                "artist",
                &[("off", "Don't show (shows generic listening message)"), ("artist", "Show artist name"), ("track", "Show track name")],
            ),
            SettingDef::select(
                "nameFormat",
                "Name format",
                "Show name of song and artist in status name.",
                "status-name",
                &[
                    ("status-name", "Use custom status name"),
                    ("service-name", "Use music service name (falls back to custom status text)"),
                    ("artist-first", "Use format 'artist - song'"),
                    ("song-first", "Use format 'song - artist'"),
                    ("artist", "Use artist name only"),
                    ("song", "Use song name only"),
                    ("album", "Use album name (falls back to custom status text if song has no album)"),
                ],
            ),
            SettingDef::bool("useListeningStatus", "Listening status", "Show \"Listening to\" status instead of \"Playing\".", false),
            SettingDef::select("missingArt", "Missing art", "When album or album art is missing.", "logo", &[("logo", "Use large scrobbler logo"), ("placeholder", "Use generic placeholder")]),
            SettingDef::bool("showLogo", "Show Scrobbler Logo", "Show the scrobbler service logo by the album cover.", true),
            SettingDef::bool("showAlbumCover", "Show album cover", "Show album cover. Disabling this will display a placeholder. Useful if your music has inappropriate art.", true),
        ]
    }
}

/// Which service, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scrobbler {
    LastFm,
    /// ListenBrainz: its web and API base addresses.
    ListenBrainz { web: String, api: String },
}

impl Scrobbler {
    /// The configured one (None: a self-hosted one without both addresses).
    pub fn from_settings(s: &PluginSettings) -> Option<Scrobbler> {
        match s.text("scrobblerBackend").as_str() {
            "listenbrainz" => Some(Scrobbler::ListenBrainz { web: "https://listenbrainz.org".into(), api: "https://api.listenbrainz.org".into() }),
            "listenbrainz-compatible" => {
                let base = |k: &str| Some(s.text(k).trim().trim_end_matches('/').to_string()).filter(|u| u.starts_with("https://") || u.starts_with("http://"));
                Some(Scrobbler::ListenBrainz { web: base("instanceBaseURL")?, api: base("instanceAPIBaseUrl")? })
            }
            _ => Some(Scrobbler::LastFm),
        }
    }

    fn id(&self) -> &'static str {
        match self {
            Scrobbler::LastFm => "lastfm",
            Scrobbler::ListenBrainz { .. } => "listenbrainz",
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Scrobbler::LastFm => "Last.FM",
            Scrobbler::ListenBrainz { .. } => "ListenBrainz",
        }
    }

    fn user_url(&self, user: &str) -> String {
        match self {
            Scrobbler::LastFm => format!("https://www.last.fm/user/{}", enc(user)),
            Scrobbler::ListenBrainz { web, .. } => format!("{web}/user/{}", enc(user)),
        }
    }
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>().replace('+', "%20")
}

/// What to ask (None: nothing, as without a username or a Last.fm key).
pub fn request_url(s: &PluginSettings) -> Option<String> {
    let user = s.text("username");
    let user = user.trim();
    if user.is_empty() {
        return None;
    }
    match Scrobbler::from_settings(s)? {
        Scrobbler::LastFm => {
            let key = s.text("apiKey");
            let key = key.trim();
            (!key.is_empty()).then(|| format!("https://ws.audioscrobbler.com/2.0/?method=user.getrecenttracks&api_key={}&user={}&limit=1&format=json", enc(key), enc(user)))
        }
        Scrobbler::ListenBrainz { api, .. } => Some(format!("{api}/1/user/{}/playing-now", enc(user))),
    }
}

/// The track playing now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub name: String,
    pub album: String,
    pub artist: String,
    pub track_url: Option<String>,
    pub artist_url: Option<String>,
    pub album_url: Option<String>,
    pub image_url: Option<String>,
    pub service_name: Option<String>,
}

/// Read the scrobbler's answer: the track playing now, if any.
pub fn parse(s: &PluginSettings, body: &str) -> Option<Track> {
    let v: Value = serde_json::from_str(body).ok()?;
    let str_of = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(String::from);
    match Scrobbler::from_settings(s)? {
        Scrobbler::LastFm => {
            let t = &v["recenttracks"]["track"][0];
            if !matches!(&t["@attr"]["nowplaying"], Value::String(n) if n == "true") && t["@attr"]["nowplaying"] != json!(true) {
                return None;
            }
            let artist = str_of(&t["artist"]["#text"]);
            let album = str_of(&t["album"]["#text"]).unwrap_or_default();
            let lastfm = |path: String| format!("https://www.last.fm{path}");
            Some(Track {
                name: str_of(&t["name"]).unwrap_or_else(|| "Unknown".into()),
                track_url: str_of(&t["url"]),
                artist_url: artist.as_ref().map(|a| lastfm(format!("/music/{}", enc(a)))),
                album_url: Some(lastfm(format!("/music/{}/{}", enc(artist.as_deref().unwrap_or_default()), enc(&album)))),
                image_url: t["image"].as_array().and_then(|a| a.iter().find(|i| i["size"] == "large")).and_then(|i| str_of(&i["#text"])),
                artist: artist.unwrap_or_else(|| "Unknown".into()),
                album,
                service_name: None,
            })
        }
        Scrobbler::ListenBrainz { web, .. } => {
            let l = &v["payload"]["listens"][0];
            if l["playing_now"] != json!(true) || !l["track_metadata"].is_object() {
                return None;
            }
            let m = &l["track_metadata"];
            let info = &m["additional_info"];
            let mbid = |k: &str| str_of(&info[k]);
            Some(Track {
                name: str_of(&m["track_name"]).unwrap_or_else(|| "Unknown".into()),
                artist: str_of(&m["artist_name"]).unwrap_or_default(),
                album: str_of(&m["release_name"]).unwrap_or_else(|| "Unknown".into()),
                track_url: mbid("recording_mbid").map(|id| format!("{web}/track/{id}")),
                album_url: mbid("release_mbid").map(|id| format!("{web}/release/{id}")).or_else(|| mbid("release_group_mbid").map(|id| format!("{web}/release-group/{id}"))),
                artist_url: info["artist_mbids"][0].as_str().map(|id| format!("{web}/artist/{id}")),
                image_url: mbid("origin_url").and_then(|u| youtube_thumbnail(&u)),
                service_name: str_of(&info["music_service_name"]),
            })
        }
    }
}

/// A YouTube link's thumbnail (ListenBrainz's fallback for album art).
fn youtube_thumbnail(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.trim_start_matches("www.").trim_start_matches("m.");
    let id = match host {
        "youtu.be" => u.path_segments()?.next()?.to_string(),
        "youtube.com" | "youtube-nocookie.com" | "music.youtube.com" => {
            u.query_pairs().find(|(k, _)| k == "v").map(|(_, v)| v.into_owned()).or_else(|| u.path_segments()?.nth(1).map(String::from))?
        }
        _ => return None,
    };
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then(|| format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg"))
}

/// The activity for `track`, shaped as a local Rich Presence app sends one
/// (RustCord turns it into the gateway's), with `rencord_name` as its name.
pub fn activity(s: &PluginSettings, track: &Track) -> Option<Value> {
    let scrobbler = Scrobbler::from_settings(s)?;
    let custom = || {
        let name = s.text("statusName");
        let name = if name.trim().is_empty() { "some music".to_string() } else { name };
        name.replace("{artist}", &track.artist).replace("{album}", &track.album).replace("{title}", &track.name)
    };
    let name = match s.text("nameFormat").as_str() {
        "artist-first" => format!("{} - {}", track.artist, track.name),
        "song-first" => format!("{} - {}", track.name, track.artist),
        "artist" => track.artist.clone(),
        "song" => track.name.clone(),
        "album" if !track.album.is_empty() => track.album.clone(),
        "service-name" => track.service_name.clone().unwrap_or_else(custom),
        _ => custom(),
    };
    let cover = track.image_url.clone().filter(|u| s.bool("showAlbumCover") && !u.contains(LASTFM_PLACEHOLDER) && u.starts_with("https://"));
    let large = cover.or_else(|| (s.text("missingArt") == "placeholder").then(|| "placeholder".to_string()));
    let album_text = Some(track.album.clone()).filter(|a| !a.is_empty());
    let mut assets = match &large {
        Some(img) => {
            let mut a = json!({ "large_image": img });
            if s.bool("showLogo") {
                a["small_image"] = json!(format!("{}-small", scrobbler.id()));
                a["small_text"] = json!(scrobbler.id());
            }
            a
        }
        None => json!({ "large_image": format!("{}-large", scrobbler.id()) }),
    };
    if let Some(album) = &album_text {
        assets["large_text"] = json!(album);
    }
    let mut a = json!({
        "rencord_name": name,
        "details": track.name,
        "state": track.artist,
        "status_display_type": match s.text("statusDisplayType").as_str() { "off" => 0, "track" => 2, _ => 1 },
        "type": if s.bool("useListeningStatus") { 2 } else { 0 },
        "instance": true,
        "assets": assets,
    });
    if s.bool("shareUsername") {
        a["buttons"] = json!([{ "label": format!("{} Profile", scrobbler.name()), "url": scrobbler.user_url(s.text("username").trim()) }]);
    }
    if s.bool("clickableLinks") {
        if let Some(u) = &track.track_url {
            a["details_url"] = json!(u);
        }
        if let Some(u) = &track.artist_url {
            a["state_url"] = json!(u);
        }
        if let (Some(u), Some(_)) = (&track.album_url, &album_text) {
            a["assets"]["large_url"] = json!(u);
        }
    }
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn now_playing_becomes_an_activity_and_the_key_stays_out_of_the_file() {
        assert!(!MusicRichPresence.meta().default_enabled);
        let mut s = PluginSettings::new(MusicRichPresence.settings(), Default::default());
        assert_eq!(request_url(&s), None, "no username");
        s.set("username", SettingValue::Text("ven".into()));
        assert_eq!(request_url(&s), None, "Last.fm without a key isn't asked");
        s.set("apiKey", SettingValue::Text("k3y".into()));
        assert!(request_url(&s).unwrap().contains("api_key=k3y&user=ven"));
        assert!(s.is_secret("apiKey") && !s.saved_values().contains_key("apiKey"));
        let body = r##"{"recenttracks":{"track":[{"name":"Song","url":"https://www.last.fm/music/A/_/Song","artist":{"#text":"A B"},"album":{"#text":"Al"},"image":[{"size":"large","#text":"https://lastfm.freetls.fastly.net/i/u/174s/x.png"}],"@attr":{"nowplaying":"true"}}]}}"##;
        let t = parse(&s, body).unwrap();
        assert_eq!((t.artist.as_str(), t.artist_url.as_deref()), ("A B", Some("https://www.last.fm/music/A%20B")));
        let a = activity(&s, &t).unwrap();
        assert_eq!(a["rencord_name"], "some music");
        assert_eq!(a["assets"]["large_image"], "https://lastfm.freetls.fastly.net/i/u/174s/x.png");
        assert_eq!(a["assets"]["small_image"], "lastfm-small");
        assert_eq!(a["state_url"], "https://www.last.fm/music/A%20B");
        assert!(parse(&s, &body.replace("\"true\"", "\"false\"")).is_none());
        s.set("scrobblerBackend", SettingValue::Text("listenbrainz".into()));
        assert_eq!(request_url(&s).as_deref(), Some("https://api.listenbrainz.org/1/user/ven/playing-now"));
        let lb = r#"{"payload":{"listens":[{"playing_now":true,"track_metadata":{"track_name":"T","artist_name":"Ar","additional_info":{"origin_url":"https://www.youtube.com/watch?v=dQw4w9WgXcQ"}}}]}}"#;
        let t = parse(&s, lb).unwrap();
        assert_eq!(t.image_url.as_deref(), Some("https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg"));
        s.set("scrobblerBackend", SettingValue::Text("listenbrainz-compatible".into()));
        assert_eq!(request_url(&s), None, "a self-hosted one needs both addresses");
    }
}
