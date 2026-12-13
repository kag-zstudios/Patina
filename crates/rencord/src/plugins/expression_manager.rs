//! Port of Vencord's ExpressionManager: right-clicking a custom emoji or a
//! sticker (in a message or the picker) offers Clone, which copies it into a
//! server where you may create expressions, and Copy and Save. Optionally
//! Rename and Delete for one of a server you manage, and a sticker's link.

use crate::settings::SettingDef;
use crate::{Plugin, PluginMeta};
use discord::model::Id;

pub const ID: &str = "ExpressionManager";
pub const EDIT_AND_DELETE: &str = "editAndDelete";
pub const STICKER_COPY_AND_OPEN: &str = "stickerCopyAndOpen";

/// Discord's create and manage permissions for emoji and stickers.
pub const CREATE_GUILD_EXPRESSIONS: u64 = 1 << 43;
pub const MANAGE_GUILD_EXPRESSIONS: u64 = 1 << 30;
/// Discord's upload limits: 256 KiB an emoji, 512 KiB a sticker.
pub const EMOJI_MAX: usize = 256 * 1024;
pub const STICKER_MAX: usize = 512 * 1024;

pub struct ExpressionManager;

impl Plugin for ExpressionManager {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ExpressionManager",
            description: "Clone Emotes & Stickers. Adds context menu options to quickly clone, edit, or delete them.",
            authors: &["RustCord"],
            vencord_equivalent: Some("ExpressionManager"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(EDIT_AND_DELETE, "Edit and delete", "Rename and Delete for emoji and stickers of servers where you may manage them.", true),
            SettingDef::bool(STICKER_COPY_AND_OPEN, "Sticker links", "Copy Sticker Link and Open Sticker Link in a sticker's menu.", true),
        ]
    }
}

/// A custom emoji or a sticker that was right-clicked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expression {
    Emoji { id: Id, name: String, animated: bool },
    /// `format`: 1 PNG, 2 APNG, 3 Lottie, 4 GIF.
    Sticker { id: Id, name: String, format: u8 },
}

/// What a menu row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Clone,
    Copy,
    Save,
    CopyLink,
    OpenLink,
    /// Rename or delete it (in its server; the window asks).
    Edit,
}

impl Expression {
    /// A custom emoji from its markdown (`<:name:id>` or `<a:name:id>`).
    pub fn from_markdown(md: &str) -> Option<Self> {
        let inner = md.strip_prefix('<')?.strip_suffix('>')?;
        let (animated, rest) = match inner.strip_prefix("a:") {
            Some(r) => (true, r),
            None => (false, inner.strip_prefix(':')?),
        };
        let (name, id) = rest.rsplit_once(':')?;
        Some(Self::Emoji { id: Id(id.parse().ok()?), name: name.to_string(), animated })
    }

    pub fn id(&self) -> Id {
        match self {
            Self::Emoji { id, .. } | Self::Sticker { id, .. } => *id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Emoji { name, .. } | Self::Sticker { name, .. } => name,
        }
    }

    pub fn is_sticker(&self) -> bool {
        matches!(self, Self::Sticker { .. })
    }

