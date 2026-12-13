//! Port of Vencord's XSOverlay: the notifications RustCord would give you
//! (DMs, mentions, incoming calls) also go to XSOverlay, for reading in VR.
//! XSOverlay runs on this PC: RustCord talks to it on 127.0.0.1 only
//! (its WebSocket API, or the UDP port older builds listen on), and only
//! while the plugin is on. A message's notification carries the author's
//! avatar, from Discord's CDN.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::{Id, Message};
use serde_json::{json, Value};

pub const ID: &str = "XSOverlay";

/// XSOverlay's WebSocket API port, and the UDP port of older builds.
pub const DEFAULT_PORT: u16 = 42070;
pub const UDP_PORT: u16 = 42069;

pub struct XsOverlay;

impl Plugin for XsOverlay {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "XSOverlay",
            description: "Forwards discord notifications to XSOverlay, for easy viewing in VR. XSOverlay runs on this PC: RustCord sends it the notification on 127.0.0.1, nowhere else.",
            authors: &["RustCord"],
            vencord_equivalent: Some("XSOverlay"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::number("webSocketPort", "Websocket port", "XSOverlay's WebSocket API port.", f64::from(DEFAULT_PORT), 1.0, 65535.0),
            SettingDef::bool("preferUDP", "Prefer UDP", "Enable if you use an older build of XSOverlay unable to connect through websockets.", false),
            SettingDef::bool("botNotifications", "Bot notifications", "Allow bot notifications.", false),
            SettingDef::bool("serverNotifications", "Server notifications", "Allow server notifications.", true),
            SettingDef::bool("dmNotifications", "DM Notifications", "Allow Direct Message notifications.", true),
            SettingDef::bool("groupDmNotifications", "Group DM Notifications", "Allow Group DM notifications.", true),
            SettingDef::bool("callNotifications", "Call notifications", "Allow call notifications.", true),
            SettingDef::text("pingColor", "User mention colour", "User mention colour.", "#7289da", false),
            SettingDef::text("channelPingColor", "Channel mention colour", "Channel mention colour.", "#8a2be2", false),
            SettingDef::text("soundPath", "Notification sound", "Notification sound (default/warning/error).", "default", false),
            SettingDef::number("timeout", "Notification duration (secs)", "Notification duration (secs).", 3.0, 0.0, 30.0),
            SettingDef::bool("lengthBasedTimeout", "Extend duration with message length", "Extend duration with message length.", true),
            SettingDef::number("opacity", "Notif opacity", "Notif opacity.", 1.0, 0.0, 1.0),
            SettingDef::number("volume", "Volume", "Volume.", 0.2, 0.0, 1.0),
        ]
    }
}

/// Where a notification goes: XSOverlay's WebSocket API, or its UDP port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    WebSocket(u16),
    Udp(u16),
}

pub fn transport(settings: &PluginSettings) -> Transport {
    if settings.bool("preferUDP") {
        return Transport::Udp(UDP_PORT);
    }
    let port = settings.number("webSocketPort");
    Transport::WebSocket(if (1.0..=65535.0).contains(&port) { port as u16 } else { DEFAULT_PORT })
}

/// Whether a message in a channel of `kind` (1 DM, 3 group DM, else a
/// server's) by a bot or not is forwarded.
pub fn allowed(settings: &PluginSettings, kind: u8, bot: bool) -> bool {
    if bot && !settings.bool("botNotifications") {
        return false;
    }
    match kind {
        1 => settings.bool("dmNotifications"),
        3 => settings.bool("groupDmNotifications"),
        _ => settings.bool("serverNotifications"),
    }
}

/// A text setting, or its placeholder when empty.
fn text_or(settings: &PluginSettings, key: &str, default: &str) -> String {
    let v = settings.text(key);
    if v.trim().is_empty() { default.to_string() } else { v.trim().to_string() }
}

/// A colour setting as XSOverlay's rich text wants it (hex digits only).
fn colour(settings: &PluginSettings, key: &str, default: &str) -> String {
    let c: String = text_or(settings, key, default).chars().filter(char::is_ascii_hexdigit).take(8).collect();
    if c.is_empty() { default.trim_start_matches('#').to_string() } else { c }
}

/// What resolving a message's mentions needs from the client.
pub struct Names<'a> {
    pub user: &'a dyn Fn(Id) -> Option<String>,
    pub channel: &'a dyn Fn(Id) -> Option<String>,
    /// A role's name and colour (`#rrggbb`).
    pub role: &'a dyn Fn(Id) -> Option<(String, Option<String>)>,
}

