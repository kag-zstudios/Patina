//! Port of Vencord's MessageLinkEmbeds: a message that links another message
//! shows a preview of it under its text.
//!
//! Vencord asks Discord for every linked message it hasn't seen. Discord web
//! never asks for a message just to preview a link, so RustCord only
//! previews messages it already has (in a channel that's been opened).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Id;

pub const ID: &str = "MessageLinkEmbeds";
/// At most this many previews under one message.
pub const MAX_PREVIEWS: usize = 3;

pub struct MessageLinkEmbeds;

impl Plugin for MessageLinkEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "MessageLinkEmbeds",
            description: "Adds a preview to messages that link another message. Only messages RustCord has already loaded are previewed: like Discord, it doesn't ask for a message just to preview a link.",
            authors: &["RustCord"],
            vencord_equivalent: Some("MessageLinkEmbeds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select("listMode", "List mode", "Whether the IDs below are the only places previews show (whitelist) or places they never show (blacklist).", "blacklist", &[("blacklist", "Blacklist"), ("whitelist", "Whitelist")]),
            SettingDef::text("idList", "ID list", "Server, channel or user IDs, separated by commas or spaces.", "", false),
        ]
    }
}

/// A link to a message: `/channels/<guild or @me>/<channel>/<message>` on
/// discord.com (or canary / ptb, or discordapp.com).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageLink {
    pub guild: Option<Id>,
    pub channel: Id,
    pub message: Id,
}

/// The message links in `content`, each once, at most [`MAX_PREVIEWS`].
pub fn links(content: &str) -> Vec<MessageLink> {
    let mut out: Vec<MessageLink> = Vec::new();
    if !content.contains("/channels/") {
        return out;
    }
    for word in content.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '(' | ')')) {
        let Some(rest) = ["https://", "http://"].iter().find_map(|s| word.strip_prefix(s)) else { continue };
        let Some((host, path)) = rest.split_once('/') else { continue };
        let host = host.strip_prefix("canary.").or_else(|| host.strip_prefix("ptb.")).unwrap_or(host);
        if !matches!(host, "discord.com" | "discordapp.com") {
            continue;
        }
        let mut parts = path.strip_prefix("channels/").unwrap_or_default().split(['/', '?', '#']);
        let (Some(g), Some(c), Some(m)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let id = |s: &str| s.parse::<u64>().ok().filter(|n| *n > 0).map(Id);
        let guild = if g == "@me" { None } else if let Some(g) = id(g) { Some(g) } else { continue };
        let (Some(channel), Some(message)) = (id(c), id(m)) else { continue };
        let link = MessageLink { guild, channel, message };
        if !out.contains(&link) {
            out.push(link);
            if out.len() == MAX_PREVIEWS {
                break;
            }
        }
    }
    out
}

/// Whether a preview shows, by the list: `ids` are the linked message's
/// server, channel and author.
pub fn allowed(settings: &PluginSettings, ids: [Option<Id>; 3]) -> bool {
    let list = settings.list("idList");
    let listed = ids.iter().flatten().any(|id| list.iter().any(|s| s.parse::<u64>().ok() == Some(id.0)));
    if settings.text("listMode") == "whitelist" { listed } else { !listed }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off() {
        assert!(!MessageLinkEmbeds.meta().default_enabled);
    }

    #[test]
    fn finds_message_links() {
        let l = links("see https://discord.com/channels/1/2/3 and <https://canary.discord.com/channels/@me/4/5?x> and https://discord.com/channels/1/2/3 again");
        assert_eq!(l, vec![MessageLink { guild: Some(Id(1)), channel: Id(2), message: Id(3) }, MessageLink { guild: None, channel: Id(4), message: Id(5) }]);
        assert!(links("https://discord.com/channels/1/2").is_empty());
        assert!(links("https://evil.example/channels/1/2/3").is_empty());
        assert!(links("https://discord.com.evil.example/channels/1/2/3").is_empty());
        assert_eq!(links("https://discord.com/channels/1/2/3 https://discord.com/channels/1/2/4 https://discord.com/channels/1/2/5 https://discord.com/channels/1/2/6").len(), MAX_PREVIEWS);
    }

    #[test]
    fn the_list_filters() {
        let mut s = PluginSettings::new(MessageLinkEmbeds.settings(), Default::default());
        assert!(allowed(&s, [Some(Id(1)), Some(Id(2)), Some(Id(3))]));
        s.set("idList", SettingValue::Text("2, 9".into()));
        assert!(!allowed(&s, [Some(Id(1)), Some(Id(2)), Some(Id(3))]));
        s.set("listMode", SettingValue::Text("whitelist".into()));
        assert!(allowed(&s, [None, Some(Id(2)), None]));
        assert!(!allowed(&s, [None, Some(Id(5)), None]));
    }
}
