//! Port of Vencord's Dearrow: YouTube embeds get the titles and thumbnails
//! DeArrow's community voted for (sponsor.ajay.app, thumbnails from
//! dearrow-thumb.ajay.app), with a button under the embed to show the
//! original. Each video is looked up once a session, when an embed of it is
//! drawn: DeArrow sees the video's ID, nothing about you.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Embed;
use serde::Deserialize;

pub const ID: &str = "Dearrow";

pub struct Dearrow;

impl Plugin for Dearrow {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "Dearrow",
            description: "Makes YouTube embed titles and thumbnails less sensationalist, powered by DeArrow (sponsor.ajay.app, which is sent the IDs of the videos you see).",
            authors: &["RustCord"],
            vencord_equivalent: Some("Dearrow"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideButton", "Hide button", "Hides the Dearrow button from YouTube embeds.", false),
            SettingDef::select(
                "replaceElements",
                "Replace",
                "Choose which elements of the embed will be replaced.",
                "0",
                &[("0", "Everything (Titles & Thumbnails)"), ("1", "Titles"), ("2", "Thumbnails")],
            ),
            SettingDef::bool("dearrowByDefault", "Dearrow by default", "Dearrow videos automatically.", true),
        ]
    }
}

/// The video a YouTube embed plays, as Vencord finds it.
pub fn video_id(e: &Embed) -> Option<String> {
    if e.provider.as_ref().map(|p| p.name.as_str()) != Some("YouTube") {
        return None;
    }
    let rest = e.video.as_ref()?.url.strip_prefix("https://www.youtube.com/embed/")?;
    let id: String = rest.chars().take(11).collect();
    (id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then_some(id)
}

/// Where DeArrow's branding for `video` is.
pub fn branding_url(video: &str) -> String {
    format!("https://sponsor.ajay.app/api/branding?videoID={video}")
}

/// DeArrow's title and thumbnail for a video (each only if it is to replace
/// the embed's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Branding {
    pub title: Option<String>,
    pub thumbnail: Option<String>,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    titles: Vec<Title>,
    #[serde(default)]
    thumbnails: Vec<Thumbnail>,
}

#[derive(Deserialize)]
struct Title {
    title: String,
    #[serde(default)]
    votes: i64,
}

#[derive(Deserialize)]
struct Thumbnail {
    #[serde(default)]
    timestamp: Option<f64>,
    #[serde(default)]
    votes: i64,
    #[serde(default)]
    original: bool,
}

/// Read DeArrow's answer about `video` (None: nothing to replace).
pub fn parse(settings: &PluginSettings, video: &str, json: &str) -> Option<Branding> {
    let a: Answer = serde_json::from_str(json).ok()?;
    let replace = settings.text("replaceElements");
    let title = a.titles.first().filter(|t| t.votes >= 0 && replace != "2").map(|t| clean_title(&t.title));
    let thumbnail = a
        .thumbnails
        .first()
        .filter(|t| t.votes >= 0 && !t.original && replace != "1")
        .and_then(|t| t.timestamp)
        .map(|time| format!("https://dearrow-thumb.ajay.app/api/v1/getThumbnail?videoID={video}&time={time}"));
    (title.is_some() || thumbnail.is_some()).then_some(Branding { title, thumbnail })
}

/// DeArrow marks words to keep as written with ">" ("a >iPhone"): drop the marks.
fn clean_title(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut start = true;
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '>' && start && chars.peek().is_some_and(|n| !n.is_whitespace()) {
            continue;
        }
        start = c.is_whitespace();
        out.push(c);
    }
    out
}

/// `e` with DeArrow's title and thumbnail.
pub fn apply(e: &Embed, b: &Branding) -> Embed {
    let mut e = e.clone();
    if let Some(t) = &b.title {
        e.title = Some(t.clone());
    }
    if let (Some(url), Some(thumb)) = (&b.thumbnail, e.thumbnail.as_mut()) {
        thumb.url = url.clone();
        thumb.proxy_url = None;
        thumb.placeholder = None;
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;
    use discord::model::{EmbedMedia, EmbedNamed};

    #[test]
    fn youtube_embeds_get_dearrows_title_and_thumbnail() {
        assert!(!Dearrow.meta().default_enabled);
        let e = Embed {
            title: Some("YOU WON'T BELIEVE".into()),
            provider: Some(EmbedNamed { name: "YouTube".into(), ..Default::default() }),
            video: Some(EmbedMedia { url: "https://www.youtube.com/embed/dQw4w9WgXcQ?x=1".into(), ..Default::default() }),
            thumbnail: Some(EmbedMedia { url: "https://i.ytimg.com/x.jpg".into(), proxy_url: Some("https://images-ext-1.discordapp.net/x".into()), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(video_id(&e).as_deref(), Some("dQw4w9WgXcQ"));
        let json = r#"{"titles":[{"title":"A song about >iPhone love","votes":2}],"thumbnails":[{"timestamp":12.5,"votes":0,"original":false}]}"#;
        let mut s = PluginSettings::new(Dearrow.settings(), Default::default());
        let b = parse(&s, "dQw4w9WgXcQ", json).unwrap();
        assert_eq!(b.title.as_deref(), Some("A song about iPhone love"));
        let shown = apply(&e, &b);
        assert_eq!(shown.thumbnail.unwrap().url, "https://dearrow-thumb.ajay.app/api/v1/getThumbnail?videoID=dQw4w9WgXcQ&time=12.5");
        s.set("replaceElements", SettingValue::Text("1".into()));
        assert_eq!(parse(&s, "dQw4w9WgXcQ", json).unwrap().thumbnail, None);
        assert_eq!(parse(&s, "v", r#"{"titles":[{"title":"x","votes":-1}],"thumbnails":[]}"#), None);
        let not_yt = Embed { provider: None, ..e };
        assert_eq!(video_id(&not_yt), None);
    }
}