    /// The file Discord keeps, as it's uploaded again: (URL, MIME type,
    /// file name). Lottie stickers can't be uploaded by anyone but Discord.
    pub fn file(&self) -> Option<(String, &'static str, String)> {
        match self {
            Self::Emoji { id, animated, .. } => {
                let ext = if *animated { "gif" } else { "png" };
                Some((format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size=128&quality=lossless"), if *animated { "image/gif" } else { "image/png" }, format!("{}.{ext}", self.name())))
            }
            Self::Sticker { id, format: 1 | 2, .. } => Some((format!("https://media.discordapp.net/stickers/{id}.png?size=320&passthrough=true"), "image/png", format!("{}.png", self.name()))),
            Self::Sticker { id, format: 4, .. } => Some((format!("https://media.discordapp.net/stickers/{id}.gif?size=320"), "image/gif", format!("{}.gif", self.name()))),
            Self::Sticker { .. } => None,
        }
    }

    /// Its link as Discord's client copies it (512 px).
    pub fn link(&self) -> String {
        match self {
            Self::Emoji { id, animated, .. } => format!("https://cdn.discordapp.com/emojis/{id}.{}?size=512", if *animated { "gif" } else { "png" }),
            Self::Sticker { id, format, .. } => {
                let ext = match format {
                    3 => "json",
                    4 => "gif",
                    _ => "png",
                };
                format!("https://media.discordapp.net/stickers/{id}.{ext}?size=512")
            }
        }
    }

    /// The menu's rows: (what it does, label). `editable`: it belongs to a
    /// server where you may manage expressions.
    pub fn menu(&self, settings: &crate::settings::PluginSettings, editable: bool) -> Vec<(Act, &'static str)> {
        let mut rows = Vec::new();
        let sticker = self.is_sticker();
        if self.file().is_some() {
            rows.push((Act::Clone, if sticker { "Clone Sticker" } else { "Clone Emoji" }));
        }
        if !matches!(self, Self::Sticker { format: 3, .. }) {
            rows.push((Act::Copy, if sticker { "Copy Sticker" } else { "Copy Emoji" }));
            rows.push((Act::Save, if sticker { "Save Sticker" } else { "Save Emoji" }));
        }
        if sticker && settings.bool(STICKER_COPY_AND_OPEN) {
            rows.push((Act::CopyLink, "Copy Sticker Link"));
            rows.push((Act::OpenLink, "Open Sticker Link"));
        }
        if editable && settings.bool(EDIT_AND_DELETE) {
            rows.push((Act::Edit, if sticker { "Edit or Delete Sticker" } else { "Edit or Delete Emoji" }));
        }
        rows
    }
}

/// Whether you may add expressions to a server: its owner, or with Create
/// or Manage Expressions (or Administrator, which `perms` already spreads).
pub fn can_create(perms: u64, owner: bool) -> bool {
    owner || perms & (CREATE_GUILD_EXPRESSIONS | MANAGE_GUILD_EXPRESSIONS) != 0
}

/// A name Discord takes: an emoji's 2 to 32 letters, digits and
/// underscores (other characters become `_`); a sticker's 2 to 30 characters.
pub fn clean_name(name: &str, sticker: bool) -> String {
    let mut out: String = if sticker {
        name.trim().chars().take(30).collect()
    } else {
        name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).take(32).collect()
    };
    while out.chars().count() < 2 {
        out.push('_');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::PluginSettings;

    #[test]
    fn starts_off() {
        assert!(!ExpressionManager.meta().default_enabled);
    }

    #[test]
    fn reads_emoji_markdown() {
        assert_eq!(Expression::from_markdown("<a:wave:123>"), Some(Expression::Emoji { id: Id(123), name: "wave".into(), animated: true }));
        assert_eq!(Expression::from_markdown("<:ok:9>"), Some(Expression::Emoji { id: Id(9), name: "ok".into(), animated: false }));
        assert_eq!(Expression::from_markdown(":ok:"), None);
    }

    #[test]
    fn names_and_permissions() {
        assert_eq!(clean_name("ab-cd é", false), "ab_cd__");
        assert_eq!(clean_name("x", false), "x_");
        assert_eq!(clean_name("Big Cat", true), "Big Cat");
        assert!(can_create(CREATE_GUILD_EXPRESSIONS, false));
        assert!(can_create(0, true));
        assert!(!can_create(1 << 11, false));
    }

    #[test]
    fn lottie_stickers_only_get_links() {
        let settings = PluginSettings::new(ExpressionManager.settings(), Default::default());
        let lottie = Expression::Sticker { id: Id(1), name: "wumpus".into(), format: 3 };
        let acts: Vec<Act> = lottie.menu(&settings, false).into_iter().map(|(a, _)| a).collect();
        assert_eq!(acts, [Act::CopyLink, Act::OpenLink]);
        let emoji = Expression::Emoji { id: Id(2), name: "e".into(), animated: false };
        assert_eq!(emoji.menu(&settings, true).len(), 4);
    }
}