/// The notification's text for `msg`, as Vencord writes it: attachments,
/// embeds and stickers named, mentions readable and coloured.
pub fn content(settings: &PluginSettings, msg: &Message, names: &Names) -> String {
    let ping = colour(settings, "pingColor", "#7289da");
    let channel_ping = colour(settings, "channelPingColor", "#8a2be2");
    let mut s = msg.content.clone();
    if !msg.embeds.is_empty() {
        s.push_str(" [embed] ");
        if msg.content.is_empty() {
            s = "sent message embed(s)".into();
        }
    }
    if !msg.sticker_items.is_empty() {
        s.push_str(" [sticker] ");
        if msg.content.is_empty() {
            s = "sent a sticker".into();
        }
    }
    for a in &msg.attachments {
        let image = a.content_type.as_deref().is_some_and(|c| c.starts_with("image"));
        s.push_str(&format!(" [{}: {}] ", if image { "image" } else { "attachment" }, a.filename));
    }
    let users = regex::Regex::new(r"<@!?(\d{17,20})>").expect("pattern");
    s = users
        .replace_all(&s, |c: &regex::Captures| {
            let name = c[1].parse().ok().map(Id).and_then(|id| (names.user)(id)).unwrap_or_else(|| "unknown-user".into());
            format!("<color=#{ping}><b>@{name}</color></b>")
        })
        .into_owned();
    for role in &msg.mention_roles {
        if let Some((name, col)) = (names.role)(*role) {
            let col = col.unwrap_or_else(|| format!("#{ping}"));
            s = s.replace(&format!("<@&{role}>"), &format!("<b><color={col}>@{name}</color></b>"));
        }
    }
    let emotes = regex::Regex::new(r"<a?:(\w+):\d+>").expect("pattern");
    s = emotes.replace_all(&s, ":$1:").into_owned();
    let channels = regex::Regex::new(r"<#(\d+)>").expect("pattern");
    channels
        .replace_all(&s, |c: &regex::Captures| {
            let name = c[1].parse().ok().map(Id).and_then(|id| (names.channel)(id)).unwrap_or_else(|| "unknown".into());
            format!("<b><color=#{channel_ping}>#{name}</color></b>")
        })
        .into_owned()
}

fn height(content: &str) -> u32 {
    match content.chars().count() {
        0..=100 => 100,
        101..=200 => 150,
        201..=300 => 200,
        _ => 250,
    }
}

fn length_timeout(content: &str) -> f64 {
    match content.chars().count() {
        0..=100 => 3.0,
        101..=200 => 4.0,
        201..=300 => 5.0,
        _ => 6.0,
    }
}

/// XSOverlay's notification object. `icon`: the avatar as base64 (PNG),
/// filled in by the client once it has the picture.
pub fn notification(settings: &PluginSettings, title: &str, content: &str) -> Value {
    let timeout = if settings.bool("lengthBasedTimeout") { length_timeout(content) } else { settings.number("timeout") };
    json!({
        "type": 1,
        "timeout": timeout,
        "height": height(content),
        "opacity": settings.number("opacity").clamp(0.0, 1.0),
        "volume": settings.number("volume").clamp(0.0, 1.0),
        "audioPath": text_or(settings, "soundPath", "default"),
        "title": title,
        "content": content,
        "useBase64Icon": false,
        "icon": "default",
        "sourceApp": "RustCord",
    })
}

/// What goes over the wire: the WebSocket API's command, or the UDP
/// datagram (the object itself, with `messageType`).
pub fn wire(transport: Transport, mut notification: Value) -> String {
    match transport {
        Transport::WebSocket(_) => json!({
            "sender": "RustCord",
            "target": "xsoverlay",
            "command": "SendNotification",
            "jsonData": notification.to_string(),
            "rawData": null,
        })
        .to_string(),
        Transport::Udp(_) => {
            notification["messageType"] = notification["type"].clone();
            notification.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn notifications_read_like_vencords() {
        assert!(!XsOverlay.meta().default_enabled);
        let mut s = PluginSettings::new(XsOverlay.settings(), Default::default());
        assert_eq!(transport(&s), Transport::WebSocket(42070));
        assert!(allowed(&s, 1, false) && !allowed(&s, 0, true));
        let msg = Message { content: "hi <@123456789012345678> in <#223456789012345678> <:wave:1>".into(), ..Default::default() };
        let names = Names { user: &|_| Some("ven".into()), channel: &|_| Some("general".into()), role: &|_| None };
        assert_eq!(content(&s, &msg, &names), "hi <color=#7289da><b>@ven</color></b> in <b><color=#8a2be2>#general</color></b> :wave:");
        let n = notification(&s, "ven", "hello");
        assert_eq!(n["timeout"], 3.0);
        assert_eq!(n["sourceApp"], "RustCord");
        let ws: Value = serde_json::from_str(&wire(Transport::WebSocket(1), n.clone())).unwrap();
        assert_eq!(ws["command"], "SendNotification");
        s.set("preferUDP", SettingValue::Bool(true));
        assert_eq!(transport(&s), Transport::Udp(42069));
        let udp: Value = serde_json::from_str(&wire(transport(&s), n)).unwrap();
        assert_eq!(udp["messageType"], 1);
    }
}
