//! The chat area: header, message list, composer and message context menu.

use super::{format_timestamp, format_unix, human_size, paint_avatar, short_time};
use super::chat_placeholder::Placeholder;
use crate::app::{ContextMenu, EditState, ReminderMenu, Patina};
use crate::dates::{Format, Relative, Shown};
use crate::emoji::twemoji_url;
use crate::features::PickerTarget;
use crate::markdown::{self, Block, Inline, LineKind};
use crate::store::Store;
use crate::style::{bold, icon, icon_font};
use discord::model::{channel_kind, Attachment, Channel, DeletedStyle, Id, IncomingReference, Message, Reaction, ReactionEmoji, User};
use plugins::plugins::{copy_file_contents, fix_images_quality, more_quick_reactions, preview_message, reply_timestamp};
use plugins::plugins::who_reacted::{self, Reactor};
use std::collections::HashMap;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Button, CentralPanel, Color32, CursorIcon, FontId, Frame, Key, Label, Layout,
    Margin, Modifiers, Order, Pos2, Rect, Response, RichText, Rounding, ScrollArea, Sense, Shape, Stroke, TextEdit,
    TopBottomPanel, Ui,
};

pub enum UiAction {
    /// The DM start header's Add Friend / Accept (true), Remove Friend / Unblock (false).
    Relationship { user: Id, add: bool },
    Block(Id),
    /// "Wave to …" in a new DM: Wumpus's wave sticker, sent as Discord's greeting.
    Wave(Id),
    /// GreetStickerPicker: greet with the sticker picked from the wave's menu.
    WaveWith { channel: Id, sticker: Id },
    /// GreetStickerPicker's menu wants Discord's sticker pack list.
    LoadStickerPacks,
    OpenContext { channel: Id, msg: Id, pos: Pos2 },
    Reveal(Id, usize),
    LoadOlder(Id),
    Retry(Id),
    SaveEdit,
    CancelEdit,
    SelectChannel(Id),
    /// (`burst`: your super reaction.)
    React { channel: Id, msg: Id, emoji: ReactionEmoji, burst: bool },
    Reply { channel: Id, msg: Id },
    StartEdit { channel: Id, msg: Id },
    Forward { channel: Id, msg: Id },
    OpenPicker { channel: Id, msg: Id, pos: Pos2 },
    OpenProfile { user: Box<User>, guild: Option<Id>, pos: Pos2 },
    /// A server message's author was right-clicked: the member menu.
    MemberMenu { guild: Id, user: Box<User>, pos: Pos2 },
    /// Open an image / GIF in the in-app viewer.
    View(crate::features::MediaView),
    /// A server tag was clicked: show that server's card.
    OpenTag { guild: Id, pos: Pos2 },
    /// A sticker in a message was clicked: its popout (pack or server).
    OpenSticker { sticker: discord::model::StickerItem, channel: Id, message: Id, anchor: Rect },
    AudioToggle(String),
    AudioSeek(String, f32),
    /// Play a track that isn't playing yet from this far in.
    AudioFrom(String, f32),
    AudioMute,
    /// Play / pause the inline video at this URL (starting it if needed).
    VideoToggle(String),
    VideoSeek(String, f32),
    VideoMute,
    VideoFullscreen,
    /// The PictureInPicture plugin: the video into (or out of) its own small window.
    VideoPip,
    /// Open the provider's player (YouTube, Spotify…) over an embed.
    PlayEmbed { key: crate::embed_view::Key, channel: Id, src: String, bg: Color32 },
    /// The ✕ beside an embed: remove all embeds from the message.
    SuppressEmbeds { channel: Id, msg: Id },
    /// A reaction's tooltip was clicked: open the Reactions dialog on it.
    OpenReactions { channel: Id, msg: Id, emoji: ReactionEmoji },
    /// A reaction is hovered: find out who reacted.
    /// (`hovered`: asked for the hovered chip; otherwise WhoReacted's lookup
    /// for a reaction on screen, which waits its turn.)
    FetchReactors { channel: Id, msg: Id, emoji: ReactionEmoji, count: u32, burst: bool, hovered: bool },
    /// A `</command:id>` mention was clicked: put it in the message box.
    UseCommand(String),
    /// A link in an embed or a bot's link button was clicked (see `leaving::open_link`).
    OpenUrl(String),
    /// A bot button / select menu was used.
    Interact { channel: Id, msg: Id, component_type: u8, custom_id: String, values: Option<Vec<String>> },
    /// Open / close a bot's select menu.
    ToggleSelect { msg: Id, custom_id: String },
    /// "Dismiss message" on a reply only you can see.
    Dismiss { channel: Id, msg: Id },
    /// Vote in a poll (an empty list takes your votes back).
    PollVote { channel: Id, msg: Id, answers: Vec<u32> },
    /// An AutoMod alert's buttons: lift the mention-raid restrictions
    /// (true) or open the server's settings (false).
    AutoMod { guild: Id, clear_raid: bool },
    /// Scroll the chat to a message (a closed poll's "View Poll").
    JumpTo { channel: Id, msg: Id },
    /// The MessageClickActions plugin: delete without asking (like Discord's
    /// Shift + Delete).
    Delete { channel: Id, msg: Id },
    /// The QuickMention plugin: `<@user>` into this chat's message box.
    Mention { channel: Id, user: Id },
    /// A forward's footer: open the original message's channel at it.
    OpenMessage { channel: Id, msg: Id },
    /// "pinned messages" in a pin notice: open that channel's pins popout.
    OpenPins(Id),
    /// The new-messages bar: jump up to the first message you missed.
    JumpToNew(Id),
    /// The new-messages bar's "Mark As Read".
    MarkRead(Id),
    /// Scrolled up to the NEW line: the bar has done its job.
    HideNewBar(Id),
    /// Open a thread (fetched first if Patina doesn't know it yet).
    OpenThread(Id),
    /// Alt + click on a message: unread from it ("Mark Unread").
    MarkUnreadFrom { channel: Id, msg: Id },
    /// The MessageSelect plugin: check a message off (or un-check it).
    PickMessage { channel: Id, msg: Id },
    /// The ValidReply plugin: a reply's missing original was hovered.
    FetchReply { channel: Id, msg: Id },
    /// The AddAttachments plugin: pick files for the message being edited.
    EditAddFiles,
    /// The JumpToTop plugin: the next page down from far up the history.
    LoadNewer(Id),
    /// The "Jump To Present" bar (from far up the history too).
    JumpToPresent(Id),
    /// A forum post's bar: Follow (true) or Unfollow.
    FollowPost { post: Id, on: bool },
    /// A forum post's bar: copy the post's link.
    CopyPostLink(Id),
    /// An invite link in a message: look the invite up for its card.
    FetchInvite(String),
    /// An invite card's "Join" (or "Joined": open the server).
    JoinInvite { code: String, guild: Id },
    /// "Publish" in an announcement channel: Discord's question first.
    Publish { channel: Id, msg: Id },
}

/// The message the chat should scroll to next frame (egui temp data per channel).
fn jump_id(ch: Id) -> egui::Id {
    egui::Id::new(("jump_to", ch.0))
}

/// Pages the chat still has to move (up positive), and the pass they were asked in.
fn pages_id(ch: Id) -> egui::Id {
    egui::Id::new(("chat_pages", ch.0))
}

/// Page Up / Page Down (Discord's SCROLL_UP / SCROLL_DOWN): the chat moves
/// `pages` pages (up positive) of 90% of its height when it's next laid out.
pub(super) fn page_chat(ctx: &egui::Context, ch: Id, pages: f32) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let (had, at) = d.get_temp::<(f32, u64)>(pages_id(ch)).unwrap_or_default();
        d.insert_temp(pages_id(ch), (if at == pass { had } else { 0.0 } + pages, pass));
    });
}

fn message_scroll_area(ch: Id, follow_bottom: bool) -> ScrollArea {
    ScrollArea::vertical()
        .id_salt(("messages", ch.0))
        .stick_to_bottom(follow_bottom)
        .animated(follow_bottom)
        .auto_shrink([false, false])
}

/// Body text size (Discord uses 16px).
/// The chat text size (Discord's 16 px unless changed in Accessibility).
fn text_px() -> f32 {
    super::chat_text()
}

/// Discord's code background: its blurple at 12 %.
fn code_fill() -> Color32 {
    crate::style::rgba(130, 142, 236, 32)
}

/// Discord's system messages (joins, pins, boosts, thread and poll notices):
/// an icon in the avatar gutter, one muted line with the time after it.
fn is_system(m: &Message) -> bool {
    !matches!(m.kind, 0 | 19 | 20 | 23 | 24) && (matches!(m.kind, 18 | 46 | FRIEND_REQUEST_ACCEPTED) || system_text(m, m.display_name()).is_some())
}

/// Discord's FRIEND_REQUEST_ACCEPTED message (type 67), the first thing in a
/// DM once a request is accepted: written by whoever accepted it, with the
/// note the request came with as its text.
const FRIEND_REQUEST_ACCEPTED: u8 = 67;

/// Wumpus waving (a Lottie sticker): what Discord's "Wave to …" sends.
pub(super) const WAVE_STICKER: Id = Id(749_054_660_769_218_631);

/// Channel flag: the DM holds only system messages (Discord's
/// HAS_ONLY_SYSTEM_MESSAGES), e.g. just the accepted friend request.
pub(super) const HAS_ONLY_SYSTEM_MESSAGES: u32 = 1 << 23;

/// The icon Discord shows in the gutter of a system message.
fn system_icon(ui: &Ui, t: &crate::style::Theme, kind: u8, rect: Rect) {
    let c = rect.center();
    let p = ui.painter();
    let green = Color32::from_rgb(0x23, 0xa5, 0x5a);
    match kind {
        // Joined / added: Discord's green arrow.
        1 | 7 => {
            let s = Stroke::new(2.0_f32, green);
            p.line_segment([c - vec2(7.0, 0.0), c + vec2(7.0, 0.0)], s);
            p.line_segment([c + vec2(2.0, -5.0), c + vec2(7.0, 0.0)], s);
            p.line_segment([c + vec2(2.0, 5.0), c + vec2(7.0, 0.0)], s);
        }
        // A call: Discord's phone, green (red for one you missed).
        3 | MISSED_CALL => {
            let color = if kind == MISSED_CALL { t.danger } else { green };
            p.text(c, Align2::CENTER_CENTER, icon::PHONE_CALL, icon_font(18.0), color);
        }
        // Removed / left: the red one, pointing back.
        2 => {
            let s = Stroke::new(2.0_f32, t.danger);
            p.line_segment([c - vec2(7.0, 0.0), c + vec2(7.0, 0.0)], s);
            p.line_segment([c + vec2(-2.0, -5.0), c - vec2(7.0, 0.0)], s);
            p.line_segment([c + vec2(-2.0, 5.0), c - vec2(7.0, 0.0)], s);
        }
        4 | 5 => {
            p.text(c, Align2::CENTER_CENTER, icon::EDIT, icon_font(16.0), t.text_muted);
        }
        6 => {
            p.text(c, Align2::CENTER_CENTER, icon::PIN, icon_font(16.0), t.text_muted);
        }
        8..=11 => {
            p.text(c, Align2::CENTER_CENTER, icon::NITRO, icon_font(16.0), Color32::from_rgb(0xff, 0x73, 0xfa));
        }
        18 => {
            p.text(c, Align2::CENTER_CENTER, icon::THREAD, icon_font(18.0), t.text_muted);
        }
        // A friend request accepted: Discord's UserCheckIcon (18 px) in
        // --status-positive.
        FRIEND_REQUEST_ACCEPTED => {
            egui::Image::new(egui::ImageSource::Bytes { uri: "bytes://user-check.svg".into(), bytes: egui::load::Bytes::Static(super::profile::USER_CHECK_SVG.as_bytes()) })
                .tint(green)
                .paint_at(ui, Rect::from_center_size(c, vec2(18.0, 18.0)));
        }
        // Poll results: Discord's three bars.
        46 => {
            for (i, w) in [12.0_f32, 8.0, 10.0].iter().enumerate() {
                let y = c.y - 5.0 + i as f32 * 5.0;
                p.rect_filled(Rect::from_min_size(pos2(c.x - 7.0, y - 1.0), vec2(*w, 2.0)), 1.0, t.text_muted);
            }
        }
        _ => {
            p.circle_filled(c, 2.0, t.text_muted);
        }
    }
}

/// "6d ago" as Discord's thread cards put it.
fn short_ago(ms: u64) -> String {
    let now = chrono::Utc::now().timestamp_millis().max(0) as u64;
    let mins = now.saturating_sub(ms) / 60_000;
    match mins {
        0 => crate::i18n::tr("just now").into(),
        1..=59 => crate::i18n::trf("{mins}m ago", &[("mins", &mins)]),
        60..=1439 => crate::i18n::trf("{hours}h ago", &[("hours", &(mins / 60))]),
        1440..=43_199 => crate::i18n::trf("{days}d ago", &[("days", &(mins / 1440))]),
        _ => crate::i18n::tr("30d+ ago").into(),
    }
}

/// Regular (non-system) messages that can be grouped under one header.
fn is_regular(m: &Message) -> bool {
    matches!(m.kind, 0 | 19)
}

/// Discord offers Edit only on your own text messages: not on system messages
/// ("started a call"), forwards or polls.
fn editable(m: &Message) -> bool {
    is_regular(m) && !m.is_forward() && m.poll.is_none()
}

/// Width of an emoji picture in the message box.
const COMPOSER_EMOJI: f32 = 22.0;

/// `<:name:id>` / `<a:name:id>` at the start of `chars`: (length, image URL).
fn custom_emoji_token(chars: &[char]) -> Option<(usize, String)> {
    let end = chars.iter().take(100).position(|c| *c == '>')?;
    let inner: String = chars.get(1..end)?.iter().collect();
    let (animated, rest) = match inner.strip_prefix("a:") {
        Some(r) => (true, r),
        None => (false, inner.strip_prefix(':')?),
    };
    let (name, id) = rest.split_once(':')?;
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '~') {
        return None;
    }
    let id: u64 = id.parse().ok()?;
    Some((end + 1, super::emoji_img(Id(id), animated, 48)))
}

/// Emoji in message-box text: (first char, char count, image URL).
fn composer_emoji_spans(text: &str) -> Vec<(usize, usize, String)> {
    // (The legacy chat input shows what you typed, as text.)
    if super::LEGACY_INPUT.load(std::sync::atomic::Ordering::Relaxed) {
        return Vec::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<' {
            if let Some((n, url)) = custom_emoji_token(&chars[i..]) {
                out.push((i, n, url));
                i += n;
                continue;
            }
        }
        if let Some(n) = crate::emoji::emoji_len(&chars, i) {
            let seq: String = chars[i..i + n].iter().collect();
            out.push((i, n, twemoji_url(&seq)));
            i += n;
            continue;
        }
        i += 1;
    }
    out
}

/// The selection on the message box's right-to-left rows. egui highlights a
/// row's selection from the first selected character's x to the last one's,
/// which is backwards (so nothing) where the row runs right to left; this
/// fills the span those characters cover instead. Rows egui already
/// highlighted, and rows selected from end to end, are left to egui.
fn paint_rtl_selection(ui: &Ui, slot: egui::layers::ShapeIdx, out: &egui::text_edit::TextEditOutput) {
    let Some(range) = out.state.cursor.char_range() else { return };
    let (first, last) = (range.primary.index.min(range.secondary.index), range.primary.index.max(range.secondary.index));
    if first == last {
        return;
    }
    let fill = ui.visuals().selection.bg_fill;
    let clip = out.response.rect.intersect(ui.clip_rect());
    let mut shapes = Vec::new();
    let mut row_start = 0;
    for row in &out.galley.rows {
        let row_end = row_start + row.glyphs.len();
        let whole_row = first < row_start && last > row_end;
        if !whole_row && first < row_end && last > row_start && row.glyphs.iter().any(|g| g.is_rtl()) {
            let a = first.saturating_sub(row_start);
            let b = (last - row_start).min(row.glyphs.len());
            if a < b && row.x_offset(a) >= row.x_offset(b) {
                let (x0, x1) = row.glyphs[a..b].iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(x0, x1), g| (x0.min(g.pos.x), x1.max(g.pos.x + g.advance_width)));
                let rect = Rect::from_min_max(
                    pos2(out.galley_pos.x + x0, out.galley_pos.y + row.rect.min.y),
                    pos2(out.galley_pos.x + x1, out.galley_pos.y + row.rect.max.y),
                )
                .intersect(clip);
                if rect.is_positive() {
                    shapes.push(Shape::rect_filled(rect, 0.0, fill));
                }
            }
        }
        row_start = row_end + usize::from(row.ends_with_newline);
    }
    if !shapes.is_empty() {
        ui.painter().set(slot, Shape::Vec(shapes));
    }
}

/// Links in message-box text: byte ranges of each "http(s)://…" word.
fn composer_link_spans(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    for word in text.split_inclusive(char::is_whitespace) {
        let w = word.trim_end();
        if (w.starts_with("https://") || w.starts_with("http://")) && w.len() > "https://".len() {
            // (A sentence's closing punctuation isn't part of the link.)
            let end = w.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '"', '\'']).len();
            out.push(at..at + end);
        }
        at += word.len();
    }
    out
}

/// How a stretch of the message box is drawn besides plain text.
#[derive(Clone, Copy)]
enum Mark {
    Mention,
    Link,
    /// A picked slash command's "/name", and its options' "name:" tags.
    Command,
    Option,
}

/// Message-box layout: normal text, mentions as Discord's tinted chips and
/// links in the link colour (`marks`: byte ranges), and for each emoji an
/// invisible run one picture wide (the picture is painted on top by
/// [`paint_composer_emoji`]).
fn composer_layout(ui: &Ui, text: &str, font: FontId, color: Color32, wrap: f32, marks: &[(std::ops::Range<usize>, Mark)], t: &crate::style::Theme) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap;
    let normal = egui::TextFormat::simple(font.clone(), color);
    let row_h = ui.fonts(|f| f.row_height(&font));
    let hidden = egui::TextFormat {
        font_id: FontId::proportional(1.0),
        color: Color32::TRANSPARENT,
        line_height: Some(row_h),
        ..Default::default()
    };
    // (With typing effects the letters are painted elsewhere: only the
    // mention's tint shows here then.)
    let shown = |c: Color32| if color == Color32::TRANSPARENT { Color32::TRANSPARENT } else { c };
    let a = t.accent;
    let mention = egui::TextFormat {
        color: shown(t.brand_shade(if t.gradient.is_some() { Color32::from_rgb(187, 200, 255) } else { Color32::from_rgb(169, 187, 255) })),
        background: crate::style::rgba(a.r(), a.g(), a.b(), 61),
        ..normal.clone()
    };
    let link = egui::TextFormat { color: shown(t.text_link), ..normal.clone() };
    let command = egui::TextFormat { font_id: crate::style::medium(font.size), color: shown(t.header_primary), ..normal.clone() };
    let option = egui::TextFormat { color: shown(t.header_secondary), background: crate::style::overlay(0.24), ..normal.clone() };
    let format_at = |byte: usize| match marks.iter().find(|(r, _)| r.contains(&byte)) {
        Some((_, Mark::Mention)) => &mention,
        Some((_, Mark::Link)) => &link,
        Some((_, Mark::Command)) => &command,
        Some((_, Mark::Option)) => &option,
        None => &normal,
    };
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let spans = composer_emoji_spans(text);
    let (mut i, mut k) = (0, 0);
    while i < chars.len() {
        match spans.get(k) {
            Some(&(s, n, _)) if s == i => {
                // The gap goes before the (invisible) characters.
                let span: String = chars[s..s + n].iter().map(|(_, c)| c).collect();
                job.append(&span, COMPOSER_EMOJI, hidden.clone());
                i = s + n;
                k += 1;
            }
            next => {
                // Plain text up to the next emoji, a run per look.
                let end = next.map(|s| s.0).unwrap_or(chars.len());
                while i < end {
                    let f = format_at(chars[i].0);
                    let mut j = i + 1;
                    while j < end && std::ptr::eq(format_at(chars[j].0), f) {
                        j += 1;
                    }
                    let run: String = chars[i..j].iter().map(|(_, c)| c).collect();
                    job.append(&run, 0.0, f.clone());
                    i = j;
                }
            }
        }
    }
    if job.sections.is_empty() {
        job.append("", 0.0, normal);
    }
    job
}

/// `text` with the code of every server invite link replaced by dots.
fn mask_invites(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let hit = ["discord.gg/", "discord.com/invite/", "discordapp.com/invite/"].iter().filter_map(|p| rest.find(p).map(|i| i + p.len())).min();
        let Some(i) = hit else { break };
        out.push_str(&rest[..i]);
        let code = rest[i..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(rest.len() - i);
        if code > 0 {
            out.push_str("\u{2022}\u{2022}\u{2022}");
        }
        rest = &rest[i + code..];
    }
    out.push_str(rest);
    out
}

/// Byte offset of the `ci`-th character of `s` (its length past the end).
fn char_to_byte(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map_or(s.len(), |(i, _)| i)
}

/// The spell checker's red wavy underlines (Chrome's look: a 1 px wave, 4 px
/// long and 2 px tall, just under the baseline) below each misspelled word.
fn paint_misspellings(ui: &Ui, out: &egui::text_edit::TextEditOutput, text: &str, ranges: &[std::ops::Range<usize>]) {
    if ranges.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(out.text_clip_rect.intersect(ui.clip_rect()));
    let red = Color32::from_rgb(240, 71, 71);
    for r in ranges {
        let (a, b) = (text[..r.start].chars().count(), text[..r.end].chars().count());
        let start = out.galley.pos_from_ccursor(egui::text::CCursor::new(a));
        // (Stay on the word's row when it ends exactly at a wrap.)
        let end = out.galley.pos_from_cursor(&out.galley.from_ccursor(egui::text::CCursor { index: b, prefer_next_row: false }));
        if (start.top() - end.top()).abs() > 1.0 || end.left() <= start.left() {
            continue;
        }
        let y = out.galley_pos.y + start.bottom() - 2.0;
        let (x0, x1) = (out.galley_pos.x + start.left(), out.galley_pos.x + end.left());
        let mut points = Vec::new();
        let mut x = x0;
        let mut up = false;
        while x <= x1 {
            points.push(pos2(x, y + if up { -1.0 } else { 1.0 }));
            up = !up;
            x += 2.0;
        }
        if points.len() > 1 {
            painter.add(egui::Shape::line(points, Stroke::new(1.0_f32, red)));
        }
    }
}

/// Paint the emoji pictures over the gaps [`composer_layout`] left.
/// `shift`: how far the character at an index is moved right now (typing effects).
fn paint_composer_emoji(ui: &Ui, out: &egui::text_edit::TextEditOutput, text: &str, shift: &dyn Fn(usize) -> egui::Vec2) {
    let spans = composer_emoji_spans(text);
    if spans.is_empty() {
        return;
    }
    // Char index → (glyph x, row rect), in galley coordinates.
    let mut glyphs: Vec<(f32, Rect)> = Vec::new();
    for row in &out.galley.rows {
        for g in &row.glyphs {
            glyphs.push((g.pos.x, row.rect));
        }
        if row.ends_with_newline {
            glyphs.push((row.rect.right(), row.rect));
        }
    }
    let painter = ui.painter().with_clip_rect(out.text_clip_rect.intersect(ui.clip_rect()));
    for (start, _, url) in spans {
        let Some(&(x, row)) = glyphs.get(start) else { continue };
        let size = COMPOSER_EMOJI - 2.0;
        let r = Rect::from_min_size(out.galley_pos + vec2(x - COMPOSER_EMOJI + 1.0, row.center().y - size / 2.0) + shift(start), vec2(size, size));
        if !painter.clip_rect().intersects(r) {
            continue;
        }
        if let Ok(egui::load::TexturePoll::Ready { texture }) = egui::Image::new(url).load_for_size(ui.ctx(), r.size()) {
            painter.image(texture.id, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
}

/// The message is just a link to a GIF / image that Discord shows as media:
/// Discord hides the link text then.
pub(super) fn link_only_media(m: &Message) -> bool {
    let c = m.content.trim();
    let single_url = (c.starts_with("https://") || c.starts_with("http://")) && !c.contains(char::is_whitespace);
    single_url && m.embeds.iter().any(|e| matches!(e.kind.as_deref(), Some("gifv" | "image")))
}

/// A lone link Discord would show as media, judged by the link itself: the
/// GIF services' pages and direct picture / clip files. (For a quoted
/// message whose embed isn't known here, e.g. one that was still unfurling.)
fn media_link(content: &str) -> bool {
    let c = content.trim();
    if !(c.starts_with("https://") || c.starts_with("http://")) || c.contains(char::is_whitespace) {
        return false;
    }
    let rest = c.split_once("://").map_or("", |(_, r)| r);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.trim_start_matches("www.").to_ascii_lowercase();
    let path = path.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let gif_page = match host.as_str() {
        "tenor.com" => path.starts_with("view/") || path.contains("/view/"),
        "giphy.com" => path.starts_with("gifs/") || path.starts_with("clips/"),
        "klipy.com" => path.starts_with("gifs/") || path.starts_with("gif/") || path.starts_with("clips/"),
        "media.tenor.com" | "c.tenor.com" | "media.giphy.com" | "i.giphy.com" | "static.klipy.com" | "i.imgur.com" => true,
        h => h.starts_with("media") && h.ends_with(".giphy.com"),
    };
    gif_page || [".gif", ".gifv", ".png", ".jpg", ".jpeg", ".webp", ".avif"].iter().any(|e| path.ends_with(e))
}

/// Discord's voice message waveform width for a message `secs` long: from 40 px at half a
/// second to 294 px at 45 seconds, cut to whole 6 px bar steps (less the last gap).
fn waveform_width(secs: f32) -> f32 {
    let w = if secs <= 0.5 { 40.0 } else if secs >= 45.0 { 294.0 } else { (secs - 0.5) / 44.5 * 254.0 + 40.0 };
    6.0 * ((w + 4.0) / 6.0).floor() - 4.0
}

/// Voice message waveforms as bar heights, by attachment URL and bar count: each one is
/// decoded once instead of every frame. The last 64 are kept.
#[derive(Clone, Default)]
struct Waveforms(std::collections::VecDeque<(egui::Id, std::sync::Arc<[f32]>)>);

fn waveform_cached(ui: &Ui, url: &str, waveform: &str, count: usize) -> std::sync::Arc<[f32]> {
    let key = egui::Id::new((url, count));
    ui.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<Waveforms>(egui::Id::new("voice_waveforms"));
        if let Some((_, bars)) = cache.0.iter().find(|(k, _)| *k == key) {
            return bars.clone();
        }
        let bars: std::sync::Arc<[f32]> = crate::audio::waveform_bars(waveform, count).into();
        if cache.0.len() == 64 {
            cache.0.pop_front();
        }
        cache.0.push_back((key, bars.clone()));
        bars
    })
}

/// A disc with a top-to-bottom gradient (Discord's play buttons). A plain anti-aliased disc
/// underneath smooths the gradient mesh's hard rim.
fn gradient_disc(painter: &egui::Painter, center: Pos2, radius: f32, top: Color32, bottom: Color32) {
    const STEPS: u32 = 24;
    painter.circle_filled(center, radius, top.lerp_to_gamma(bottom, 0.5));
    let at = |y: f32| top.lerp_to_gamma(bottom, ((y - center.y) / (2.0 * radius) + 0.5).clamp(0.0, 1.0));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, at(center.y));
    for i in 0..STEPS {
        let angle = i as f32 / STEPS as f32 * std::f32::consts::TAU;
        let p = center + (radius - 0.5) * vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(p, at(p.y));
    }
    for i in 0..STEPS {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % STEPS);
    }
    painter.add(Shape::mesh(mesh));
}

/// What a reply's quoted line says in place of text, like Discord: nothing
/// to quote but a sticker or an attachment / media link.
pub(super) fn reply_placeholder(r: &Message) -> Option<&'static str> {
    if r.is_voice_message() {
        return Some(crate::i18n::tr("Click to see voice message"));
    }
    if !r.content.trim().is_empty() && !link_only_media(r) && !media_link(&r.content) {
        return None;
    }
    Some(if r.attachments.is_empty() && r.embeds.is_empty() && !r.sticker_items.is_empty() { crate::i18n::tr("Click to see sticker") } else { crate::i18n::tr("Click to see attachment") })
}

/// `who` is the author as the channel names them (server or friend nickname).
fn system_text(m: &Message, who: &str) -> Option<String> {
    Some(match m.kind {
        0 | 19 | 20 | 23 => return None,
        1 => crate::i18n::trf("{who} added someone to the group.", &[("who", &who)]),
        2 => crate::i18n::trf("{who} removed someone from the group.", &[("who", &who)]),
        3 => crate::i18n::trf("{who} started a call.", &[("who", &who)]),
        4 => crate::i18n::trf("{who} changed the channel name.", &[("who", &who)]),
        5 => crate::i18n::trf("{who} changed the channel icon.", &[("who", &who)]),
        6 => crate::i18n::trf("{who} pinned a message to this channel.", &[("who", &who)]),
        7 => crate::i18n::trf("{who} joined the server. Say hi! 👋", &[("who", &who)]),
        8..=11 => crate::i18n::trf("{who} boosted the server! 🚀", &[("who", &who)]),
        18 | 46 | FRIEND_REQUEST_ACCEPTED => return None,
        _ => {
            if m.content.is_empty() {
                crate::i18n::trf("{who} did something Patina can't display yet.", &[("who", &who)])
            } else {
                return None;
            }
        }
    })
}

/// How long a call lasted, the way Discord says it ("a few seconds", "5 minutes").
fn lasted(secs: i64) -> String {
    let minutes = (secs as f64 / 60.0).round() as i64;
    let hours = (secs as f64 / 3600.0).round() as i64;
    match secs {
        ..=44 => crate::i18n::tr("a few seconds").into(),
        45..=89 => crate::i18n::tr("a minute").into(),
        90..=2_699 => crate::i18n::trf("{minutes} minutes", &[("minutes", &minutes)]),
        2_700..=5_399 => crate::i18n::tr("an hour").into(),
        5_400..=79_199 => crate::i18n::trf("{hours} hours", &[("hours", &hours)]),
        79_200..=129_599 => crate::i18n::tr("a day").into(),
        _ => crate::i18n::trf("{days} days", &[("days", &((secs as f64 / 86_400.0).round() as i64))]),
    }
}

/// A DM call's line, and whether it is one you missed: "X started a call." while it
/// runs, then "X started a call that lasted …" or "You missed a call from X that lasted …".
fn call_text(m: &Message, who: &str, me: Option<Id>) -> (String, bool) {
    let seconds = m.call.as_ref().and_then(|c| c.ended_timestamp.as_deref()).and_then(|end| {
        let start = chrono::DateTime::parse_from_rfc3339(&m.timestamp).ok()?;
        let end = chrono::DateTime::parse_from_rfc3339(end).ok()?;
        Some((end - start).num_seconds().max(0))
    });
    let missed = Some(m.author.id) != me && m.call.as_ref().is_some_and(|c| me.is_some_and(|me| !c.participants.contains(&me)));
    match seconds {
        None => (crate::i18n::trf("{who} started a call.", &[("who", &who)]), false),
        Some(s) if missed => (crate::i18n::trf("You missed a call from {who} that lasted {duration}.", &[("who", &who), ("duration", &lasted(s))]), true),
        Some(s) => (crate::i18n::trf("{who} started a call that lasted {duration}.", &[("who", &who), ("duration", &lasted(s))]), false),
    }
}

/// `system_icon`'s kind for a missed call (no Discord message type uses it).
const MISSED_CALL: u8 = 253;

/// Discord's NEW line colour (--background-feedback-notification).
const NEW_RED: Color32 = Color32::from_rgb(210, 45, 57);
/// Discord's ChatCheckIcon (Mark As Read), in white.
const CHAT_CHECK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none"><path fill="#fff" d="M12.66 21.98c.4-.03.56-.51.28-.8l-.06-.06a3 3 0 1 1 4.24-4.24l.53.52c.2.2.5.2.7 0l2.53-2.52a3 3 0 0 1 .64-.5c.14-.07.24-.2.27-.34a10 10 0 1 0-18.24 3.32c.13.19.11.44-.04.61l-2.06 2.37A1 1 0 0 0 2.2 22H12c.22 0 .44 0 .66-.02Z"/><path fill="#fff" d="M23.7 17.7a1 1 0 0 0-1.4-1.4L18 20.58l-2.3-2.3a1 1 0 0 0-1.4 1.42l3 3a1 1 0 0 0 1.4 0l5-5Z"/></svg>"##;

/// The red NEW line (no date on it) at `y`, across the message list.
fn new_line(ui: &Ui, y: f32) {
    let r = ui.max_rect();
    let right = r.right() - 14.0;
    ui.painter().rect_filled(Rect::from_x_y_ranges((r.left() + 16.0)..=right, y..=y + 1.0), 0.0, NEW_RED);
    new_pill(ui.painter(), right, y);
}

/// Discord's red "NEW" tag at the right end of the line at `y`: a 13 px
/// pill with an arrow-shaped cap on its left.
fn new_pill(painter: &egui::Painter, right: f32, y: f32) {
    let galley = painter.layout_no_wrap(crate::i18n::tr("NEW").into(), FontId::new(10.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
    let w = 1.0 + galley.size().x + 4.0;
    let pill = Rect::from_min_max(pos2(right - w, y - 7.0), pos2(right, y + 6.0));
    painter.rect_filled(pill, Rounding { nw: 0.0, sw: 0.0, ne: 4.0, se: 4.0 }, NEW_RED);
    // The cap: Discord's 8×13 arrow (path + its 1 px stroke).
    let (x0, y0) = (pill.left() - 8.0, pill.top());
    let cap = [(8.5, 0.0), (6.9, 0.3), (5.4, 1.2), (0.2, 6.5), (5.4, 11.8), (6.9, 12.7), (8.5, 13.0)];
    painter.add(Shape::convex_polygon(cap.iter().map(|&(x, yy)| pos2(x0 + x, y0 + yy)).collect(), NEW_RED, Stroke::NONE));
    painter.galley(pos2(pill.left() + 1.0, pill.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
}

/// Where the "who reacted" lookup for a reaction is kept (a changed count
/// asks again).
/// How many of WhoReacted's on-screen lookups may be out at once.
const REACTOR_LOOKUPS_AT_ONCE: usize = 2;

fn reactors_tag(msg: Id, emoji: &ReactionEmoji, count: u32, burst: bool) -> String {
    format!("rx:{msg}:{}:{}:{count}:{}", emoji.id.map_or(0, |i| i.0), emoji.name.as_deref().unwrap_or(""), u8::from(burst))
}

fn local_day(ts: &str) -> Option<chrono::NaiveDate> {
    chrono::DateTime::parse_from_rfc3339(ts)
        .ok()
        .map(|d| d.with_timezone(&chrono::Local).date_naive())
}

/// What an image attachment shows at most `max_w` wide, and at what size:
/// a right-sized copy from Discord's media proxy, a GIF's original file (so
/// it plays), or the bytes of one being sent. `sharp`: the plugins'
/// FixImagesQuality, with the screen's pixels a point.
fn attachment_picture(a: &Attachment, max_w: f32, sharp: Option<f32>) -> (String, egui::Vec2) {
    let (w, h) = fit(a.width.unwrap_or(550) as f32, a.height.unwrap_or(350) as f32, max_w, 350.0);
    let base = if a.proxy_url.is_empty() { &a.url } else { &a.proxy_url };
    let url = if base.starts_with("bytes://") {
        base.clone()
    } else if is_gif_attachment(a) {
        super::anim(&a.url)
    } else {
        let sep = if base.contains('?') { '&' } else { '?' };
        match sharp {
            Some(scale) => {
                let (pw, ph) = fix_images_quality::pixel_size(w, h, scale, a.width.zip(a.height));
                format!("{base}{sep}format=webp&quality=lossless&width={pw}&height={ph}")
            }
            None => format!("{base}{sep}width={}&height={}", w as u32, h as u32),
        }
    };
    (url, vec2(w, h))
}

fn is_gif_attachment(a: &Attachment) -> bool {
    a.content_type.as_deref() == Some("image/gif") || a.filename.to_ascii_lowercase().ends_with(".gif")
}

/// What screen readers say for a picture, as Discord labels it: the
/// description its sender wrote, else "GIF" for a GIF and "Image" for the rest.
pub(super) fn media_alt(description: Option<&str>, gif: bool) -> &str {
    match description.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => d,
        None if gif => "GIF",
        None => crate::i18n::tr("Image"),
    }
}

/// Start decoding a message's pictures before its row comes into view (in
/// the background; the row draws them once there). Not GIFs, which play
/// from their own file, nor spoilers.
fn decode_ahead(ctx: &egui::Context, m: &Message, max_w: f32, sharp: Option<f32>) {
    for a in m.attachments.iter().filter(|a| a.is_image() && !is_gif_attachment(a) && !a.is_spoiler() && !a.is_explicit()) {
        let (url, _) = attachment_picture(a, max_w, sharp);
        if url.starts_with("https://") {
            let _ = ctx.try_load_image(&url, egui::load::SizeHint::default());
        }
    }
}

pub(super) fn fit(w: f32, h: f32, max_w: f32, max_h: f32) -> (f32, f32) {
    let scale = (max_w / w).min(max_h / h).min(1.0);
    ((w * scale).max(1.0), (h * scale).max(1.0))
}

/// Discord's mention: medium weight, 3 px corners, 2 px of padding each
/// side. Blurple at 24 % (solid, white text when hovered); a role mention
/// takes the role's colour at 10 % (30 % hovered).
fn mention_chip(ui: &mut Ui, t: &crate::style::Theme, text: String, size: f32, role: Option<Color32>) -> Response {
    mention_chip_with(ui, t, None, text, size, role, true)
}

/// What a mention chip shows before its text.
#[derive(Clone, Copy)]
enum ChipLead<'a> {
    /// An icon (a channel's # or speaker).
    Glyph(&'a str),
    /// A round picture (MentionAvatars' avatar).
    Avatar(&'a str),
}

/// [`mention_chip`] with an icon or picture before the text, and
/// `interactive` off for mentions that do nothing when clicked (roles,
/// @everyone): those don't light up or show a hand.
fn mention_chip_with(ui: &mut Ui, t: &crate::style::Theme, lead: Option<ChipLead>, text: String, size: f32, role: Option<Color32>, interactive: bool) -> Response {
    let glyph = match lead {
        Some(ChipLead::Glyph(g)) => Some(g),
        _ => None,
    };
    let fg = role.unwrap_or_else(|| t.brand_shade(if t.gradient.is_some() { Color32::from_rgb(187, 200, 255) } else { Color32::from_rgb(169, 187, 255) }));
    let font = crate::style::medium(size);
    let galley = ui.painter().layout_no_wrap(text.clone(), font.clone(), fg);
    // A channel's name is drawn as the channel list draws it: its emoji as
    // pictures and its "┃" / "」" separators the way Discord shows them.
    // (Measured with a painter that draws nothing.)
    let text_w = if glyph.is_some() { super::paint_text_emoji(ui, &ui.painter().with_clip_rect(Rect::NOTHING), Pos2::ZERO, &text, font.clone(), fg).width() } else { galley.size().x };
    // Discord's channel icon: 1 em wide, a little gap before the name.
    let icon_w = if lead.is_some() { size + 2.0 } else { 0.0 };
    // (In 14 px text the chip stays inside the 18 px line.)
    let h = if size < text_px() { galley.size().y.min((size * 9.0 / 7.0).round()) } else { galley.size().y };
    let (rect, resp) = ui.allocate_exact_size(vec2(icon_w + text_w + 4.0, h), if interactive { Sense::click() } else { Sense::hover() });
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = interactive && resp.hovered();
    let a = |c: Color32, alpha: f32| crate::style::rgba(c.r(), c.g(), c.b(), (alpha * 255.0).round() as u8);
    let (bg, fg) = match role {
        Some(c) => (a(c, if hovered { 0.3 } else { 0.1 }), c),
        None if hovered => (t.accent, Color32::WHITE),
        None => (a(t.accent, 0.24), fg),
    };
    ui.painter().rect_filled(rect, 3.0, bg);
    if let Some(ChipLead::Avatar(url)) = lead {
        super::paint_avatar(ui, Rect::from_center_size(pos2(rect.left() + 2.0 + size / 2.0, rect.center().y), vec2(size, size)), Some(url.to_string()), &text);
    }
    if let Some(g) = glyph {
        ui.painter().text(pos2(rect.left() + 2.0 + size / 2.0, rect.center().y), Align2::CENTER_CENTER, g, icon_font(size * 0.9), fg);
        super::paint_text_emoji(ui, ui.painter(), pos2(rect.left() + 2.0 + icon_w, rect.center().y), &text, font, fg);
    } else {
        ui.painter().galley_with_override_text_color(pos2(rect.left() + 2.0 + icon_w, rect.center().y - galley.size().y / 2.0), galley, fg);
    }
    if interactive {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// An emoji in a line of text. Discord's 22 px emoji sit inside the 22 px
/// line without making it taller, so the widget is only as tall as the text
/// and the picture overhangs it; jumbo emoji (emoji-only messages) take
/// their full size.
fn inline_emoji(ui: &mut Ui, url: String, text_size: f32, emoji_size: f32) -> Response {
    if emoji_size > text_size * 1.5 {
        return ui.add(egui::Image::new(url).fit_to_exact_size(vec2(emoji_size, emoji_size)));
    }
    let row_h = ui.fonts(|f| f.row_height(&FontId::proportional(text_size)));
    let (rect, resp) = ui.allocate_exact_size(vec2(emoji_size, row_h.min(emoji_size)), Sense::hover());
    egui::Image::new(url).paint_at(ui, Rect::from_center_size(rect.center(), vec2(emoji_size, emoji_size)));
    resp
}

/// Discord's spoiler colours: (hidden, hidden + hovered, revealed).
pub(super) fn spoiler_colors(t: &crate::style::Theme) -> (Color32, Color32, Color32) {
    let (mut hidden, mut hover) = (Color32::from_rgb(103, 102, 112), Color32::from_rgb(132, 133, 141));
    if t.gradient.is_some() {
        // A client theme mixes its dark base in (color-mix … 66 %).
        hidden = hidden.lerp_to_gamma(t.overlays.color, 0.4);
        hover = hover.lerp_to_gamma(t.overlays.color, 0.4);
    }
    (hidden, hover, crate::style::rgba(151, 151, 159, 31))
}

/// Discord's box in place of the composer on a message request: "Accept the
/// request to send a message…" with Decline / Accept DM. Some(accepted).
pub(super) fn request_bar(ui: &mut Ui, t: &crate::style::Theme) -> Option<bool> {
    let mut answer = None;
    Frame::none()
        .fill(Color32::from_black_alpha(31))
        .stroke(Stroke::new(1.0_f32, crate::style::overlay(0.2)))
        .rounding(8.0)
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let accept = Button::new(RichText::new(crate::i18n::tr("Accept DM")).size(15.0).color(Color32::WHITE))
                        .fill(t.accent)
                        .stroke(Stroke::new(1.0_f32, crate::style::rgba(255, 255, 255, 20)))
                        .rounding(8.0)
                        .min_size(vec2(0.0, 32.0));
                    if ui.add(accept).clicked() {
                        answer = Some(true);
                    }
                    let decline = Button::new(RichText::new(crate::i18n::tr("Decline")).size(15.0).color(t.header_primary))
                        .fill(crate::style::overlay(0.12))
                        .stroke(Stroke::new(1.0_f32, crate::style::overlay(0.04)))
                        .rounding(8.0)
                        .min_size(vec2(0.0, 32.0));
                    if ui.add(decline).clicked() {
                        answer = Some(false);
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(RichText::new(crate::i18n::tr("Accept the request to send a message, view attachments and use links.")).size(15.0).color(t.text_muted)).wrap());
                    });
                });
            });
        });
    answer
}

/// A context-menu row with just a label (the message box's Cut / Copy /
/// Paste); greyed out and inert when `enabled` is false.
fn text_menu_row(ui: &mut Ui, t: &crate::style::Theme, label: &str, enabled: bool) -> Response {
    super::ctx_row(ui, t, None, label, None, false, enabled)
}

/// A Discord-style context menu row: icon, label, optional submenu chevron.
fn menu_row(ui: &mut Ui, t: &crate::style::Theme, glyph: &str, label: &str, danger: bool, chevron: bool) -> Response {
    super::ctx_row(ui, t, Some(glyph), label, chevron.then_some(icon::CHEVRON), danger, true)
}

/// A 32×32 icon button in the channel header toolbar.
fn header_icon(ui: &mut Ui, t: &crate::style::Theme, glyph: &str, active: bool, tip: &str) -> Response {
    // Discord: 32 px buttons, 20 px icons in --text-muted (white when on / hovered).
    let (r, b) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let b = b.on_hover_cursor(egui::CursorIcon::PointingHand);
    super::a11y(&b, egui::WidgetType::Button, tip);
    let c = if active || b.hovered() { t.header_primary } else { t.text_muted };
    super::paint_icon(ui.painter(), Rect::from_center_size(r.center(), vec2(20.0, 20.0)), glyph, c);
    b.on_hover_text(tip)
}

fn menu_separator(ui: &mut Ui, t: &crate::style::Theme) {
    super::ctx_separator(ui, t);
}

/// A pending upload: preview, name, size and a trash button that overhangs
/// the top-right corner (Serein's design).
/// What was clicked on an upload's tile (Discord's action bar on it).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TileAct {
    Spoiler,
    Edit,
    Remove,
}

fn upload_tile(ui: &mut Ui, t: &crate::style::Theme, u: &crate::features::PendingUpload) -> Option<TileAct> {
    let (rect, _) = ui.allocate_exact_size(vec2(176.0, 168.0), Sense::hover());
    ui.painter().rect(rect, 8.0, t.bg_secondary, Stroke::new(1.0_f32, t.bg_tertiary));
    let preview = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(160.0, 108.0));
    if let (true, discord::model::UploadData::Memory(bytes)) = (u.is_image, &u.data) {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(preview)
                .layout(Layout::centered_and_justified(egui::Direction::TopDown)),
        );
        child.add(
            egui::Image::from_bytes(u.uri.clone(), egui::load::Bytes::Shared(bytes.clone()))
                .max_size(preview.size())
                .rounding(4.0),
        );
    } else {
        ui.painter().rect_filled(preview, 4.0, t.bg_secondary_alt);
        let icon = Rect::from_center_size(preview.center(), vec2(36.0, 48.0));
        super::file_icons::paint(ui, icon, super::file_icons::file_kind(&u.name, None));
    }
    if u.spoiler {
        // Covered as it will be in the chat, under Discord's "SPOILER" tag.
        ui.painter().rect_filled(preview, 4.0, spoiler_colors(t).0);
        let g = ui.painter().layout_no_wrap("SPOILER".into(), FontId::new(12.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
        let pill = Rect::from_center_size(preview.center(), g.size() + vec2(16.0, 10.0));
        ui.painter().rect_filled(pill, 20.0, Color32::from_black_alpha(153));
        ui.painter().galley(pill.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    let painter = ui.painter_at(rect.shrink(8.0));
    painter.text(
        pos2(rect.left() + 8.0, preview.bottom() + 8.0),
        Align2::LEFT_TOP,
        &u.name,
        egui::FontId::new(13.0, egui::FontFamily::Name(crate::style::BOLD.into())),
        t.header_primary,
    );
    painter.text(
        pos2(rect.left() + 8.0, preview.bottom() + 26.0),
        Align2::LEFT_TOP,
        human_size(u.size),
        FontId::proportional(12.0),
        t.text_muted,
    );
    // Discord's action bar over the tile's corner: Spoiler, Modify, Remove.
    let bar = Rect::from_min_size(pos2(rect.right() - 98.0, rect.top() - 10.0), vec2(108.0, 36.0));
    ui.painter().rect(bar, 6.0, t.bg_primary, Stroke::new(1.0_f32, t.bg_tertiary));
    let mut act = None;
    let buttons = [
        (TileAct::Spoiler, if u.spoiler { icon::EYE_SLASH } else { icon::EYE }, "Spoiler Attachment"),
        (TileAct::Edit, icon::EDIT, "Modify Attachment"),
        (TileAct::Remove, icon::DELETE, "Remove Attachment"),
    ];
    for (i, (what, glyph, tip)) in buttons.into_iter().enumerate() {
        let r = Rect::from_min_size(bar.min + vec2(2.0 + i as f32 * 34.67, 2.0), vec2(32.0, 32.0));
        let resp = ui.interact(r, egui::Id::new(("upload_tile", &u.uri, i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let hovered = resp.hovered();
        let (fill, colour) = match what {
            TileAct::Remove if hovered => (t.danger, Color32::WHITE),
            TileAct::Remove => (Color32::TRANSPARENT, t.danger),
            TileAct::Spoiler if u.spoiler => (if hovered { t.bg_hover } else { Color32::TRANSPARENT }, t.interactive_active),
            _ => (if hovered { t.bg_hover } else { Color32::TRANSPARENT }, if hovered { t.interactive_hover } else { t.interactive_normal }),
        };
        ui.painter().rect_filled(r, 4.0, fill);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, icon_font(18.0), colour);
        if resp.on_hover_text(crate::i18n::tr(tip)).clicked() {
            act = Some(what);
        }
    }
    act
}

impl Patina {
    pub fn chat_ui(&mut self, ui: &mut Ui) {
        // A thread Patina had to fetch before opening it.
        match self.api_take("open-thread") {
            Some(Ok(v)) => {
                self.store.upsert_channel(&v);
                if let Some(id) = Id::from_value(&v["id"]) {
                    self.open_thread(id);
                }
            }
            Some(Err(e)) => self.toast(crate::i18n::trf("Couldn't open the thread: {error}", &[("error", &e)]), true),
            None => {}
        }
        if self.discover.is_some() {
            self.discover_ui(ui);
            return;
        }
        let t = self.theme.clone();
        if self.current_guild.is_none() && (self.friends_open || self.current_channel.is_none()) {
            if self.requests_open {
                self.message_requests_ui(ui);
            } else if let Some(page) = self.store_page {
                match page {
                    crate::features::StorePage::Nitro => self.nitro_ui(ui),
                    crate::features::StorePage::Shop => self.shop_ui(ui),
                    crate::features::StorePage::Quests => self.quests_ui(ui),
                }
            } else {
                self.friends_ui(ui);
            }
            return;
        }
        let Some(ch) = self.current_channel else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new(crate::i18n::tr("Pick a channel to start chatting.")).size(16.0).color(t.text_muted));
            });
            return;
        };
        let Some(channel) = self.store.channels.get(&ch).cloned() else { return };
        if self.store.is_hidden(&channel) {
            self.hidden_channel_ui(ui, &channel);
            return;
        }
        let name = self.store.label(&channel);
        self.message_select_input(ch);

        let (mut open_pins, mut toggle_members, mut do_search, mut toggle_profile) = (false, false, false, false);
        // The search box (for its list of filters) and a row picked with the keyboard.
        // (Ctrl+F focuses it by this id: see shortcuts.rs.)
        let search_id = egui::Id::new("chat_search_input");
        let mut search_bar: Option<(Rect, Option<usize>)> = None;
        let mut open_notify: Option<Rect> = None;
        let (mut start_call, mut start_video, mut toggle_group_members, mut open_invite) = (false, false, false, false);
        let mut open_threads: Option<Pos2> = None;
        let mut go_parent: Option<Id> = None;
        let is_forum = channel_kind::is_forum(channel.kind);
        let is_dm = channel.kind == channel_kind::DM;
        let is_group = channel.kind == channel_kind::GROUP_DM;
        // Calls and adding people: DMs and group DMs with people (not Discord's system DM).
        let with_people = channel.guild_id.is_none() && !channel.recipients.first().is_some_and(|u| u.system);
        // Discord: "Search <server>", and in a DM the other person's username.
        let place = match channel.guild_id.and_then(|g| self.store.guilds.get(&g)) {
            Some(g) => g.guild.name.clone(),
            None => channel.recipients.first().filter(|_| is_dm).map_or_else(|| name.clone(), |u| u.username.clone()),
        };
        TopBottomPanel::top("chat_header")
            .exact_height(super::HEADER)
            // Discord: 15 px in on the left, 8 px on the right.
            .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 15.0, right: 8.0, top: 0.0, bottom: 0.0 }))
            .show_inside(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let left_w = (ui.available_width() - 420.0).max(120.0);
                    ui.scope(|ui| {
                        ui.set_max_width(left_w);
                        if channel.guild_id.is_some() {
                            let (r, _) = ui.allocate_exact_size(vec2(21.0, 24.0), Sense::hover());
                            let r = Rect::from_min_size(pos2(r.left(), r.top()), vec2(20.0, 24.0));
                            let g = super::channel_icon(channel.kind);
                            let g = if self.store.is_private(&channel) { super::locked_icon(g) } else { g };
                            super::paint_icon(ui.painter(), Rect::from_center_size(r.center(), vec2(20.0, 20.0)), g, t.channel_default);
                        } else {
                            // Discord: a 20 px avatar 16 px in, its status dot cut into
                            // the bottom-right corner.
                            ui.add_space(1.0);
                            let (r, _) = ui.allocate_exact_size(vec2(20.0, 24.0), Sense::hover());
                            let r = Rect::from_center_size(r.center(), vec2(20.0, 20.0));
                            let other = channel.recipients.first().filter(|_| is_dm);
                            let picture = match other {
                                Some(u) => Some(u.avatar_or_default(48)),
                                None if is_group => Some(super::group_dm_icon(ui.ctx(), &channel, 48)),
                                None => None,
                            };
                            paint_avatar(ui, r, picture, &name);
                            if let Some(u) = other {
                                super::paint_status_dot(ui, r.right_bottom() - vec2(3.0, 3.0), 3.0, self.store.dot_status(u.id), t.bg_primary);
                            }
                        }
                        // A thread: its channel first ("resources ›"), which takes you back.
                        if let Some(parent) = channel.parent_id.filter(|_| channel_kind::is_thread(channel.kind)).and_then(|p| self.store.channels.get(&p)) {
                            let label = Label::new(RichText::new(Store::channel_label(parent)).font(crate::style::medium(16.0)).color(t.text_muted)).selectable(false).sense(Sense::click());
                            if ui.add(label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                go_parent = Some(parent.id);
                            }
                            ui.add_space(4.0);
                            ui.label(RichText::new(icon::CHEVRON).font(icon_font(9.0)).color(t.text_muted));
                            ui.add_space(4.0);
                        }
                        // Name with its emoji drawn as pictures (e.g. "🧽 | queue").
                        let y = ui.max_rect().center().y;
                        let x = ui.cursor().min.x;
                        let painter = ui.painter().clone();
                        let r = super::paint_text_emoji(ui, &painter, pos2(x, y), &name, crate::style::medium(16.0), t.header_primary);
                        ui.allocate_exact_size(vec2(r.width(), 24.0), Sense::hover());
                        // A DM: the other person's activity in a pill 16 px after the
                        // name (Discord: 14 px icon, 4 px, 14 px medium text; 2 x 4 px
                        // padding, 8 px corners, shaded while hovered).
                        let activity = channel.recipients.first().filter(|_| is_dm).and_then(|u| self.store.presences.get(&u.id)).and_then(super::SubLine::of);
                        if let Some(super::SubLine::Status { activity: Some((glyph, text)), .. }) = activity {
                            ui.add_space(16.0);
                            let font = crate::style::medium(14.0);
                            let tw = ui.painter().layout_no_wrap(text.clone(), font.clone(), t.text_normal).size().x;
                            let w = (4.0 + 14.0 + 4.0 + tw + 4.0).min(ui.available_width().max(0.0));
                            let (pr, pb) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
                            if pb.hovered() {
                                ui.painter().rect_filled(pr, 8.0, t.bg_hover);
                            }
                            let clip = ui.painter().with_clip_rect(pr.intersect(ui.clip_rect()));
                            if !glyph.is_empty() {
                                clip.text(pos2(pr.left() + 11.0, pr.center().y), Align2::CENTER_CENTER, glyph, icon_font(14.0), t.text_normal);
                            }
                            clip.text(pos2(pr.left() + 22.0, pr.center().y), Align2::LEFT_CENTER, &text, font, t.text_normal);
                        }
                        if let Some(topic) = channel.topic.as_deref().filter(|s| !s.is_empty()) {
                            ui.add_space(6.0);
                            ui.label(RichText::new("|").color(t.channel_default));
                            ui.add(Label::new(RichText::new(topic).size(13.0).color(t.text_muted)).truncate());
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        // Search box: Discord's 244 × 32, a hairline border on the
                        // surface, 14 px medium placeholder, magnifier on the right.
                        let (sr, _) = ui.allocate_exact_size(vec2(244.0, 32.0), Sense::hover());
                        ui.painter().rect_stroke(sr, 8.0, Stroke::new(1.0_f32, crate::style::rgba(145, 145, 150, 51)));
                        let icon_r = Rect::from_min_size(pos2(sr.right() - 25.0, sr.top() + 4.0), vec2(24.0, 24.0));
                        ui.painter().text(icon_r.center(), Align2::CENTER_CENTER, icon::SEARCH, icon_font(14.0), t.interactive_normal);
                        let text_r = Rect::from_min_max(pos2(sr.left() + 7.0, sr.top() + 1.0), pos2(icon_r.left() - 2.0, sr.bottom() - 1.0));
                        // "Search A Long Server Na…": cut to fit, like Discord.
                        let hint_color = Color32::from_rgb(166, 166, 174);
                        let mut hint = crate::i18n::trf("Search {place}", &[("place", &place)]);
                        let fits = |s: &str| ui.painter().layout_no_wrap(s.to_string(), crate::style::medium(14.0), hint_color).size().x <= text_r.width() - 2.0;
                        if !fits(&hint) {
                            while hint.chars().count() > 8 && !fits(&format!("{hint}…")) {
                                hint.pop();
                            }
                            hint = format!("{}…", hint.trim_end());
                        }
                        let key_pick = self.search_keys(ui.ctx(), search_id);
                        let search = ui.put(
                            text_r,
                            TextEdit::singleline(&mut self.search_input)
                                .id(search_id)
                                .frame(false)
                                .font(crate::style::medium(14.0))
                                .hint_text(RichText::new(hint).font(crate::style::medium(14.0)).color(hint_color))
                                .desired_width(text_r.width())
                                .vertical_align(Align::Center)
                                .margin(vec2(0.0, 0.0)),
                        );
                        ui.add_space(4.0);
                        do_search = search.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.search_input.trim().is_empty();
                        search_bar = Some((sr, key_pick));
                        if channel.guild_id.is_some() {
                            let r = header_icon(ui, &t, icon::PEOPLE, self.show_members, if self.show_members { crate::i18n::tr("Hide Member List") } else { crate::i18n::tr("Show Member List") });
                            toggle_members = r.clicked();
                        } else if is_group {
                            let on = self.show_group_members;
                            toggle_group_members = header_icon(ui, &t, icon::PEOPLE, on, if on { crate::i18n::tr("Hide Member List") } else { crate::i18n::tr("Show Member List") }).clicked();
                        } else if is_dm {
                            // Discord offers the profile panel only in a window at
                            // least 1132 px wide (greyed out, "(Unavailable)", below).
                            if super::dm_profile_fits(ui.ctx()) {
                                let on = self.show_dm_profile;
                                let r = header_icon(ui, &t, icon::USER_CIRCLE, on, if on { crate::i18n::tr("Hide User Profile") } else { crate::i18n::tr("Show User Profile") });
                                toggle_profile = r.clicked();
                            } else {
                                let (r, b) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                                super::paint_icon(ui.painter(), Rect::from_center_size(r.center(), vec2(20.0, 20.0)), icon::USER_CIRCLE, t.text_muted.gamma_multiply(0.5));
                                b.on_hover_text(crate::i18n::tr("Show User Profile (Unavailable)"));
                            }
                        }
                        // Discord: "Invite to Group DM", or in a DM "Add Friends to DM"
                        // (a new group with them); not with bots.
                        if with_people && (is_group || channel.recipients.first().is_some_and(|u| !u.bot)) {
                            let tip = if is_group { crate::i18n::tr("Invite to Group DM") } else { crate::i18n::tr("Add Friends to DM") };
                            open_invite = header_icon(ui, &t, icon::GROUP_PLUS, self.group_invite_open(ch), tip).clicked();
                        }
                        // (A forum has posts, not messages: nothing to pin.)
                        if !is_forum {
                            let r = header_icon(ui, &t, icon::PIN, self.pins.is_some(), crate::i18n::tr("Pinned Messages"));
                            // Where the pins popout hangs (also when a pin notice opens it).
                            ui.ctx().data_mut(|d| d.insert_temp(super::members::pins_button_id(), r.rect));
                            open_pins = r.clicked();
                        }
                        // DMs and group DMs: Discord's "Start Video Call" and "Start
                        // Voice Call" (joins the call; Discord rings the others). The
                        // camera is Windows-only in Patina so far.
                        if with_people {
                            let in_call = self.voice.as_ref().is_some_and(|v| v.channel == ch);
                            if cfg!(windows) {
                                let filming = in_call && self.camera.on.is_some();
                                start_video = header_icon(ui, &t, crate::camera::CAMERA, filming, crate::i18n::tr("Start Video Call")).clicked();
                            }
                            start_call = header_icon(ui, &t, icon::PHONE_CALL, in_call, if in_call { crate::i18n::tr("Show Call") } else { crate::i18n::tr("Start Voice Call") }).clicked();
                        }
                        // Discord's bell: mute the channel, or change its notifications
                        // (not in a server you only preview, where Discord has none).
                        if let Some(g) = channel.guild_id {
                            if !self.store.lurking.contains(&g) {
                                let kind = super::voice_menu::VoiceMenuKind::Notify(ch);
                                let muted = self.store.muted_channels.contains(&ch);
                                let r = header_icon(ui, &t, if muted { icon::BELL_SLASH } else { icon::BELL }, self.voice_menu_open(kind), crate::i18n::tr("Notification Settings"));
                                if r.clicked() {
                                    open_notify = Some(r.rect);
                                }
                            }
                            // (Right to left: Threads sits before the bell.)
                            if !channel_kind::is_thread(channel.kind) && !is_forum {
                                let r = header_icon(ui, &t, icon::THREADS, self.threads_popout.is_some(), crate::i18n::tr("Threads"));
                                if r.clicked() {
                                    open_threads = Some(r.rect.right_bottom() + vec2(0.0, 8.0));
                                }
                            }
                        }
                    });
                });
            });
        if let Some(rect) = open_notify {
            self.toggle_voice_menu(super::voice_menu::VoiceMenuKind::Notify(ch), rect);
        }
        if toggle_members {
            self.show_members = !self.show_members;
            if self.show_members {
                super::motion::start(ui.ctx(), super::members_slide());
            }
        }
        if toggle_group_members {
            self.show_group_members = !self.show_group_members;
            if self.show_group_members {
                super::motion::start(ui.ctx(), super::members_slide());
            }
        }
        if open_invite {
            if self.group_invite_open(ch) {
                self.group_invite = None;
            } else {
                self.open_group_invite(ch);
            }
        }
        if start_video {
            self.start_dm_video_call(ch);
        }
        if let Some(parent) = go_parent {
            self.select_channel(Some(parent));
            return;
        }
        if start_call {
            self.start_dm_call(ch);
        }
        if let Some(at) = open_threads {
            if self.threads_popout.take().is_none() {
                self.open_threads_popout(ch, at);
            }
        }
        if toggle_profile {
            self.show_dm_profile = !self.show_dm_profile;
        }
        if open_pins {
            if self.pins.as_ref().is_some_and(|p| p.0 == ch) {
                self.pins = None;
            } else {
                self.open_pins(ch);
            }
        }
        if let Some((bar, key_pick)) = search_bar {
            self.search_suggest_ui(ui.ctx(), bar, ch, search_id, key_pick);
        }
        if do_search {
            self.run_search(ch);
        }
        // Member list / DM profile: under the header, right of the chat and composer.
        self.chat_side_panel(ui);
        // A call in this DM: Discord's call area above the messages.
        if channel.guild_id.is_none() && self.dm_call_visible(ch) {
            let watching = self.voice.as_ref().is_some_and(|v| v.channel == ch) && self.watching.iter().any(|w| w.channel == ch);
            let height = if watching {
                let max_h = (ui.available_height() - 150.0).max(320.0);
                (ui.available_height() * 0.68).clamp(320.0, max_h)
            } else if self.dm_call_has_video(ch) {
                (ui.available_height() * 0.50).clamp(260.0, 380.0)
            } else {
                (ui.available_height() * 0.42).clamp(200.0, 300.0)
            };
            TopBottomPanel::top("dm_call_area")
                .show_separator_line(false)
                .exact_height(height)
                .frame(Frame::none().fill(Color32::BLACK))
                .show_inside(ui, |ui| self.dm_call_panel(ui, ch));
        }

        // Forum and media channels: their posts.
        if channel_kind::is_forum(channel.kind) {
            self.forum_ui(ui, &channel);
            return;
        }
        if !channel_kind::is_text(channel.kind) {
            CentralPanel::default().frame(Frame::none().fill(t.page(t.bg_primary))).show_inside(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    let what = if channel_kind::is_voice(channel.kind) { crate::i18n::tr("Voice channels aren't supported in Patina yet.") } else { crate::i18n::tr("This kind of channel isn't supported in Patina yet.") };
                    ui.label(RichText::new(what).size(16.0).color(t.text_muted));
                });
            });
            return;
        }

        self.ensure_loaded(ch);

        let system_dm = channel.kind == channel_kind::DM && channel.recipients.first().is_some_and(|u| u.system);
        if channel.is_message_request {
            // A message request: accept or decline before you can reply.
            let mut answer = None;
            TopBottomPanel::bottom("request_bar")
                .show_separator_line(false)
                .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 16.0, right: 16.0, top: 4.0, bottom: 16.0 }))
                .show_inside(ui, |ui| answer = request_bar(ui, &t));
            if let Some(accept) = answer {
                self.answer_request(ch, accept);
                return;
            }
        } else if system_dm {
            // Discord's official-notifications DM can't be replied to.
            let title = crate::i18n::tr("This chat is reserved for official Discord notifications.");
            let subtitle = crate::i18n::tr("Discord will never ask you for your password or account token.");
            if chat_blocker(ui, &t, "system_notice", Some(icon::SHIELD), title, Some(subtitle), crate::i18n::tr("Learn More")) {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://support.discord.com/hc/en-us/articles/360036118732"));
            }
        } else if !self.store.can_send(&channel) && self.followable(&channel) {
            // A server's announcement channel you can't post in: Discord's Follow.
            let title = crate::i18n::tr("Follow to get this channel's updates in your own server.");
            if chat_blocker(ui, &t, "follow_notice", None, title, None, crate::i18n::tr("Follow")) {
                self.open_follow(ch);
            }
        } else if !self.store.can_send(&channel) {
            // Discord's locked box instead of the composer.
            TopBottomPanel::bottom("no_permission")
                .show_separator_line(false)
                .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 16.0, right: 16.0, top: 2.0, bottom: 24.0 }))
                .show_inside(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
                    ui.painter().rect(rect, 8.0, t.input_bg, Stroke::new(1.0_f32, t.border_subtle));
                    let lurking = channel.guild_id.is_some_and(|g| self.store.lurking.contains(&g));
                    // (A locked forum post: Discord's own words for it.)
                    let locked_post = self.store.locked_out(&channel) && self.is_forum_post(&channel);
                    ui.painter().text(
                        pos2(rect.left() + 16.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        crate::i18n::tr(if lurking {
                            "You are in preview mode. Join this server to talk."
                        } else if locked_post {
                            "This post has been locked. Only moderators can send messages."
                        } else {
                            "You do not have permission to send messages in this channel."
                        }),
                        egui::FontId::proportional(15.0),
                        t.text_muted,
                    );
                });
        } else {
            TopBottomPanel::bottom("composer")
                .show_separator_line(false)
                // Discord: the box 8 px from the sides and the bottom.
                .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 8.0, right: 8.0, top: 2.0, bottom: 8.0 }))
                .show_inside(ui, |ui| {
                    super::gray_text(ui, true);
                    self.composer(ui, ch, &channel, &name);
                    super::gray_text(ui, false);
                });
        }

        CentralPanel::default().frame(Frame::none().fill(t.page(t.bg_primary))).show_inside(ui, |ui| {
            let mut actions = Vec::new();
            let mut editing = self.editing.take();
            super::gray_text(ui, true);
            self.message_list(ui, &channel, &name, &mut editing, &mut actions);
            super::gray_text(ui, false);
            self.editing = editing;
            for a in actions {
                self.apply_action(a);
            }
        });
    }

    /// Opens a thread as Discord does (web module 747926): with "Open threads
    /// in split view" on (its default), beside its channel, which opens
    /// first if it isn't the open one; with it off, in the chat's place.
    pub(crate) fn open_thread(&mut self, id: Id) {
        let Some(c) = self.store.channels.get(&id) else { return };
        self.current_guild = c.guild_id;
        let split = self.account_proto.bool(&[6, 3]).unwrap_or(true);
        match c.parent_id.filter(|p| split && self.store.channels.contains_key(p)) {
            Some(parent) => {
                self.select_channel(Some(parent));
                self.thread_panel = Some(id);
            }
            None => self.select_channel(Some(id)),
        }
    }

    /// The thread open beside the open channel, if any.
    pub(crate) fn split_thread(&self) -> Option<Id> {
        self.thread_panel.filter(|th| self.store.channels.get(th).is_some_and(|c| c.parent_id.is_some() && c.parent_id == self.current_channel))
    }

    /// The chat of a voice channel beside its call (Discord's chat bubble), or
    /// of a thread beside its channel: header with ×, the messages, and the
    /// message box. Returns true when it should close.
    pub(super) fn voice_chat_panel(&mut self, ui: &mut Ui, ch: Id) -> bool {
        let t = self.theme.clone();
        let Some(channel) = self.store.channels.get(&ch).cloned() else { return true };
        let name = self.store.label(&channel);
        let thread = channel_kind::is_thread(channel.kind);
        let mut close = false;
        ui.painter().rect_filled(ui.max_rect(), 0.0, t.bg_primary);
        TopBottomPanel::top("vc_chat_header")
            .exact_height(44.0)
            .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin::symmetric(14.0, 0.0)))
            .show_inside(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(if thread { icon::THREAD } else { icon::MESSAGE }).font(icon_font(16.0)).color(t.interactive_normal));
                    ui.add(Label::new(bold(&name).size(15.0).color(t.header_primary)).truncate());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.hovered() {
                            ui.painter().rect_filled(r, 6.0, t.bg_hover);
                        }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::CLOSE, icon_font(12.0), t.interactive_normal);
                        close = resp.on_hover_text(crate::i18n::tr(if thread { "Close Thread" } else { "Close Chat" })).clicked();
                    });
                });
            });
        self.ensure_loaded(ch);
        if self.store.can_send(&channel) {
            TopBottomPanel::bottom("vc_chat_composer")
                .show_separator_line(false)
                .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 10.0, right: 10.0, top: 2.0, bottom: 8.0 }))
                .show_inside(ui, |ui| {
                    super::gray_text(ui, true);
                    self.composer(ui, ch, &channel, &name);
                    super::gray_text(ui, false);
                });
        } else if self.store.locked_out(&channel) && self.is_forum_post(&channel) {
            // A locked forum post opened beside its forum: Discord's notice
            // in the message box's place.
            TopBottomPanel::bottom("vc_chat_locked")
                .show_separator_line(false)
                .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 10.0, right: 10.0, top: 2.0, bottom: 8.0 }))
                .show_inside(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
                    ui.painter().rect(rect, 8.0, t.input_bg, Stroke::new(1.0_f32, t.border_subtle));
                    let text = crate::i18n::tr("This post has been locked. Only moderators can send messages.");
                    let g = ui.painter().layout(text.to_string(), egui::FontId::proportional(15.0), t.text_muted, rect.width() - 32.0);
                    ui.painter().galley(pos2(rect.left() + 16.0, rect.center().y - g.size().y / 2.0), g, t.text_muted);
                });
        }
        CentralPanel::default().frame(Frame::none().fill(t.page(t.bg_primary))).show_inside(ui, |ui| {
            let mut actions = Vec::new();
            let mut editing = self.editing.take();
            super::gray_text(ui, true);
            self.message_list(ui, &channel, &name, &mut editing, &mut actions);
            super::gray_text(ui, false);
            self.editing = editing;
            for a in actions {
                self.apply_action(a);
            }
        });
        close
    }

    /// The MessageSelect plugin, before the chat is drawn: whether Ctrl/Cmd + Shift
    /// is picking messages, and Ctrl/Cmd + C / Esc on the picked ones.
    fn message_select_input(&mut self, ch: Id) {
        let Some(plugin) = self.plugins.enabled(plugins::plugins::message_select::ID) else {
            self.picking = false;
            self.picked_msgs.1.clear();
            return;
        };
        if self.picked_msgs.0 != ch {
            self.picked_msgs = (ch, Default::default());
        }
        self.picking = self.ctx.input(|i| i.modifiers.command && i.modifiers.shift && !i.modifiers.alt);
        if self.picked_msgs.1.is_empty() {
            return;
        }
        // Taken out of the input, so a text selection or the message box
        // doesn't copy over Patina's.
        let (copy, clear) = self.ctx.input_mut(|i| {
            let before = i.events.len();
            i.events.retain(|e| !matches!(e, egui::Event::Copy));
            (i.events.len() != before, i.key_pressed(Key::Escape))
        });
        if copy {
            let picked: Vec<(String, String)> = self
                .store
                .messages
                .get(&ch)
                .map(|cm| {
                    cm.list
                        .iter()
                        .filter(|m| self.picked_msgs.1.contains(&m.id))
                        .map(|m| {
                            let mut text = if m.content.is_empty() { system_text(m, &self.author_name(m)).unwrap_or_default() } else { m.content.clone() };
                            for a in &m.attachments {
                                if !text.is_empty() {
                                    text.push('\n');
                                }
                                text.push_str(&a.url);
                            }
                            (self.author_name(m), text)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let n = picked.len();
            self.ctx.copy_text(plugins::plugins::message_select::format(&plugin.settings, picked.iter().map(|(a, t)| (a.as_str(), t.as_str()))));
            self.toast(if n == 1 { crate::i18n::tr("Copied 1 message").to_string() } else { crate::i18n::trf("Copied {n} messages", &[("n", &n)]) }, false);
        }
        if copy || clear {
            self.picked_msgs.1.clear();
        }
    }

    pub(super) fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::OpenContext { channel, msg, pos } => {
                super::claim_menu_media(&self.ctx);
                self.context_menu = Some(ContextMenu { channel, msg, pos, opened_frame: self.ctx.cumulative_pass_nr() })
            }
            UiAction::Reveal(id, k) => {
                self.revealed.insert((id, k));
                if self.ctx.input(|i| i.modifiers.command) && self.plugins.enabled(plugins::plugins::reveal_all_spoilers::ID).is_some() {
                    self.reveal_all_spoilers(id, self.ctx.input(|i| i.modifiers.shift));
                }
            }
            UiAction::LoadOlder(ch) => self.load_older(ch),
            UiAction::PickMessage { channel, msg } => {
                if self.picked_msgs.0 != channel {
                    self.picked_msgs = (channel, Default::default());
                }
                if !self.picked_msgs.1.remove(&msg) {
                    self.picked_msgs.1.insert(msg);
                }
            }
            UiAction::Relationship { user, add } => self.relationship(user, add, "DM Channel"),
            UiAction::Block(user) => {
                self.own_removals.insert(user);
                self.api("block-user", reqwest::Method::PUT, format!("/users/@me/relationships/{user}"), Some(serde_json::json!({ "type": 2 })));
            }
            UiAction::Retry(ch) => self.retry_load(ch),
            UiAction::SaveEdit => self.save_edit(),
            UiAction::EditAddFiles => self.add_edit_files(),
            UiAction::LoadNewer(ch) => self.load_newer(ch),
            UiAction::JumpToPresent(ch) => {
                self.back_to_present(ch);
                self.scroll_to_present(ch);
            }
            UiAction::CancelEdit => self.editing = None,
            UiAction::JumpTo { channel, msg } => self.jump_to_message(channel, msg, 0),
            UiAction::Mention { channel, user } => self.insert_mention(channel, user),
            UiAction::Delete { channel, msg } => self.delete_message(channel, msg),
            UiAction::OpenMessage { channel, msg } if self.current_channel == Some(channel) => self.jump_to_message(channel, msg, 0),
            UiAction::OpenMessage { channel, msg } => self.jump_to(channel, msg),
            UiAction::OpenPins(ch) => self.open_pins(ch),
            UiAction::FetchReply { channel, msg } => {
                use plugins::plugins::valid_reply;
                if !self.store.lurking_in(channel) {
                    self.api_get_once(&valid_reply::tag(msg), valid_reply::path(channel, msg));
                }
            }
            UiAction::Wave(ch) => {
                let tag = format!("greet:{ch}");
                if self.dev_wave.is_some() {
                    self.toast(crate::i18n::tr("Wave (test): nothing sent."), false);
                } else if !self.api_pending.contains(&tag) {
                    self.api(&tag, reqwest::Method::POST, format!("/channels/{ch}/greet"), Some(serde_json::json!({ "sticker_ids": [WAVE_STICKER.to_string()] })));
                }
            }
            UiAction::WaveWith { channel, sticker } => {
                let as_message = self.plugins.enabled(plugins::plugins::greet_sticker_picker::ID).is_some_and(|e| plugins::plugins::greet_sticker_picker::as_message(&e.settings));
                let tag = format!("greet:{channel}");
                if self.dev_wave.is_some() {
                    self.toast(crate::i18n::tr("Wave (test): nothing sent."), false);
                } else if as_message {
                    self.post_sticker(channel, sticker);
                } else if !self.api_pending.contains(&tag) {
                    self.api(&tag, reqwest::Method::POST, format!("/channels/{channel}/greet"), Some(serde_json::json!({ "sticker_ids": [sticker.to_string()] })));
                }
            }
            UiAction::LoadStickerPacks => self.api_get_once("sticker-packs", "/sticker-packs"),
            UiAction::FollowPost { post, on } => {
                self.backend.send(crate::backend::Command::ForumPost { post, kind: crate::backend::ForumPostKind::Followed(on) });
            }
            UiAction::CopyPostLink(post) => self.copy_post_link(post),
            UiAction::Publish { channel, msg } => self.ask_publish(channel, msg),
            UiAction::FetchInvite(code) => self.api_get_once(&super::invite_card::tag(&code), super::invite_card::path(&code)),
            UiAction::JoinInvite { guild, .. } if self.store.guilds.contains_key(&guild) => self.select_guild(Some(guild)),
            UiAction::JoinInvite { code, .. } => {
                let request = crate::features::AddServerRequest::Join { input: format!("https://discord.gg/{code}"), code, session: self.gateway_session.clone() };
                self.backend.send(crate::backend::Command::AddServer { request, captcha: None });
            }
            UiAction::JumpToNew(ch) => {
                let Some(n) = self.new_since.filter(|n| n.channel == ch) else { return };
                self.new_since = Some(crate::app::NewSince { bar: false, ..n });
                let me = self.store.me_id();
                // The first message you missed; if that's older than what's
                // loaded, the last one you read (older pages load until it is).
                let first = self.store.messages.get(&ch).and_then(|cm| {
                    let more = cm.has_more && cm.list.first().is_some_and(|m| m.id > n.last_read);
                    (!more).then(|| cm.list.iter().find(|m| m.id > n.last_read && Some(m.author.id) != me).map(|m| m.id)).flatten()
                });
                self.jump_to_message(ch, first.unwrap_or(n.last_read), 0);
            }
            UiAction::MarkRead(ch) => self.mark_channel_read(ch),
            UiAction::MarkUnreadFrom { channel, msg } => self.mark_unread(channel, msg),
            UiAction::HideNewBar(ch) => {
                if let Some(n) = self.new_since.as_mut().filter(|n| n.channel == ch) {
                    n.bar = false;
                }
            }
            UiAction::OpenThread(id) => {
                if self.store.channels.contains_key(&id) {
                    self.open_thread(id);
                } else {
                    self.api("open-thread", reqwest::Method::GET, format!("/channels/{id}"), None);
                }
            }
            UiAction::SelectChannel(ch) => {
                if let Some(c) = self.store.channels.get(&ch) {
                    self.current_guild = c.guild_id;
                    self.select_channel(Some(ch));
                }
            }
            UiAction::React { channel, msg, emoji, burst } => {
                let name = emoji.name.clone().filter(|_| emoji.id.is_none());
                if self.toggle_reaction(channel, msg, emoji, burst) {
                    if let Some(name) = name {
                        self.use_emoji(&name);
                    }
                }
            }
            UiAction::Reply { channel, msg } => self.start_reply(channel, msg),
            UiAction::StartEdit { channel, msg } => self.start_edit(channel, msg),
            UiAction::Forward { channel, msg } => self.start_forward(channel, msg),
            UiAction::AudioToggle(url) => self.audio_toggle(&url),
            UiAction::AudioSeek(url, f) => self.audio.seek(&url, f),
            UiAction::AudioFrom(url, f) => {
                self.audio.start_at = Some((url.clone(), f));
                self.audio_toggle(&url);
            }
            UiAction::AudioMute => self.audio.toggle_mute(),
            UiAction::VideoToggle(url) => match self.video_player.as_mut().filter(|p| p.url == url) {
                Some(p) => p.toggle(),
                None => {
                    // One thing plays at a time, like Discord.
                    if let Some(v) = &mut self.embed_view {
                        v.stop();
                    }
                    self.video_channel = self.current_channel;
                    self.video_player = Some(crate::video_player::VideoPlayer::start(&self.ctx, url, false));
                }
            },
            UiAction::VideoSeek(url, f) => {
                if let Some(p) = self.video_player.as_mut().filter(|p| p.url == url) {
                    p.seek(f);
                }
            }
            UiAction::VideoMute => {
                if let Some(p) = &mut self.video_player {
                    p.toggle_mute();
                }
            }
            UiAction::VideoFullscreen => {
                if let Some(p) = &mut self.video_player {
                    p.fullscreen = !p.fullscreen;
                }
            }
            UiAction::VideoPip => {
                if let Some(p) = &mut self.video_player {
                    p.pip = !p.pip;
                    p.fullscreen = false;
                }
            }
            UiAction::PlayEmbed { key, channel, src, bg } => {
                // (The webview is kept: the new player loads in it.)
                if let Some(v) = &mut self.embed_view {
                    v.stop();
                }
                self.video_player = None;
                self.embed_request = Some(crate::app::EmbedRequest { key, channel, src, bg, at: std::time::Instant::now() });
            }
            UiAction::SuppressEmbeds { channel, msg } => {
                // Discord asks first (unless Shift is held): here, a second click.
                let armed = self.suppress_armed.is_some_and(|(id, at)| id == msg && at.elapsed().as_secs() < 5);
                if armed || self.ctx.input(|i| i.modifiers.shift) {
                    self.suppress_armed = None;
                    let flags = self.store.messages.get(&channel).and_then(|l| l.list.iter().find(|m| m.id == msg)).map_or(0, |m| m.flags);
                    self.api("suppress_embeds", reqwest::Method::PATCH, format!("/channels/{channel}/messages/{msg}"), Some(serde_json::json!({ "flags": flags | 4 })));
                } else {
                    self.suppress_armed = Some((msg, std::time::Instant::now()));
                    self.toast(crate::i18n::tr("Click ✕ again to remove all embeds from this message for everyone."), false);
                }
            }
            UiAction::OpenReactions { channel, msg, emoji } => self.open_reactions(channel, msg, Some(&emoji)),
            UiAction::FetchReactors { channel, msg, emoji, count, burst, hovered } => {
                // (Discord web doesn't ask who reacted in a server you only preview.)
                if self.store.lurking_in(channel) {
                    return;
                }
                let tag = reactors_tag(msg, &emoji, count, burst);
                // WhoReacted's lookups for the reactions on screen go out a
                // couple at a time, not all at once: a channel full of
                // reactions asked 40 at once and Discord answered 429. The
                // rest are asked again on later frames as these come back.
                if !hovered && !self.api_pending.contains(&tag) && self.api_pending.iter().filter(|t| t.starts_with("rx:")).count() >= REACTOR_LOOKUPS_AT_ONCE {
                    return;
                }
                let name = emoji.name.clone().unwrap_or_default();
                let spec = match emoji.id {
                    Some(id) => format!("{name}:{id}"),
                    None => name,
                };
                let spec: String = url::form_urlencoded::byte_serialize(spec.as_bytes()).collect();
                self.api_get_once(&tag, format!("/channels/{channel}/messages/{msg}/reactions/{spec}?limit=3&type={}", u8::from(burst)));
                // (WhoReacted lists who used the normal reaction.)
                if !burst && self.plugins.enabled(who_reacted::ID).is_some() {
                    self.want_reactors(&tag, msg, &emoji, count);
                }
            }
            UiAction::UseCommand(name) => {
                if let Some(ch) = self.current_channel {
                    self.drafts.insert(ch, format!("/{name}"));
                    self.compose.focus_composer = true;
                }
            }
            UiAction::OpenUrl(url) => super::leaving::open_link(&self.ctx, &url),
            UiAction::PollVote { channel, msg, answers } => self.vote_poll(channel, msg, answers),
            UiAction::AutoMod { guild, clear_raid: true } => {
                self.api("automod_clear_raid", reqwest::Method::POST, format!("/guilds/{guild}/auto-moderation/clear-mention-raid"), None);
                self.toast(crate::i18n::tr("Removing the restrictions…"), false);
            }
            UiAction::AutoMod { guild, clear_raid: false } => self.open_server_settings(guild),
            UiAction::Interact { channel, msg, component_type, custom_id, values } => self.start_interaction(channel, msg, component_type, custom_id, values),
            UiAction::ToggleSelect { msg, custom_id } => {
                let key = Some((msg, custom_id));
                self.open_select = if self.open_select == key { None } else { key };
            }
            UiAction::Dismiss { channel, msg } => {
                if self.message_preview.as_ref().is_some_and(|p| p.id == msg) {
                    self.message_preview = None;
                } else {
                    self.store.remove_message(channel, msg);
                }
            }
            UiAction::OpenPicker { channel, msg, pos } => self.open_emoji_picker(PickerTarget::React { channel, msg }, pos),
            UiAction::MemberMenu { guild, user, pos } => self.open_member_menu(guild, *user, pos),
            UiAction::OpenProfile { user, guild, pos } => {
                // Clicking the same person again closes it, like Discord.
                if self.profile.as_ref().is_some_and(|p| p.user.id == user.id) {
                    self.profile = None;
                } else {
                    self.open_profile(*user, guild, pos);
                }
            }
            UiAction::View(v) => self.viewer = Some(v),
            UiAction::OpenTag { guild, pos } => self.open_tag_popout(guild, pos),
            UiAction::OpenSticker { sticker, channel, message, anchor } => self.open_sticker_popout(sticker, channel, message, anchor),
        }
    }

    // ---- message list ---------------------------------------------------

    /// The start of a DM, as Discord shows it: avatar, name, username, "This is the
    /// beginning…", then mutual servers and Add Friend / Block.
    fn dm_welcome(&self, ui: &mut Ui, channel: &Channel, name: &str, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let user = channel.recipients.first();
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let (rect, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                paint_avatar(ui, rect, user.map(|u| u.avatar_or_default(160)), name);
                ui.add_space(8.0);
                ui.label(bold(name).size(32.0).color(t.header_primary));
                if let Some(u) = user {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&u.username).font(crate::style::medium(24.0)).color(t.header_primary));
                }
                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new(crate::i18n::tr("This is the beginning of your direct message history with ")).size(text_px()).color(t.header_primary));
                    ui.label(bold(name).size(text_px()).color(t.header_primary));
                    ui.label(RichText::new(".").size(text_px()).color(t.header_primary));
                });
                let Some(u) = user.filter(|u| !u.system) else { return };
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().button_padding = vec2(12.0, 4.0);
                    // Mutual servers: up to three icons and the count, or "No servers in
                    // common", then Discord's divider dot (4 px, --border-strong, 4 px
                    // either side of it).
                    self.profiles_wanted.borrow_mut().push((u.id, None));
                    let profile = self.profiles.get(&(u.id, None)).and_then(|r| r.as_ref().ok());
                    let mutual = profile.map(|p| p.mutual_guilds.clone()).unwrap_or_default();
                    let divider = |ui: &mut Ui| {
                        let (d, _) = ui.allocate_exact_size(vec2(12.0, 32.0), Sense::hover());
                        ui.painter().circle_filled(d.center(), 2.0, crate::style::rgba(151, 151, 159, 112));
                    };
                    if mutual.is_empty() && profile.is_some() {
                        let g = ui.painter().layout_no_wrap(crate::i18n::tr("No servers in common").into(), FontId::proportional(14.0), t.text_normal);
                        let (r, _) = ui.allocate_exact_size(vec2(g.size().x, 32.0), Sense::hover());
                        ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, t.text_normal);
                        divider(ui);
                    }
                    if !mutual.is_empty() {
                        let icons: Vec<(Option<String>, String)> =
                            mutual.iter().filter_map(|m| self.store.guilds.get(&m.id)).take(3).map(|g| (g.guild.icon_url(64), g.guild.name.clone())).collect();
                        let label = if mutual.len() == 1 { crate::i18n::tr("1 Mutual Server").to_string() } else { crate::i18n::trf("{n} Mutual Servers", &[("n", &mutual.len())]) };
                        let galley = ui.painter().layout_no_wrap(label, FontId::proportional(14.0), t.header_secondary);
                        let icons_w = if icons.is_empty() { 0.0 } else { 24.0 + (icons.len() - 1) as f32 * 18.0 + 6.0 };
                        let (r, resp) = ui.allocate_exact_size(vec2(icons_w + galley.size().x, 32.0), Sense::click());
                        for (i, (url, guild)) in icons.iter().enumerate() {
                            let a = Rect::from_min_size(pos2(r.left() + i as f32 * 18.0, r.center().y - 12.0), vec2(24.0, 24.0));
                            paint_avatar(ui, a, url.clone(), guild);
                        }
                        let pos = pos2(r.left() + icons_w, r.center().y - galley.size().y / 2.0);
                        let text = Rect::from_min_size(pos, galley.size());
                        ui.painter().galley(pos, galley, t.header_secondary);
                        if resp.hovered() {
                            ui.painter().hline(text.x_range(), text.bottom() - 1.0, Stroke::new(1.0_f32, t.header_secondary));
                        }
                        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            actions.push(UiAction::OpenProfile { user: Box::new(u.clone()), guild: None, pos: r.right_top() });
                        }
                        divider(ui);
                    }
                    // Friendship: 1 friend, 2 blocked, 3 incoming request, 4 outgoing.
                    let relation = self.store.relationships.get(&u.id).map(|r| r.kind);
                    let small = |label: &str, fill: Color32| Button::new(RichText::new(crate::i18n::tr(label)).font(crate::style::medium(14.0)).color(Color32::WHITE)).fill(fill).rounding(8.0).min_size(vec2(0.0, 32.0));
                    let brand = t.accent;
                    let grey = crate::style::rgba(151, 151, 159, 31);
                    match relation {
                        Some(1) => {
                            if ui.add(small("Remove Friend", grey)).clicked() {
                                actions.push(UiAction::Relationship { user: u.id, add: false });
                            }
                        }
                        Some(2) => {}
                        Some(3) => {
                            if ui.add(small("Accept", brand)).clicked() {
                                actions.push(UiAction::Relationship { user: u.id, add: true });
                            }
                        }
                        Some(4) => {
                            ui.add_enabled(false, small("Friend Request Sent", brand));
                        }
                        _ => {
                            if ui.add(small("Add Friend", brand)).clicked() {
                                actions.push(UiAction::Relationship { user: u.id, add: true });
                            }
                        }
                    }
                    if relation == Some(2) {
                        if ui.add(small("Unblock", grey)).clicked() {
                            actions.push(UiAction::Relationship { user: u.id, add: false });
                        }
                    } else {
                        // Blocking asks twice (Discord asks in a dialog).
                        let sure_id = egui::Id::new(("dm_block_sure", u.id.0));
                        let now = ui.input(|i| i.time);
                        let sure = ui.data(|d| d.get_temp::<f64>(sure_id)).is_some_and(|at| now - at < 4.0);
                        if ui.add(small(if sure { "Click again to block" } else { "Block" }, if sure { t.danger } else { grey })).clicked() {
                            if sure {
                                ui.data_mut(|d| d.remove::<f64>(sure_id));
                                actions.push(UiAction::Block(u.id));
                            } else {
                                ui.data_mut(|d| d.insert_temp(sure_id, now));
                            }
                        }
                    }
                });
            });
        });
        ui.add_space(12.0);
    }

    /// Whether a DM gets Discord's "Wave to …" under its messages, and in which
    /// form (`true`: the small pill, once they've written something). Discord's
    /// rule: a one-to-one DM (no bots, not Discord's system account, not a
    /// message request, not someone you blocked) whose history is short (all of
    /// it loaded and under 25 messages, or flagged as only system messages)
    /// and where you haven't written anything yet besides accepting the request.
    fn wave_state(&self, channel: &Channel, cm: &crate::store::ChannelMessages) -> Option<bool> {
        if let Some((_, compact)) = self.dev_wave.filter(|w| w.0 == channel.id) {
            return Some(compact);
        }
        if channel.kind != channel_kind::DM || channel.is_message_request || !cm.loaded {
            return None;
        }
        let other = channel.recipients.first()?;
        if other.system || channel.recipients.iter().any(|u| u.bot) || self.store.relationships.get(&other.id).is_some_and(|r| r.kind == 2) {
            return None;
        }
        let short = channel.flags & HAS_ONLY_SYSTEM_MESSAGES != 0 || (!cm.has_more && cm.list.len() < 25);
        let me = self.store.me_id()?;
        if !short || cm.list.iter().any(|m| m.author.id == me && m.kind != FRIEND_REQUEST_ACCEPTED) {
            return None;
        }
        Some(cm.list.iter().any(|m| m.author.id != me && !m.meta.pending && !m.meta.failed && !is_system(m)))
    }

    /// Discord's "👋 Wave" on a DM's row in the list (in place of its ✕): a
    /// DM under 21 days old with a friend you don't ignore, holding nothing
    /// yet (or only the accepted friend request), and nothing written by you.
    pub(super) fn dm_row_wave(&self, c: &Channel) -> bool {
        if self.dev_wave.is_some_and(|w| w.0 == c.id) {
            return true;
        }
        if c.kind != channel_kind::DM {
            return false;
        }
        let Some(other) = c.recipients.first() else { return false };
        if other.system || c.recipients.iter().any(|u| u.bot) || !self.store.relationships.get(&other.id).is_some_and(|r| r.kind == 1 && !r.user_ignored) {
            return false;
        }
        let now = chrono::Utc::now().timestamp_millis().max(0) as u64;
        if now.saturating_sub(c.id.timestamp_ms()) > 21 * 24 * 3_600_000 {
            return false;
        }
        let msgs = self.store.messages.get(&c.id).map(|cm| cm.list.as_slice()).unwrap_or(&[]);
        let quiet = c.flags & HAS_ONLY_SYSTEM_MESSAGES != 0 || c.last_message_id.is_none() || (msgs.len() == 1 && msgs[0].kind == FRIEND_REQUEST_ACCEPTED);
        let me = self.store.me_id();
        quiet && !msgs.iter().any(|m| Some(m.author.id) == me && m.kind != FRIEND_REQUEST_ACCEPTED)
    }

    /// Discord's "Wave to …" (measured 2026-11-23). Before they've written:
    /// a 232 px column 20 px in, the 160 px wave sticker, 24 px, then a 40 px
    /// brand button across it. After: a pill 16 px in (12 px padding, a 24 px
    /// sticker, the 16 px medium label 8 px either side) on --background-base-lowest,
    /// --background-mod-normal when hovered. Both 20 px under the last message.
    fn wave_prompt(&self, ui: &mut Ui, channel: &Channel, compact: bool, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let ch = channel.id;
        let tag = format!("greet:{ch}");
        let busy = self.api_pending.contains(&tag);
        let error = self.api_results.get(&tag).and_then(|r| r.as_ref().err());
        let name = if channel.recipients.is_empty() { crate::i18n::tr("your mate").to_string() } else { self.store.label(channel) };
        let label = crate::i18n::trf("Wave to {name}", &[("name", &name)]);
        let font = crate::style::medium(16.0);
        // Discord's "Play sticker animations": 0 always, 1 on hover, 2 never.
        let sticker_anim = super::sticker_animation();
        ui.add_space(20.0);
        let left = ui.max_rect().left();
        let (clicked, wave) = if compact {
            let g = ui.painter().layout_no_wrap(label, font, t.header_primary);
            let w = 12.0 + 24.0 + 8.0 + g.size().x + 8.0 + 12.0;
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            let pill = Rect::from_min_size(pos2(left + 16.0, row.top()), vec2(w, 48.0));
            let resp = ui.interact(pill, egui::Id::new(("wave_pill", ch.0)), Sense::click());
            let resp = if busy { resp } else { resp.on_hover_cursor(CursorIcon::PointingHand) };
            ui.painter().rect_filled(pill, 24.0, if resp.hovered() && !busy { t.bg_selected } else { t.bg_tertiary });
            let s = Rect::from_min_size(pos2(pill.left() + 12.0, pill.top() + 12.0), vec2(24.0, 24.0));
            super::expression::paint_sticker(ui, s, WAVE_STICKER, 3, sticker_anim == 0 || (sticker_anim == 1 && resp.hovered()), None);
            ui.painter().galley(pos2(s.right() + 8.0, pill.center().y - g.size().y / 2.0), g, t.header_primary);
            (resp.clicked(), resp)
        } else {
            let (col, _) = ui.allocate_exact_size(vec2(ui.available_width(), 160.0 + 24.0 + 40.0), Sense::hover());
            let x0 = left + 20.0;
            let s = Rect::from_min_size(pos2(x0 + (232.0 - 160.0) / 2.0, col.top()), vec2(160.0, 160.0));
            let b = Rect::from_min_size(pos2(x0, s.bottom() + 24.0), vec2(232.0, 40.0));
            let resp = ui.interact(b, egui::Id::new(("wave_button", ch.0)), Sense::click());
            let resp = if busy { resp } else { resp.on_hover_cursor(CursorIcon::PointingHand) };
            let sticker_hover = ui.rect_contains_pointer(s);
            super::expression::paint_sticker(ui, s, WAVE_STICKER, 3, sticker_anim == 0 || (sticker_anim == 1 && sticker_hover), None);
            let fill = if busy { t.accent.gamma_multiply(0.5) } else if resp.hovered() { t.accent_hover() } else { t.accent };
            ui.painter().rect(b, 8.0, fill, Stroke::new(1.0_f32, crate::style::rgba(255, 255, 255, 20)));
            ui.painter().text(b.center(), Align2::CENTER_CENTER, label, font, Color32::WHITE);
            (resp.clicked(), resp)
        };
        if let Some(e) = error {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(if compact { 16.0 } else { 20.0 });
                ui.label(RichText::new(e).size(14.0).color(t.danger));
            });
        }
        // (The pill has no margin under it; the big one has 20 px.)
        if !compact {
            ui.add_space(20.0);
        }
        if clicked && !busy {
            actions.push(UiAction::Wave(ch));
        }
        // GreetStickerPicker: a right-click picks any of Discord's greet stickers.
        if self.plugins.enabled(plugins::plugins::greet_sticker_picker::ID).is_some() && !busy {
            wave.context_menu(|ui| {
                ui.set_min_width(200.0);
                match self.api_result("sticker-packs") {
                    None => {
                        actions.push(UiAction::LoadStickerPacks);
                        ui.label(RichText::new(crate::i18n::tr("Loading…")).color(t.text_muted));
                    }
                    Some(Err(e)) => drop(ui.label(RichText::new(e).color(t.danger))),
                    Some(Ok(packs)) => {
                        for (id, name, format) in plugins::plugins::greet_sticker_picker::stickers(packs) {
                            let r = ui.horizontal(|ui| {
                                let (s, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                                super::expression::paint_sticker(ui, s, Id(id), format, sticker_anim == 0, None);
                                ui.add(egui::Button::new(name).frame(false))
                            });
                            if r.inner.clicked() {
                                actions.push(UiAction::WaveWith { channel: ch, sticker: Id(id) });
                                ui.close_menu();
                            }
                        }
                    }
                }
            });
        }
    }

    /// Discord's "OP" tag after the name of a forum post's owner, on each
    /// of their messages in the post.
    fn op_badge(&self, ui: &mut Ui, m: &Message) {
        let Some(post) = self.store.channels.get(&m.channel_id) else { return };
        if post.owner_id != Some(m.author.id) || !self.is_forum_post(post) {
            return;
        }
        Frame::none()
            .fill(self.theme.accent)
            .rounding(4.0)
            .inner_margin(Margin::symmetric(4.0, 1.0))
            .show(ui, |ui| ui.label(bold(crate::i18n::tr("OP")).size(10.0).color(Color32::WHITE)))
            .response
            .on_hover_text(crate::i18n::tr("Original Poster"));
    }

    /// Whether `channel` is a post in a forum (or media) channel.
    pub(super) fn is_forum_post(&self, channel: &Channel) -> bool {
        channel_kind::is_thread(channel.kind) && channel.parent_id.and_then(|p| self.store.channels.get(&p)).is_some_and(|p| channel_kind::is_forum(p.kind))
    }

    fn welcome_header(&self, ui: &mut Ui, channel: &Channel, name: &str) {
        let t = &self.theme;
        ui.add_space(24.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let (title, subtitle) = match channel.kind {
                    channel_kind::DM => {
                        let user = channel.recipients.first();
                        let (rect, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                        paint_avatar(ui, rect, user.map(|u| u.avatar_or_default(160)), name);
                        let username = user.map(|u| u.username.clone()).unwrap_or_default();
                        (
                            name.to_string(),
                            format!("{username}\n{}", crate::i18n::trf("This is the beginning of your direct message history with {name}.", &[("name", &name)])),
                        )
                    }
                    channel_kind::GROUP_DM => {
                        let (rect, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                        paint_avatar(ui, rect, Some(super::group_dm_icon(ui.ctx(), channel, 160)), name);
                        (name.to_string(), crate::i18n::trf("Welcome to the beginning of the {name} group.", &[("name", &name)]))
                    }
                    // A forum post: Discord's speech bubble and the post's
                    // title, only its tags under it (the first message follows).
                    k if channel_kind::is_thread(k) && self.is_forum_post(channel) => {
                        let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon::MESSAGE, crate::style::icon_font(40.0), t.interactive_normal);
                        (name.to_string(), String::new())
                    }
                    // Any other thread: its name and who started it.
                    k if channel_kind::is_thread(k) => {
                        let (rect, _) = ui.allocate_exact_size(vec2(68.0, 68.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 34.0, t.input_bg);
                        super::paint_icon(ui.painter(), Rect::from_center_size(rect.center(), vec2(42.0, 42.0)), icon::THREAD, t.header_primary);
                        let starter = channel.owner_id.and_then(|u| {
                            let nick = channel.guild_id.and_then(|g| self.store.members.get(&(g, u))).and_then(|m| m.nick.clone());
                            nick.or_else(|| self.store.users.get(&u).map(|u| u.display_name().to_string()))
                        });
                        let subtitle = starter.map(|who| crate::i18n::trf("Started by {name}", &[("name", &who)])).unwrap_or_default();
                        (name.to_string(), subtitle)
                    }
                    _ => {
                        let (rect, _) = ui.allocate_exact_size(vec2(68.0, 68.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 34.0, t.input_bg);
                        super::paint_icon(ui.painter(), Rect::from_center_size(rect.center(), vec2(42.0, 42.0)), icon::HASH, t.header_primary);
                        (crate::i18n::trf("Welcome to #{name}!", &[("name", &name)]), crate::i18n::trf("This is the start of the #{name} channel.", &[("name", &name)]))
                    }
                };
                ui.label(bold(title).size(32.0).color(t.header_primary));
                if !subtitle.is_empty() {
                    ui.label(RichText::new(subtitle).size(text_px()).color(t.header_secondary));
                }
                // A forum post's tags under its title, as Discord shows them.
                if let Some(forum) = channel.parent_id.and_then(|p| self.store.channels.get(&p)).filter(|_| self.is_forum_post(channel)) {
                    super::forum::post_tags(ui, t, forum, channel);
                }
            });
        });
        // (No rule under it: the first message's date divider follows, as in
        // Discord, and a rule here doubled it.)
        ui.add_space(20.0);
    }

    pub(super) fn message_list(
        &self,
        ui: &mut Ui,
        channel: &Channel,
        name: &str,
        editing: &mut Option<EditState>,
        actions: &mut Vec<UiAction>,
    ) {
        let ch = channel.id;
        let t = &self.theme;
        // The chat keeps Discord's corners under every UI theme.
        super::ui_theme::keep_as_is(ui);
        let Some(cm) = self.store.messages.get(&ch) else { return };
        // Last frame's toolbar position; the hovered row re-registers it below.
        let prev_toolbar = self.hover_toolbar.take();
        // Heights of message rows from earlier frames, so rows far outside
        // the view are skipped (just their space reserved) instead of being
        // laid out and re-parsed every frame.
        let heights_id = egui::Id::new(("message_heights", ch.0));
        let me = self.store.me_id();
        let list_rect = ui.max_rect();
        // Messages you missed: the first gets the red NEW line (as does a
        // "Mark Unread" spot), and the blue bar counts them.
        let new_since = self.new_since.filter(|n| n.channel == ch);
        // The NoBlockedMessages plugin: messages from people you've blocked
        // (and, if set, ignored) aren't shown, and don't count as missed.
        let hide = self.plugins.enabled("NoBlockedMessages").map(|e| e.settings.bool("alsoHideIgnored"));
        let relationships = &self.store.relationships;
        let hidden = |m: &Message| hide.is_some_and(|ignored_too| relationships.get(&m.author.id).is_some_and(|r| r.kind == 2 || (ignored_too && r.user_ignored)));
        let first_new = new_since.and_then(|n| cm.list.iter().find(|m| m.id > n.last_read && Some(m.author.id) != me && !hidden(m)).map(|m| m.id));
        // Without it, Discord's way: each run of them folds into one "N
        // blocked messages" row until it's opened (see `blocked`).
        let blocked_runs = if hide.is_none() { super::blocked::blocked_runs(&cm.list, |m| relationships.get(&m.author.id).is_some_and(|r| r.kind == 2)) } else { HashMap::new() };
        let anchor_id = egui::Id::new(("message_anchor", ch.0));
        // A jump (reply, new-messages bar) or putting the chat back where you
        // were: egui's stick-to-bottom would undo the scroll, so it's off for
        // those frames.
        let jump_pending = ui.data(|d| d.get_temp::<(Id, f64, bool)>(jump_id(ch))).is_some_and(|j| !j.2);
        let restoring = self.scroll_restore.get().filter(|r| r.0 == ch);
        if jump_pending && restoring.is_some() {
            self.scroll_restore.set(None);
        }
        let restoring = restoring.filter(|_| !jump_pending);
        // Put back only once the live messages (not the cached copy shown
        // while connecting) include that message; until then the chat stays
        // at the bottom.
        let restore_ready = restoring.is_some_and(|r| !cm.from_cache && cm.list.binary_search_by_key(&r.1, |m| m.id).is_ok());
        // Discord's chat scrollbar: a 16 px gutter holding an 8 px rounded track
        // (faint, only over a client theme) and a thumb that shows while the
        // pointer is over the chat. The style is put back for the messages.
        let list_style = ui.style().clone();
        {
            let hovered = ui.rect_contains_pointer(ui.max_rect());
            let thumb = t.scrollbar_thumb();
            let style = ui.style_mut();
            style.spacing.scroll = egui::style::ScrollStyle { bar_width: 8.0, handle_min_length: 40.0, bar_inner_margin: 4.0, bar_outer_margin: 4.0, ..egui::style::ScrollStyle::solid() };
            style.visuals.extreme_bg_color = if t.layered() { crate::style::overlay(0.08) } else { Color32::TRANSPARENT };
            for w in [&mut style.visuals.widgets.inactive, &mut style.visuals.widgets.hovered, &mut style.visuals.widgets.active] {
                w.rounding = Rounding::same(4.0);
                w.bg_fill = thumb;
            }
            if !hovered {
                style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
            }
        }
        // Discord's stand-ins for the history above (see chat_placeholder),
        // made once per channel for this window and text size.
        let font = text_px();
        let spacing = f32::from_bits(super::GROUP_SPACING.load(std::sync::atomic::Ordering::Relaxed));
        let window_h = ui.ctx().screen_rect().height();
        let placeholder_id = egui::Id::new(("history_placeholder", ch.0));
        let placeholder = match ui.data(|d| d.get_temp::<std::sync::Arc<Placeholder>>(placeholder_id)) {
            Some(p) if p.fits(font, spacing) => p,
            _ => {
                let p = std::sync::Arc::new(Placeholder::generate(ch.0, window_h, font, spacing));
                ui.data_mut(|d| d.insert_temp(placeholder_id, p.clone()));
                p
            }
        };
        let shine = (!super::REDUCED_MOTION.load(std::sync::atomic::Ordering::Relaxed)).then(|| ui.input(|i| i.time));
        // Messages arriving and deleted ones fading out (see message_motion).
        let gone = {
            let mut motion = self.message_motion.borrow_mut();
            let now = ui.input(|i| i.time);
            motion.note_list(ch, &cm.list, cm.loaded && !cm.from_cache, ui.ctx().cumulative_pass_nr(), now);
            motion.gone_rows(ch, now)
        };
        // How far older messages added above moved what you were reading:
        // put straight back into the scroll position (see below).
        let mut keep_place = 0.0f32;
        // Messages below the view, for Jump To Present (see below).
        let mut below = 0usize;
        // (Far up its history, JumpToTop's, there's no bottom to hold to.)
        let scroll = message_scroll_area(ch, !restore_ready && !jump_pending && !cm.newer)
            .show_viewport(ui, |ui, viewport| {
                ui.set_style(list_style.clone());
                ui.set_width(ui.available_width());
                let width = ui.available_width().round();
                let origin = ui.max_rect().top();
                let (cached_w, mut heights) = ui
                    .data(|d| d.get_temp::<(f32, std::sync::Arc<HashMap<Id, f32>>)>(heights_id))
                    .map(|(w, h)| (w, (*h).clone()))
                    .unwrap_or_default();
                if cached_w != width {
                    heights.clear();
                }
                let near = viewport.expand2(vec2(0.0, 600.0));
                // While the view moves, pictures one more view past that in its
                // direction start decoding (in the background, no layout), so
                // they're ready when they arrive; their files were already
                // asked for when their rows were first laid out.
                let view_top_id = egui::Id::new(("message_view_top", ch.0));
                let last_top = ui.data(|d| d.get_temp::<f32>(view_top_id));
                ui.data_mut(|d| d.insert_temp(view_top_id, viewport.top()));
                let picture_w_id = egui::Id::new(("message_picture_w", ch.0));
                let picture_w = ui.data(|d| d.get_temp::<f32>(picture_w_id));
                let ahead = match (last_top, picture_w) {
                    (Some(was), Some(_)) if viewport.top() > was + 0.5 => Some(near.bottom()..near.bottom() + viewport.height()),
                    (Some(was), Some(_)) if viewport.top() < was - 0.5 => Some(near.top() - viewport.height()..near.top()),
                    _ => None,
                };
                ui.add_space(8.0);
                // Discord anchors a short conversation to the bottom, above the message
                // box: leave the room it didn't fill last frame above it.
                let fill_id = egui::Id::new(("message_fill", ch.0));
                // (Not measured yet: a full view of room, so the first frame already has
                // the messages at the bottom instead of jumping down a frame later.)
                let content_h = ui.data(|d| d.get_temp::<f32>(fill_id)).unwrap_or(0.0);
                let fill = (viewport.height() - content_h).floor().max(0.0);
                if fill > 0.0 && !cm.has_more {
                    ui.add_space(fill);
                }
                let content_top = ui.cursor().top();

                if cm.has_more && cm.loaded {
                    // Like Discord: stand-in messages above the oldest one
                    // (then 16 px), and older ones load as you near them; they
                    // fill in below the stand-ins, and what you were reading
                    // stays where it is.
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), placeholder.height), Sense::hover());
                    if placeholder.paint(ui, r.min, r.width(), t.text_normal, shine) && shine.is_some() && super::animating() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
                    }
                    ui.add_space(16.0);
                    if !cm.loading && cm.error.is_none() && viewport.top() < placeholder.height + 600.0 {
                        actions.push(UiAction::LoadOlder(ch));
                    }
                } else if cm.loaded && channel.kind == channel_kind::DM {
                    self.dm_welcome(ui, channel, name, actions);
                } else if cm.loaded {
                    self.welcome_header(ui, channel, name);
                }

                if let Some(err) = &cm.error {
                    ui.vertical_centered(|ui| {
                        ui.colored_label(t.danger, crate::i18n::trf("Couldn't load messages: {error}", &[("error", &err)]));
                        if ui.button(crate::i18n::tr("Retry")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            actions.push(UiAction::Retry(ch));
                        }
                    });
                } else if !cm.loaded && cm.loading {
                    // Discord's loading look: its stand-in messages, ending at the bottom.
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), (viewport.height() - 24.0).max(0.0)), Sense::hover());
                    let painter_clip = ui.clip_rect().intersect(r);
                    let mut clipped = ui.new_child(egui::UiBuilder::new().max_rect(r));
                    clipped.set_clip_rect(painter_clip);
                    if placeholder.paint(&clipped, pos2(r.left(), r.bottom() - placeholder.height), r.width(), t.text_normal, shine) && shine.is_some() && super::animating() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
                    }
                }

                let marker = self.unread_marker.get(&ch).copied().or(first_new);
                // What you're reading stays put when rows above it change
                // (older pages, images loading): (message, its top) last frame.
                let anchor: Option<(Id, f32)> = ui.data(|d| d.get_temp(anchor_id));
                let mut shift = 0.0f32;
                let mut new_anchor: Option<(Id, f32)> = None;
                // Where the first missed message starts (its NEW line), from the list's top.
                let mut line_at: Option<f32> = None;
                // Where the view's top goes when putting the chat back.
                let mut restore_to: Option<f32> = None;
                // A jump: scroll there once, and tint the row for a moment.
                // (message, when it was scrolled to, scrolled yet)
                let jump: Option<(Id, f64, bool)> = ui.data(|d| d.get_temp(jump_id(ch)));
                let now = ui.input(|i| i.time);
                let mut jumped = false;
                let mut prev: Option<&Message> = None;
                // Rows start on whole points from the top of the list and take whole
                // points, so a row lays out the same at every scroll position and the
                // list's height never depends on where it is scrolled to. Pinned to the
                // bottom, egui derives the scroll position from that height every frame;
                // a height that moved with it made the rows (names, times) jitter.
                pad_to_whole(ui, origin);
                // The messages, with the deleted ones still fading in their places.
                let (mut live, mut leaving) = (cm.list.iter().peekable(), gone.iter().peekable());
                let rows = std::iter::from_fn(|| match (live.peek(), leaving.peek()) {
                    (Some(m), Some((g, _))) if g.id < m.id => leaving.next().map(|(g, look)| (g, Some(*look))),
                    (Some(_), _) => live.next().map(|m| (m, None)),
                    (None, _) => leaving.next().map(|(g, look)| (g, Some(*look))),
                });
                let mut moving = false;
                self.picture_w.set(0.0);
                // A forum post's first message (its id is the post's) gets
                // Discord's Follow / Copy Link bar under it.
                let post_bar = |ui: &mut Ui, m: &Message, actions: &mut Vec<UiAction>| {
                    if m.id == ch && self.is_forum_post(channel) {
                        self.forum_post_bar(ui, channel, actions);
                    }
                };
                for (m, gone_look) in rows {
                    if hidden(m) {
                        continue;
                    }
                    // A blocked run: its first message carries the row, the
                    // rest show only while it's open.
                    let blocked = blocked_runs.get(&m.id).map(|&(head, n)| (head, n, super::blocked::is_open(ui.ctx(), head)));
                    if blocked.is_some_and(|(head, _, open)| !open && head != m.id) {
                        continue;
                    }
                    let folded = blocked.is_some_and(|(_, _, open)| !open);
                    let bar = blocked.filter(|(head, ..)| *head == m.id);
                    let day = local_day(&m.timestamp);
                    let new_day = prev.map(|p| local_day(&p.timestamp)) != Some(day);
                    let unread_here = marker == Some(m.id);
                    let grouped = !new_day
                        && !unread_here
                        && prev.is_some_and(|p| {
                            p.author.id == m.author.id
                                && m.id.timestamp_ms().saturating_sub(p.id.timestamp_ms()) < 7 * 60_000
                                && m.kind == 0
                                && !m.is_forward()
                                && is_regular(p)
                        });
                    let y = ui.cursor().top() - origin;
                    if y >= viewport.bottom() && gone_look.is_none() {
                        below += 1;
                    }
                    if let Some((_, was)) = anchor.filter(|(id, _)| *id == m.id) {
                        shift = y - was;
                    }
                    if new_anchor.is_none() || y <= viewport.top() {
                        new_anchor = Some((m.id, y));
                    }
                    if first_new == Some(m.id) {
                        line_at = Some(y + 8.0);
                    }
                    if let Some((_, _, off, _)) = restoring.filter(|r| restore_ready && r.1 == m.id) {
                        restore_to = Some(y + off);
                    }
                    let editing_this = editing.as_ref().is_some_and(|e| e.msg == m.id);
                    let jump_here = jump.is_some_and(|(id, at, done)| id == m.id && (!done || now - at < 2.0));
                    if jump_here && jump.is_some_and(|(_, _, done)| !done) {
                        let h = heights.get(&m.id).copied().unwrap_or(60.0);
                        ui.scroll_to_rect(Rect::from_min_size(pos2(ui.max_rect().left(), origin + y), vec2(1.0, h)), Some(Align::Center));
                        jumped = true;
                    }
                    if let Some(&h) = heights.get(&m.id).filter(|_| !editing_this && !jump_here) {
                        if y + h < near.top() || y > near.bottom() {
                            if let (Some(band), Some(w)) = (&ahead, picture_w) {
                                if y + h > band.start && y < band.end {
                                    let sharp = self.plugins.enabled(fix_images_quality::ID).map(|_| ui.ctx().pixels_per_point());
                                    decode_ahead(ui.ctx(), m, w, sharp);
                                }
                            }
                            if gone_look.is_some() {
                                // Deleted out of sight: just gone.
                                continue;
                            }
                            // Exactly the height it took when laid out (no item spacing on
                            // top, which `allocate_space` would add).
                            ui.add_space(h);
                            prev = Some(m);
                            continue;
                        }
                    }
                    // Moving in or out: how much of it shows, and its full
                    // height as last laid out (a deleted one's from before).
                    let look = match gone_look {
                        Some(look) => Some((look, heights.get(&m.id).copied().unwrap_or(0.0))),
                        None => self.message_motion.borrow().arrival(m, now),
                    };
                    let start = ui.cursor().top();
                    let dated = new_day && day.is_some();
                    // Discord's "LL": "December 5, 2026".
                    let date = || crate::dates::cached_iso(&m.timestamp, Shown::Format(Format::LongDate));
                    if let Some((look, full)) = look {
                        // Laid out whole, in a child cut to the share of its
                        // height it has room for, and only that room taken.
                        moving = true;
                        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(ui.cursor()).layout(*ui.layout()));
                        let clip = ui.clip_rect();
                        row.set_clip_rect(clip.intersect(Rect::from_x_y_ranges(clip.x_range(), start..=start + (full * look.room).round())));
                        row.multiply_opacity(look.alpha);
                        if dated {
                            self.divider(&mut row, &date(), unread_here);
                        }
                        if let Some((head, n, open)) = bar {
                            self.blocked_bar(&mut row, head, n, open);
                        }
                        if !folded {
                            self.message_row(&mut row, m, grouped, me, prev_toolbar, editing, actions);
                        }
                        post_bar(&mut row, m, actions);
                        if unread_here && !dated {
                            new_line(&row, start + 8.0);
                        }
                        let full = row.cursor().top() - start;
                        if gone_look.is_none() {
                            self.message_motion.borrow_mut().measured(m, full);
                        }
                        ui.add_space((full * look.room).round());
                    } else {
                        if dated {
                            self.divider(ui, &date(), unread_here);
                        }
                        if let Some((head, n, open)) = bar {
                            self.blocked_bar(ui, head, n, open);
                        }
                        if !folded {
                            self.message_row(ui, m, grouped, me, prev_toolbar, editing, actions);
                        }
                        post_bar(ui, m, actions);
                        if unread_here && !dated {
                            // Discord's NEW line sits in the gap above the group.
                            new_line(ui, start + 8.0);
                        }
                    }
                    pad_to_whole(ui, origin);
                    if jump_here {
                        // Discord's brief highlight on the message you jumped to.
                        let since = jump.filter(|j| j.2).map_or(0.0, |(_, at, _)| now - at);
                        let fade = (1.0 - since / 2.0).clamp(0.0, 1.0) as f32;
                        let r = Rect::from_min_max(pos2(ui.max_rect().left(), start), pos2(ui.max_rect().right(), ui.cursor().top()));
                        ui.painter().rect_filled(r, 0.0, t.accent.gamma_multiply(0.18 * fade));
                        ui.ctx().request_repaint();
                    }
                    // (A moving row's height isn't its own yet; a deleted one's
                    // stays what it was, for its room closing.)
                    if look.is_none() {
                        heights.insert(m.id, ui.cursor().top() - start);
                    }
                    prev = Some(m);
                }
                // The PreviewMessage plugin: the draft as a message only you can see.
                // It isn't in the channel, so of what its row asks for, only what
                // stays on this PC goes through.
                if let Some(p) = self.message_preview.as_ref().filter(|p| p.channel_id == ch) {
                    let mut own = Vec::new();
                    self.message_row(ui, p, false, me, prev_toolbar, &mut None, &mut own);
                    pad_to_whole(ui, origin);
                    actions.extend(own.into_iter().filter(|a| matches!(a, UiAction::Dismiss { .. } | UiAction::OpenProfile { .. } | UiAction::View(_) | UiAction::OpenUrl(_) | UiAction::Reveal(..))));
                }
                if moving {
                    ui.ctx().request_repaint();
                }
                // (The widest, as a forward's pictures sit in a narrower box.)
                if self.picture_w.get() > 0.0 {
                    ui.data_mut(|d| d.insert_temp(picture_w_id, self.picture_w.get()));
                }
                if let Some(compact) = self.wave_state(channel, cm) {
                    self.wave_prompt(ui, channel, compact, actions);
                }
                // The JumpToTop plugin: newer messages still to load below, as
                // stand-ins (like the older ones above), loading as they near.
                if cm.newer && cm.loaded {
                    ui.add_space(16.0);
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), placeholder.height), Sense::hover());
                    if placeholder.paint(ui, r.min, r.width(), t.text_normal, shine) && shine.is_some() && super::animating() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
                    }
                    if !cm.loading && cm.error.is_none() && viewport.bottom() > r.top() - origin - 600.0 {
                        actions.push(UiAction::LoadNewer(ch));
                    }
                }
                // Discord keeps ~30 px between the last message and the box.
                ui.add_space(23.0);
                ui.data_mut(|d| d.insert_temp(heights_id, (width, std::sync::Arc::new(heights))));
                let at_bottom = viewport.bottom() >= ui.cursor().top() - origin - 2.0;
                // For auto_ack: scrolled up, the channel isn't read yet (as in
                // Discord), nor far up its history (JumpToTop's).
                ui.data_mut(|d| d.insert_temp(egui::Id::new(("chat_at_bottom", ch.0)), at_bottom && !cm.newer));
                // Page Up / Page Down (asked this pass or the last), animated
                // as Discord's are unless motion is reduced.
                if let Some((pages, at)) = ui.data(|d| d.get_temp::<(f32, u64)>(pages_id(ch))) {
                    ui.data_mut(|d| d.remove::<(f32, u64)>(pages_id(ch)));
                    if at + 1 >= ui.ctx().cumulative_pass_nr() {
                        let delta = vec2(0.0, pages * viewport.height() * 0.9);
                        if super::REDUCED_MOTION.load(std::sync::atomic::Ordering::Relaxed) {
                            ui.scroll_with_delta_animation(delta, egui::style::ScrollAnimation::none());
                        } else {
                            ui.scroll_with_delta(delta);
                        }
                    }
                }
                // A message you just sent (or Jump To Present): down to it, wherever
                // you'd scrolled (Discord does). For a second, since rows that were far
                // out of view grow to their real height once they're laid out, after
                // the first jump.
                let sent = egui::Id::new(("sent_to_bottom", ch.0));
                if let Some(until) = ui.data(|d| d.get_temp::<f64>(sent)) {
                    if ui.input(|i| i.time) > until {
                        ui.data_mut(|d| d.remove::<f64>(sent));
                    } else {
                        if !at_bottom {
                            ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                        }
                        ui.ctx().request_repaint();
                    }
                }
                if let Some((_, msg, off, pages)) = restoring {
                    if let Some(target) = restore_to {
                        log::info!("nav: {ch} back at {msg} (view top {:.0} -> {target:.0})", viewport.top());
                        ui.scroll_with_delta_animation(vec2(0.0, -(target - viewport.top())), egui::style::ScrollAnimation::none());
                        self.scroll_restore.set(None);
                        ui.ctx().request_repaint();
                    } else if !restore_ready && cm.loaded && !cm.loading && !cm.from_cache {
                        // Not loaded yet: older pages until it is (20 at most);
                        // gone (deleted) or too far back: the bottom, as usual.
                        if cm.has_more && pages < 20 && cm.list.first().is_some_and(|f| msg < f.id) {
                            actions.push(UiAction::LoadOlder(ch));
                            self.scroll_restore.set(Some((ch, msg, off, pages + 1)));
                        } else {
                            log::info!("nav: {ch}: message {msg} not found ({} loaded, more {}, {pages} pages)", cm.list.len(), cm.has_more);
                            self.scroll_restore.set(None);
                        }
                    }
                } else if !jump_pending && jump.is_none() && cm.loaded && !cm.from_cache {
                    // Remember where you are in this chat for coming back to it
                    // this session; at the bottom there's nothing to keep.
                    let now = new_anchor.filter(|_| !at_bottom).map(|(id, y)| (id, viewport.top() - y));
                    let mut marks = self.scroll_marks.borrow_mut();
                    let was = marks.get(&ch).copied();
                    let moved = match (was, now) {
                        (Some((m1, o1)), Some((m2, o2))) => m1 != m2 || (o1 - o2).abs() > 1.0,
                        (None, None) => false,
                        _ => true,
                    };
                    if moved {
                        match now {
                            Some((m, o)) => {
                                marks.insert(ch, (m, o));
                            }
                            None => {
                                marks.remove(&ch);
                            }
                        }
                    }
                }
                if shift.abs() > 0.5 && !at_bottom && jump.is_none() && restoring.is_none() {
                    keep_place = shift;
                }
                if let Some(a) = new_anchor {
                    ui.data_mut(|d| d.insert_temp(anchor_id, a));
                }
                // Scrolled up to (or past) the NEW line: the bar has done its job.
                if line_at.is_some_and(|y| y >= viewport.top() + 34.0) && !at_bottom && new_since.is_some_and(|n| n.bar) {
                    actions.push(UiAction::HideNewBar(ch));
                }
                if jump.is_some_and(|(_, at, done)| done && now - at >= 2.0) {
                    ui.data_mut(|d| d.remove::<(Id, f64, bool)>(jump_id(ch)));
                } else if jumped {
                    // Scroll once: later frames only fade the highlight.
                    if let Some((id, _, _)) = jump {
                        ui.data_mut(|d| d.insert_temp(jump_id(ch), (id, now, true)));
                    }
                }
                let content_h = ui.cursor().top() - content_top + 8.0;
                let before = ui.data(|d| d.get_temp::<f32>(fill_id));
                ui.data_mut(|d| d.insert_temp(fill_id, content_h));
                // The chat's height changed (first open, the live messages replacing the
                // saved copy, a new message) while it shows its bottom: egui only moves
                // the scroll position after this frame, so the frame would be drawn at
                // the old position and the chat would visibly jump. Lay it out again
                // instead of showing that frame.
                let at_bottom = before.is_none_or(|h| viewport.bottom() >= h + fill - 12.0);
                if at_bottom && before.is_none_or(|h| (h - content_h).abs() > 0.5) {
                    ui.ctx().request_discard("chat height changed");
                }
            });
        // Rows above what you're reading changed height (older messages
        // added, a picture loaded): move the scroll position by as much, now,
        // and lay the frame out again so it's never drawn shifted. (Asking
        // egui to scroll instead only took effect a frame later, and a wheel
        // scroll in progress cancelled it: the chat leapt up by a page.)
        if keep_place != 0.0 {
            let mut state = scroll.state;
            state.offset.y = (state.offset.y + keep_place).max(0.0);
            state.store(ui.ctx(), scroll.id);
            ui.ctx().request_discard("kept the chat in place");
        }

        if let Some(n) = new_since.filter(|n| n.bar) {
            let count = cm.list.iter().filter(|m| m.id > n.last_read && Some(m.author.id) != me && !hidden(m)).count();
            // More missed than is loaded: "50+ new messages".
            let more = cm.has_more && cm.list.first().is_some_and(|m| m.id > n.last_read);
            let since = first_new.filter(|_| !more).unwrap_or(n.last_read);
            if count > 0 {
                self.new_messages_bar(ui, list_rect, ch, since.timestamp_ms(), count, more, actions);
            }
        }
        // Discord keeps a window of messages loaded and lets go of the newest
        // once you've scrolled up past two 50-message pages; from then on it
        // offers the way back down. (Not while already on the way.)
        // Far up its history (JumpToTop's), always: the present isn't loaded.
        let going_down = ui.data(|d| d.get_temp::<f64>(egui::Id::new(("sent_to_bottom", ch.0)))).is_some();
        if cm.newer || (below > 100 && !going_down) {
            self.jump_to_present_bar(ui, list_rect, ch, actions);
        }
    }

    /// Discord's "You're Viewing Older Messages" bar floating over the bottom
    /// of the chat; it (and its "Jump To Present" button) goes back down to
    /// the newest messages.
    fn jump_to_present_bar(&self, ui: &Ui, area: Rect, ch: Id, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let label = ui.painter().layout_no_wrap(crate::i18n::tr("Jump To Present").into(), crate::style::medium(14.0), Color32::WHITE);
        // A primary "sm" button: 32 tall, 12 px in from its 1 px border, 60 wide at least.
        let button = vec2((label.size().x + 26.0).max(60.0).round(), 32.0);
        // 1 px border, 12 px padding, 8 above and below; the text has 4 px
        // before it and 12 after (cut short with … when the chat is narrow).
        // At least 284 wide.
        let around = 1.0 + 12.0 + 4.0 + 12.0 + button.x + 12.0 + 1.0;
        let most = (area.width() - 16.0).max(around);
        let mut job = egui::text::LayoutJob::single_section(
            crate::i18n::tr("You're Viewing Older Messages").into(),
            egui::TextFormat { font_id: crate::style::medium(14.0), color: t.text_normal, ..Default::default() },
        );
        job.wrap = egui::text::TextWrapping { max_width: most - around, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let text = ui.fonts(|f| f.layout_job(job));
        let size = vec2((around + text.size().x).max(284.0).min(most).round(), 1.0 + 8.0 + button.y + 8.0 + 1.0);
        // 28 px above the chat's bottom, plus an 8 px margin (7 while pressed).
        let bottom = area.bottom() - 36.0;
        let rect = Rect::from_min_size(pos2((area.center().x - size.x / 2.0).round(), bottom - size.y), size);
        egui::Area::new(egui::Id::new(("jump_to_present", ch.0))).order(Order::Middle).fixed_pos(rect.min).show(ui.ctx(), |ui| {
            let (r, resp) = ui.allocate_exact_size(size, Sense::click());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let r = r.translate(vec2(0.0, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }));
            let b = Rect::from_min_size(pos2(r.right() - 13.0 - button.x, r.top() + 9.0), button);
            let p = ui.painter();
            // --shadow-medium, --radius-lg corners, --border-normal.
            p.add(egui::epaint::Shadow { offset: vec2(0.0, 4.0), blur: 8.0, spread: 0.0, color: Color32::from_black_alpha(41) }.as_shape(r, 16.0));
            p.rect(r, 16.0, super::profile::surface_highest(t), Stroke::new(1.0_f32, super::modal_border(t)));
            let [rest, hover, pressed] = t.accent_fills();
            let fill = if resp.is_pointer_button_down_on() {
                pressed
            } else if ui.rect_contains_pointer(b) {
                hover
            } else {
                rest
            };
            p.rect_filled(b, 8.0, fill);
            p.galley(b.center() - label.size() / 2.0, label, Color32::WHITE);
            p.galley(pos2(r.left() + 17.0, r.center().y - text.size().y / 2.0), text, t.text_normal);
            if resp.clicked() {
                actions.push(UiAction::JumpToPresent(ch));
            }
        });
    }

    /// Discord's day divider: a hairline 24 px under the last message with the
    /// date on it. Over the first message you missed it's red, with NEW.
    fn divider(&self, ui: &mut Ui, label: &str, unread: bool) {
        let t = &self.theme;
        ui.add_space(16.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
        let (left, right, y) = (rect.left() + 16.0, rect.right() - 14.0, rect.top() + 8.0);
        let (text, line) = if unread { (NEW_RED, NEW_RED) } else { (t.text_muted, t.bg_hover) };
        let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::new(12.0, egui::FontFamily::Name(crate::style::BOLD.into())), text);
        let (w, c) = (galley.size().x, (left + right) / 2.0);
        // 1 px rows (crisp), with the label's 4 px of padding around it.
        ui.painter().rect_filled(Rect::from_x_y_ranges(left..=(c - w / 2.0 - 4.0), y..=y + 1.0), 0.0, line);
        ui.painter().rect_filled(Rect::from_x_y_ranges((c + w / 2.0 + 4.0)..=right, y..=y + 1.0), 0.0, line);
        ui.painter().galley(pos2(c - w / 2.0, y + 0.5 - galley.size().y / 2.0), galley, text);
        if unread {
            new_pill(ui.painter(), right, y);
        }
        ui.add_space(4.0);
    }

    /// Discord's blue bar over the top of the chat: "N new messages since
    /// TIME" (click to jump up to them) and "Mark As Read".
    #[allow(clippy::too_many_arguments)]
    fn new_messages_bar(&self, ui: &mut Ui, area: Rect, ch: Id, since_ms: u64, count: usize, more: bool, actions: &mut Vec<UiAction>) {
        let Some(since) = chrono::DateTime::from_timestamp_millis(since_ms as i64).map(|d| d.with_timezone(&chrono::Local)) else {
            return;
        };
        // Discord's sentences: "since 5:51 PM", and "on December 5, 2026"
        // when that isn't today.
        let unix = since.timestamp();
        let time = crate::dates::cached(unix, Shown::Format(Format::ClockTime));
        let text = if since.date_naive() == chrono::Local::now().date_naive() {
            match (more, count) {
                (true, _) => crate::i18n::trf("{count}+ new messages since {time}", &[("count", &count), ("time", &time)]),
                (false, 1) => crate::i18n::trf("1 new message since {time}", &[("time", &time)]),
                _ => crate::i18n::trf("{count} new messages since {time}", &[("count", &count), ("time", &time)]),
            }
        } else {
            let date = crate::dates::cached(unix, Shown::Format(Format::LongDate));
            let values: [(&str, &dyn std::fmt::Display); 3] = [("count", &count), ("time", &time), ("date", &date)];
            match (more, count) {
                (true, _) => crate::i18n::trf("{count}+ new messages since {time} on {date}", &values),
                (false, 1) => crate::i18n::trf("1 new message since {time} on {date}", &values[1..]),
                _ => crate::i18n::trf("{count} new messages since {time} on {date}", &values),
            }
        };
        // 8 px in from the left, 16 from the right (the scrollbar), 32 tall
        // plus a 1 px border, flush with the top.
        let rect = Rect::from_min_max(pos2(area.left() + 8.0, area.top()), pos2(area.right() - 16.0, area.top() + 34.0));
        egui::Area::new(egui::Id::new(("new_messages_bar", ch.0)))
            .order(Order::Middle)
            .fixed_pos(rect.min)
            .show(ui.ctx(), |ui| {
                let (r, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
                let rounding = Rounding { nw: 0.0, ne: 0.0, sw: 8.0, se: 8.0 };
                let label = ui.painter().layout_no_wrap(
                    "Mark As Read".into(),
                    FontId::new(13.33, egui::FontFamily::Name(crate::style::BOLD.into())),
                    Color32::WHITE,
                );
                // "Mark As Read" + Discord's chat-check icon on the right
                // (padding 4/8, 8 px gap, 16 px icon), 16 px from the edge.
                let alt_w = 8.0 + label.size().x + 8.0 + 16.0 + 8.0;
                let alt = Rect::from_center_size(pos2(r.right() - 17.0 - alt_w / 2.0, r.center().y), vec2(alt_w, 26.0));
                let alt_resp = ui.interact(alt, ui.id().with("mark_read"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let main = Rect::from_min_max(pos2(r.left() + 17.0, r.top() + 1.0), pos2(alt.left(), r.bottom() - 1.0));
                let main_resp = ui.interact(main, ui.id().with("jump"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let pressed = main_resp.is_pointer_button_down_on() || alt_resp.is_pointer_button_down_on();
                let dy = if pressed { 1.0 } else { 0.0 };
                let p = ui.painter();
                if !pressed {
                    // --elevation-low: a soft edge under the bar.
                    p.rect_filled(r.translate(vec2(0.0, 2.0)), rounding, Color32::from_black_alpha(10));
                    p.rect_filled(r.translate(vec2(0.0, 1.0)), rounding, Color32::from_black_alpha(51));
                }
                p.rect_filled(r, rounding, self.theme.accent);
                p.rect_stroke(r.shrink(0.5), rounding, Stroke::new(1.0_f32, crate::style::rgba(151, 151, 159, 31)));
                if alt_resp.hovered() {
                    p.rect_filled(alt.translate(vec2(0.0, dy)), 8.0, crate::style::rgba(151, 151, 159, 41));
                }
                let label_h = label.size().y;
                p.galley(pos2(alt.left() + 8.0, alt.center().y - label_h / 2.0 + dy), label, Color32::WHITE);
                let icon = Rect::from_min_size(pos2(alt.right() - 24.0, alt.center().y - 9.0 + dy), vec2(16.0, 16.0));
                egui::Image::new(egui::ImageSource::Bytes {
                    uri: "bytes://chat-check.svg".into(),
                    bytes: egui::load::Bytes::Static(CHAT_CHECK_SVG.as_bytes()),
                })
                .paint_at(ui, icon);
                // The count, cut short with … when the chat is narrow.
                let mut job = egui::text::LayoutJob::single_section(
                    text,
                    egui::TextFormat { font_id: crate::style::medium(13.33), color: Color32::WHITE, ..Default::default() },
                );
                job.wrap = egui::text::TextWrapping { max_width: (main.width() - 12.0).max(0.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                let galley = ui.fonts(|f| f.layout_job(job));
                ui.painter().galley(pos2(main.left() + 4.0, r.center().y - galley.size().y / 2.0 + dy), galley, Color32::WHITE);
                if main_resp.clicked() {
                    actions.push(UiAction::JumpToNew(ch));
                }
                if alt_resp.clicked() {
                    actions.push(UiAction::MarkRead(ch));
                }
            });
    }

    /// Discord-style floating action bar on the hovered message.
    fn hover_toolbar_ui(&self, ui: &mut Ui, m: &Message, rect: Rect, me: Option<Id>, actions: &mut Vec<UiAction>) {
        enum Tool<'a> {
            React(&'a str),
            AddReaction,
            Reply,
            Forward,
            Edit,
            Publish,
            Mention,
            More,
        }
        const CELL: f32 = 32.0;
        let t = &self.theme;
        let live = !m.meta.deleted && !m.meta.pending && !m.meta.failed;
        let can_react = live && self.can_add_reactions(m.channel_id);
        let mut tools = Vec::new();
        if live {
            if can_react {
                tools.push(Tool::AddReaction);
            }
            tools.push(Tool::Reply);
            tools.push(Tool::Forward);
            if Some(m.author.id) == me && editable(m) {
                tools.push(Tool::Edit);
            }
            if self.can_publish(m) {
                tools.push(Tool::Publish);
            }
            if self.plugins.enabled(plugins::plugins::quick_mention::ID).is_some() {
                tools.push(Tool::Mention);
            }
        }
        tools.push(Tool::More);
        // The MoreQuickReactions plugin: more of them, as many as fit beside
        // the rest with 16 px to spare on the left.
        let n = match self.plugins.enabled(more_quick_reactions::ID) {
            Some(p) => {
                let room = ((rect.width() - 32.0 - 4.0) / CELL).floor().max(0.0) as usize;
                more_quick_reactions::quick_reaction_count(&p.settings, room.saturating_sub(tools.len()))
            }
            None => more_quick_reactions::DISCORD_COUNT,
        };
        let quick = if can_react { self.quick_reactions(n) } else { Vec::new() };
        tools.splice(0..0, quick.iter().map(|e| Tool::React(e.as_str())));

        let width = CELL * tools.len() as f32 + 4.0;
        let top = (rect.top() - 16.0).max(ui.clip_rect().top() + 2.0);
        let bar = Rect::from_min_size(pos2(rect.right() - 16.0 - width, top), vec2(width, CELL + 4.0));
        self.hover_toolbar.set(Some((m.id, bar)));

        let shadow = egui::epaint::Shadow { offset: vec2(0.0, 2.0), blur: 8.0, spread: 0.0, color: Color32::from_black_alpha(80) };
        ui.painter().add(shadow.as_shape(bar, 6.0));
        ui.painter().rect(bar, 6.0, t.bg_primary, Stroke::new(1.0_f32, t.bg_tertiary));

        for (i, tool) in tools.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(bar.left() + 2.0 + i as f32 * CELL, bar.top() + 2.0), vec2(CELL, CELL));
            let r = ui.interact(cell, egui::Id::new(("message_toolbar", m.id.0, i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if r.hovered() {
                ui.painter().rect_filled(cell.shrink(2.0), 4.0, t.bg_hover);
            }
            let glyph = |g: &str| {
                let c = if r.hovered() { t.interactive_hover } else { t.interactive_normal };
                ui.painter().text(cell.center(), Align2::CENTER_CENTER, g, icon_font(18.0), c);
            };
            let (tip, action) = match tool {
                Tool::React(e) => {
                    let size = if r.hovered() { 22.0 } else { 20.0 };
                    egui::Image::new(twemoji_url(e)).paint_at(ui, Rect::from_center_size(cell.center(), vec2(size, size)));
                    let emoji = ReactionEmoji::unicode(e);
                    ("React", UiAction::React { channel: m.channel_id, msg: m.id, emoji, burst: false })
                }
                Tool::AddReaction => {
                    glyph(icon::EMOJI);
                    ("Add Reaction", UiAction::OpenPicker { channel: m.channel_id, msg: m.id, pos: cell.left_bottom() + vec2(-360.0, 4.0) })
                }
                Tool::Reply => {
                    glyph(icon::REPLY);
                    ("Reply", UiAction::Reply { channel: m.channel_id, msg: m.id })
                }
                Tool::Forward => {
                    glyph(icon::FORWARD);
                    ("Forward", UiAction::Forward { channel: m.channel_id, msg: m.id })
                }
                Tool::Edit => {
                    glyph(icon::EDIT);
                    ("Edit", UiAction::StartEdit { channel: m.channel_id, msg: m.id })
                }
                Tool::Publish => {
                    glyph(icon::ANNOUNCEMENT);
                    ("Publish", UiAction::Publish { channel: m.channel_id, msg: m.id })
                }
                Tool::Mention => {
                    let c = if r.hovered() { t.interactive_hover } else { t.interactive_normal };
                    ui.painter().text(cell.center(), Align2::CENTER_CENTER, "@", FontId::new(18.0, egui::FontFamily::Name(crate::style::BOLD.into())), c);
                    ("Quick Mention", UiAction::Mention { channel: m.channel_id, user: m.author.id })
                }
                Tool::More => {
                    glyph(icon::MORE);
                    ("More", UiAction::OpenContext { channel: m.channel_id, msg: m.id, pos: cell.left_bottom() + vec2(-200.0, 4.0) })
                }
            };
            if r.on_hover_text(crate::i18n::tr(tip)).clicked() {
                actions.push(action);
            }
        }
    }

    /// The RevealAllSpoilers plugin: every spoiler in the message holding `id`
    /// (it or one of its attachments), or in its whole chat.
    fn reveal_all_spoilers(&mut self, id: Id, whole_chat: bool) {
        let Some(list) = self.store.messages.values().map(|cm| &cm.list).find(|l| l.iter().any(|m| m.id == id || m.attachments.iter().any(|a| a.id == id))) else {
            return;
        };
        for m in list.iter().filter(|m| whole_chat || m.id == id || m.attachments.iter().any(|a| a.id == id)) {
            let text = (0..plugins::plugins::reveal_all_spoilers::text_spoilers(&m.content)).map(|k| (m.id, k));
            let embeds = (0..m.embeds.len()).map(|i| (m.id, super::embeds::SPOILER_KEY + i));
            let attachments = m.attachments.iter().filter(|a| a.is_spoiler()).map(|a| (a.id, 0));
            self.revealed.extend(text.chain(embeds).chain(attachments));
        }
    }

    /// The QuickReply plugin: reply to (or with `edit`, edit) the message
    /// before (`older`) or after the current one, or stop past the newest.
    fn quick_reply(&mut self, ch: Id, edit: bool, older: bool) {
        use plugins::plugins::quick_reply;
        let me = self.store.me_id();
        let Some(cm) = self.store.messages.get(&ch) else { return };
        let ids: Vec<Id> = cm
            .list
            .iter()
            .filter(|m| !m.meta.deleted && !m.meta.pending && !m.meta.failed && if edit { Some(m.author.id) == me && editable(m) } else { is_regular(m) })
            .map(|m| m.id)
            .collect();
        let current = if edit { self.editing.as_ref().filter(|e| e.channel == ch).map(|e| e.msg) } else { self.reply.as_ref().filter(|r| r.channel == ch).map(|r| r.msg) };
        let Some(msg) = quick_reply::step(&ids, current.as_ref(), older).map(|i| ids[i]) else {
            if edit {
                self.editing = None;
            } else {
                self.reply = None;
            }
            return;
        };
        if edit {
            self.start_edit(ch, msg);
        } else {
            self.start_reply(ch, msg);
            let mine = self.store.message(ch, msg).is_some_and(|m| Some(m.author.id) == me);
            if let (Some(r), Some(p)) = (self.reply.as_mut(), self.plugins.enabled(quick_reply::ID)) {
                r.mention = !mine && quick_reply::mention(&p.settings, r.mention);
            }
        }
        self.jump_to_message(ch, msg, 0);
    }

    /// Moderators (Manage Messages in the channel) delete anyone's messages.
    fn moderates(&self, channel: Id) -> bool {
        const MANAGE_MESSAGES: u64 = 1 << 13;
        self.store.channels.get(&channel).and_then(|c| Some((c.guild_id?, self.store.channel_perms(c)))).is_some_and(|(g, p)| match p {
            Some(p) => p & MANAGE_MESSAGES != 0,
            None => self.store.has_perm(g, MANAGE_MESSAGES),
        })
    }

    /// `<@user> ` at the end of the chat's draft, and the box focused.
    pub(super) fn insert_mention(&mut self, ch: Id, user: Id) {
        // "@username", as the "@" list puts it (it's sent as `<@id>`), so the
        // box shows a mention rather than a raw id.
        let tag = self.store.users.get(&user).map(super::mentions::user_tag);
        let known = tag.as_ref().is_some_and(|tag| self.mention_names(ch, &format!("@{tag}")).spans(&format!("@{tag}")).len() == 1);
        let text = match tag.filter(|_| known) {
            Some(tag) => format!("@{tag} "),
            None => format!("<@{user}> "),
        };
        let draft = self.drafts.entry(ch).or_default();
        if !draft.is_empty() && !draft.ends_with(' ') {
            draft.push(' ');
        }
        draft.push_str(&text);
        self.compose.focus_composer = true;
    }

    /// Discord's audio attachment card: file row + play/seek/time/mute bar.
    fn audio_card(&self, ui: &mut Ui, a: &Attachment, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let st = self.audio.state(&a.url);
        // Discord's audio card: 432 px wide, 16 px padding, a 24 × 40 icon
        // beside the name and size, then a 32 px control bar (black 40 %).
        Frame::none()
            .fill(if t.layered() { t.bg_hover } else { t.bg_secondary })
            .rounding(8.0)
            .stroke(Stroke::new(1.0_f32, t.border_subtle))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width((ui.available_width() - 2.0).min(398.0));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(24.0, 40.0), Sense::hover());
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::AUDIO, icon_font(26.0), t.interactive_normal);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add(egui::Hyperlink::from_label_and_url(RichText::new(&a.filename).size(16.0).color(t.text_link), &a.url)).on_hover_cursor(CursorIcon::PointingHand);
                        ui.label(RichText::new(human_size(a.size)).size(12.0).color(t.text_muted));
                    });
                });
                ui.add_space(4.0);
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                ui.painter().rect_filled(bar, 8.0, Color32::from_black_alpha(102));

                // Play / pause.
                let play = Rect::from_center_size(pos2(bar.left() + 20.0, bar.center().y), vec2(28.0, 28.0));
                let pr = ui.interact(play, egui::Id::new(("audio_play", &a.url)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                if st.loading {
                    egui::Spinner::new().size(16.0).paint_at(ui, Rect::from_center_size(play.center(), vec2(16.0, 16.0)));
                } else {
                    let g = if st.playing { icon::PAUSE } else { icon::PLAY };
                    let c = if pr.hovered() { t.header_primary } else { t.interactive_normal };
                    ui.painter().text(play.center(), Align2::CENTER_CENTER, g, icon_font(16.0), c);
                }
                if pr.on_hover_text(if st.playing { crate::i18n::tr("Pause") } else { crate::i18n::tr("Play") }).clicked() {
                    actions.push(UiAction::AudioToggle(a.url.clone()));
                }

                // Time.
                let total = st.duration.map(crate::audio::fmt_time).unwrap_or_else(|| "-:--".into());
                let time = format!("{}/{}", crate::audio::fmt_time(st.position), total);
                let galley = ui.painter().layout_no_wrap(time, egui::FontId::monospace(12.0), t.header_primary);
                let tw = galley.size().x;
                ui.painter().galley(pos2(play.right() + 8.0, bar.center().y - galley.size().y / 2.0), galley, t.header_primary);

                // Mute.
                let vol = Rect::from_center_size(pos2(bar.right() - 20.0, bar.center().y), vec2(28.0, 28.0));
                let vr = ui.interact(vol, egui::Id::new(("audio_vol", &a.url)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let g = if self.audio.muted { icon::MUTE } else { icon::SPEAK };
                ui.painter().text(vol.center(), Align2::CENTER_CENTER, g, icon_font(16.0), if vr.hovered() { t.header_primary } else { t.interactive_normal });
                if vr.on_hover_text(if self.audio.muted { crate::i18n::tr("Unmute") } else { crate::i18n::tr("Mute") }).clicked() {
                    actions.push(UiAction::AudioMute);
                }

                // Seek bar. click or drag, the knob follows the pointer while dragging and the seek happens on release
                let rail = Rect::from_min_max(
                    pos2(play.right() + 18.0 + tw, bar.center().y - 3.0),
                    pos2(vol.left() - 10.0, bar.center().y + 3.0),
                );
                if rail.width() > 20.0 {
                    let sr = ui.interact(rail.expand2(vec2(0.0, 8.0)), egui::Id::new(("audio_seek", &a.url)), Sense::click_and_drag());
                    let at = |x: f32| ((x - rail.left()) / rail.width()).clamp(0.0, 1.0);
                    let frac = match st.duration {
                        Some(d) if d.as_secs_f32() > 0.0 => (st.position.as_secs_f32() / d.as_secs_f32()).clamp(0.0, 1.0),
                        _ => 0.0,
                    };
                    let shown = match sr.interact_pointer_pos().filter(|_| sr.dragged()) {
                        Some(p) => at(p.x),
                        None => frac,
                    };
                    ui.painter().rect_filled(rail, 3.0, crate::style::rgba(255, 255, 255, 77));
                    let filled = Rect::from_min_max(rail.min, pos2(rail.left() + rail.width() * shown, rail.max.y));
                    ui.painter().rect_filled(filled, 3.0, t.accent);
                    if sr.hovered() || sr.dragged() {
                        ui.painter().circle_filled(pos2(filled.right(), rail.center().y), 6.0, Color32::WHITE);
                    }
                    if sr.clicked() || sr.drag_stopped() {
                        if let Some(p) = sr.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos())) {
                            actions.push(UiAction::AudioSeek(a.url.clone(), at(p.x)));
                        }
                    }
                    sr.on_hover_cursor(CursorIcon::PointingHand);
                }
            });
    }

    /// Discord's voice message card: the play button, the waveform (press or drag to seek),
    /// the time and mute, in a 48 px pill (12 px padding and gaps). The waveform grows with
    /// the message's length; while the message plays the card turns blurple.
    fn voice_message_card(&self, ui: &mut Ui, a: &Attachment, waveform: &str, secs: f32, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let st = self.audio.state(&a.url);
        // Started: playing, or paused partway (an ended track is back at the start).
        let started = st.playing || !st.position.is_zero();
        let length = st.duration.map_or(secs, |d| d.as_secs_f32()).max(0.0);
        let time_font = FontId::proportional(14.0);
        let (digit, colon) = ui.fonts(|f| (f.glyph_width(&time_font, '0'), f.glyph_width(&time_font, ':')));
        // Room for the length's digits, so the time doesn't shift the button beside it.
        let minutes = length.ceil() as u64 / 60;
        let time_w = digit * (minutes.max(1).ilog10() + 3) as f32 + colon;
        let fixed = 52.0 + 12.0 + time_w + 12.0 + 24.0 + 12.0;
        let width = (fixed + waveform_width(length)).min(ui.available_width() - 2.0);
        let (card, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
        // Discord's brand shades (--brand-NNN) in this theme's accent.
        let shade = |rgb: u32| t.brand_shade(Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
        let lit = ui.ctx().animate_bool_with_time(egui::Id::new(("voice_lit", &a.url)), st.playing, 0.2);
        ui.painter().rect(
            card,
            24.0,
            t.bg_hover.lerp_to_gamma(shade(0x505cdc), lit),
            Stroke::new(1.0_f32, t.border_subtle.lerp_to_gamma(t.accent_alpha(153), lit)),
        );

        // Play / pause: a blurple gradient, white while playing.
        let play = Rect::from_min_size(pos2(card.left() + 8.0, card.center().y - 16.0), vec2(32.0, 32.0));
        let pr = ui.interact(play, egui::Id::new(("voice_play", &a.url)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let pressed = pr.is_pointer_button_down_on();
        let radius = if pressed { 14.0 } else { 16.0 };
        let icon_colour = if st.playing {
            ui.painter().circle_filled(play.center(), radius, if pressed { shade(0x949cf7) } else { Color32::WHITE });
            t.accent
        } else {
            let (top, bottom) = match (t.light, pr.hovered() && !pressed) {
                (false, false) => (shade(0x6571f3), shade(0x4752c4)),
                (false, true) => (shade(0x7984f5), shade(0x6571f3)),
                (true, false) => (shade(0x7984f5), t.accent),
                (true, true) => (shade(0x949cf7), shade(0x7984f5)),
            };
            let dim = |c: Color32| if pressed { c.lerp_to_gamma(Color32::BLACK, 0.2) } else { c };
            gradient_disc(ui.painter(), play.center(), radius, dim(top), dim(bottom));
            if pressed { shade(0x949cf7) } else { Color32::WHITE }
        };
        if st.loading {
            egui::Spinner::new().size(16.0).color(icon_colour).paint_at(ui, Rect::from_center_size(play.center(), vec2(16.0, 16.0)));
        } else {
            let glyph = if st.playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play.center(), Align2::CENTER_CENTER, glyph, icon_font(if pressed { 14.0 } else { 16.0 }), icon_colour);
        }
        if pr.clicked() {
            actions.push(UiAction::AudioToggle(a.url.clone()));
        }

        // Mute.
        let vol = Rect::from_min_size(pos2(card.right() - 36.0, card.center().y - 12.0), vec2(24.0, 24.0));
        let vr = ui.interact(vol, egui::Id::new(("voice_vol", &a.url)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let rest = t.interactive_normal.lerp_to_gamma(shade(0xdee0fc), lit);
        let hover = t.interactive_hover.lerp_to_gamma(Color32::WHITE, lit);
        let glyph = if self.audio.muted { icon::MUTE } else { icon::SPEAK };
        ui.painter().text(vol.center(), Align2::CENTER_CENTER, glyph, icon_font(18.0), if vr.hovered() { hover } else { rest });
        if vr.on_hover_text(if self.audio.muted { crate::i18n::tr("Unmute") } else { crate::i18n::tr("Mute") }).clicked() {
            actions.push(UiAction::AudioMute);
        }

        // The waveform, with a 32 px tall hit area: press or drag to seek.
        let wave = Rect::from_min_max(pos2(play.right() + 12.0, card.center().y - 16.0), pos2(vol.left() - 24.0 - time_w, card.center().y + 16.0));
        let sr = ui.interact(wave, egui::Id::new(("voice_seek", &a.url)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let at = |x: f32| ((x - wave.left()) / wave.width().max(1.0)).clamp(0.0, 1.0);
        let dragging = sr.interact_pointer_pos().filter(|_| sr.dragged()).map(|p| at(p.x));
        let progress = match dragging {
            Some(f) => f,
            None if length > 0.0 => st.position.as_secs_f32() / length,
            None => 0.0,
        };
        let started = started || dragging.is_some();

        // Time: the length, or what is left once it has started (whole seconds, rounded up).
        let left = if started { (length - progress * length).max(0.0) } else { length };
        let time = crate::audio::fmt_time(std::time::Duration::from_secs(left.ceil() as u64));
        let time_colour = t.interactive_normal.lerp_to_gamma(Color32::WHITE, lit);
        ui.painter().text(pos2(wave.right() + 12.0, card.center().y), Align2::LEFT_CENTER, time, time_font, time_colour);

        // Bars: 2 px wide every 6 px, 22 px tall at full loudness. Before it starts every bar
        // is grey; then the played ones are bright and the rest faint (white over pale
        // blurple while playing).
        let count = ((wave.width() + 4.0) / 6.0).floor().max(0.0) as usize;
        let bars = waveform_cached(ui, &a.url, waveform, count);
        let played_bars = (progress * count as f32).round() as usize;
        let (bright, faint) = if st.playing {
            (Color32::WHITE, shade(0x707bf4))
        } else {
            (t.interactive_active, crate::style::overlay(0.08))
        };
        for (i, level) in bars.iter().enumerate() {
            let colour = match (started, i < played_bars) {
                (false, _) => t.interactive_normal,
                (true, true) => bright,
                (true, false) => faint,
            };
            let bar = Rect::from_center_size(pos2(wave.left() + i as f32 * 6.0 + 1.0, wave.center().y), vec2(2.0, 22.0 * level + 2.0));
            ui.painter().rect_filled(bar, 1.0, colour);
        }
        if sr.clicked() || sr.drag_stopped() {
            if let Some(p) = sr.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos())) {
                // Seeking needs the track open; one that isn't starts from there.
                actions.push(if st.duration.is_some() { UiAction::AudioSeek(a.url.clone(), at(p.x)) } else { UiAction::AudioFrom(a.url.clone(), at(p.x)) });
            }
        }
    }

    /// Image attachments (up to 550×350, like Discord), audio players and file cards.
    pub(super) fn attachments_ui(&self, ui: &mut Ui, channel: Id, attachments: &[Attachment], actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        // Which text attachments' previews are open, in the context's memory
        // (the callers hold no mutable self): cleared on leaving a channel.
        let open_id = egui::Id::new("expanded_files");
        let mut open_set: std::collections::HashSet<(Id, Id)> = ui.ctx().data(|d| d.get_temp(open_id)).unwrap_or_default();
        // Narrower than Discord's 550 px where the column is (a pin's card).
        let max_w = ui.available_width().clamp(160.0, 550.0);
        self.picture_w.set(self.picture_w.get().max(max_w));
        // Discord lays several pictures side by side in a mosaic (its CSS:
        // `twoByTwoGrid`, `threeByThreeGrid`, a row); runs of consecutive
        // pictures go to `mosaic_ui`, everything else keeps its own place.
        let mosaic: Vec<Vec<usize>> = {
            let eligible = |a: &Attachment| {
                let video = crate::video_player::is_video(&a.filename, a.content_type.as_deref()) && a.width.is_some();
                (video || a.is_image()) && self.media_cover(a).is_none()
            };
            let mut runs = Vec::new();
            let mut run: Vec<usize> = Vec::new();
            for (i, a) in attachments.iter().enumerate() {
                if eligible(a) {
                    run.push(i);
                } else if !run.is_empty() {
                    runs.push(std::mem::take(&mut run));
                }
            }
            if !run.is_empty() {
                runs.push(run);
            }
            runs.retain(|r| r.len() > 1);
            runs
        };
        let mut skip_to = 0usize;
        // The BlurNSFW plugin: the size of the copy pictures are blurred from here.
        let blur = (!attachments.is_empty())
            .then(|| self.plugins.enabled(plugins::plugins::blur_nsfw::ID))
            .flatten()
            .filter(|e| e.settings.bool("blurAllChannels") || self.age_restricted(channel))
            .map(|e| plugins::plugins::blur_nsfw::thumbnail_size(&e.settings));
        for (i, a) in attachments.iter().enumerate() {
            if i < skip_to {
                continue;
            }
            if let Some(run) = mosaic.iter().find(|r| r[0] == i) {
                let items: Vec<&Attachment> = run.iter().map(|&j| &attachments[j]).collect();
                self.mosaic_ui(ui, &items, max_w, blur, actions);
                skip_to = run[run.len() - 1] + 1;
                continue;
            }
            let video = crate::video_player::is_video(&a.filename, a.content_type.as_deref()) && a.width.is_some();
            let proxy = if a.proxy_url.is_empty() { &a.url } else { &a.proxy_url };
            if let Some(explicit) = (video || a.is_image()).then(|| self.media_cover(a)).flatten() {
                // Discord blurs it under a "SPOILER" tag until clicked (and
                // media it flagged as explicit under its "Explicit Content"
                // one).
                let (w, h) = fit(a.width.unwrap_or(550) as f32, a.height.unwrap_or(350) as f32, max_w, 350.0);
                let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                ui.painter().rect_filled(rect, 8.0, spoiler_colors(t).0);
                if proxy.contains("discordapp.") {
                    egui::Image::new(super::embeds::blurred(proxy)).rounding(8.0).paint_at(ui, rect);
                }
                let label = if explicit { crate::i18n::tr("Sensitive Content").to_string() } else { "SPOILER".into() };
                let g = ui.painter().layout_no_wrap(label, FontId::new(15.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
                let pill = Rect::from_center_size(rect.center(), g.size() + vec2(24.0, 16.0));
                ui.painter().rect_filled(pill, 20.0, Color32::from_black_alpha(if resp.hovered() { 230 } else { 153 }));
                ui.painter().galley(pill.center() - g.size() / 2.0, g, Color32::WHITE);
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    actions.push(UiAction::Reveal(a.id, 0));
                }
            } else if video {
                // Discord's player; the poster is a still from its media proxy.
                let (w, h) = fit(a.width.unwrap_or(550) as f32, a.height.unwrap_or(350) as f32, max_w, 350.0);
                let poster = format!("{proxy}{}format=webp&width={}&height={}", if proxy.contains('?') { '&' } else { '?' }, w as u32, h as u32);
                let size = vec2(w.max(150.0), h.max(80.0));
                let at = Rect::from_min_size(ui.cursor().min, size);
                self.video_box(ui, &a.url, Some(&poster), size, 8.0, actions);
                if let Some(px) = blur {
                    self.blur_over(ui, at, proxy, px);
                }
            } else if let (Some(waveform), Some(secs)) = (&a.waveform, a.duration_secs) {
                if self.plugins.enabled(plugins::plugins::voice_download::ID).is_some() {
                    ui.horizontal(|ui| {
                        // Room for the button after the card.
                        ui.set_max_width(ui.available_width() - 32.0);
                        self.voice_message_card(ui, a, waveform, secs, actions);
                        let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        let colour = if resp.hovered() { t.interactive_hover } else { t.interactive_normal };
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::DOWNLOAD, icon_font(20.0), colour);
                        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Download")).clicked() {
                            crate::file_save::save(ui.ctx(), &a.url, &a.filename);
                        }
                    });
                } else {
                    self.voice_message_card(ui, a, waveform, secs, actions);
                }
            } else if crate::audio::is_audio(&a.filename, a.content_type.as_deref()) {
                self.audio_card(ui, a, actions);
            } else if a.is_image() {
                let base = if a.proxy_url.is_empty() { &a.url } else { &a.proxy_url };
                let is_gif = is_gif_attachment(a);
                let sharp = self.plugins.enabled(fix_images_quality::ID).map(|_| ui.ctx().pixels_per_point());
                let (url, size) = attachment_picture(a, max_w, sharp);
                let r = super::media_image(ui, url, size, 8.0, a.placeholder.as_deref());
                if let Some(px) = blur {
                    self.blur_over(ui, r.rect, base, px);
                }
                super::note_media(ui, &r, if base.starts_with("bytes://") { base } else { &a.url }, &a.url);
                super::a11y(&r, egui::WidgetType::ImageButton, self.picture_alt(a.description.as_deref(), is_gif, &a.url));
                // Discord's "ALT" tag: the picture's description on hover.
                if let Some(alt) = a.description.as_deref().filter(|d| !d.is_empty() && super::IMAGE_ALT.load(std::sync::atomic::Ordering::Relaxed)) {
                    let chip = Rect::from_min_size(pos2(r.rect.left() + 6.0, r.rect.bottom() - 26.0), vec2(34.0, 20.0));
                    ui.painter().rect_filled(chip, 4.0, Color32::from_black_alpha(175));
                    ui.painter().text(chip.center(), Align2::CENTER_CENTER, "ALT", FontId::new(12.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
                    ui.interact(chip, egui::Id::new(("alt", a.id)), Sense::hover()).on_hover_text(alt);
                }
                if r.clicked() {
                    // Open in the viewer, at a size that fits a big window.
                    let natural = (a.width.unwrap_or(1200) as f32, a.height.unwrap_or(800) as f32);
                    let (vw, vh) = fit(natural.0, natural.1, 1600.0, 1000.0);
                    let image = if is_gif || base.starts_with("bytes://") {
                        if is_gif { a.url.clone() } else { base.clone() }
                    } else {
                        let sep = if base.contains('?') { '&' } else { '?' };
                        format!("{base}{sep}width={}&height={}", vw as u32, vh as u32)
                    };
                    actions.push(UiAction::View(crate::features::MediaView { image, video: None, link: a.url.clone(), size: Some(natural) }));
                }
                let r = if r.hovered() && self.plugins.enabled(plugins::plugins::image_filename::ID).is_some() { r.on_hover_text(&a.filename) } else { r };
                r.on_hover_cursor(CursorIcon::PointingHand);
            } else {
                // Discord's file card: 432 px wide, 16 px padding, a 30 × 40
                // icon, the name (16 px link) over its size (12 px muted).
                // A text file's card carries the disclosure that opens its
                // preview, as Discord's does.
                let text_file = copy_file_contents::is_text_file(&a.filename, a.content_type.as_deref(), a.size);
                let open = text_file && open_set.contains(&(channel, a.id));
                let mut toggle = None;
                Frame::none()
                    .fill(if t.layered() { t.bg_hover } else { t.surface_high })
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.border_subtle))
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.0).min(398.0));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (r, _) = ui.allocate_exact_size(vec2(30.0, 40.0), Sense::hover());
                            super::file_icons::paint(ui, r, super::file_icons::file_kind(&a.filename, a.content_type.as_deref()));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                let name = RichText::new(&a.filename).size(16.0).color(t.text_link);
                                if self.plugins.enabled(plugins::plugins::direct_file_download::ID).is_some() {
                                    if ui.link(name).on_hover_text(crate::i18n::tr("Download")).clicked() {
                                        crate::file_save::save(ui.ctx(), &a.url, &a.filename);
                                    }
                                } else {
                                    ui.add(egui::Hyperlink::from_label_and_url(name, &a.url)).on_hover_cursor(CursorIcon::PointingHand);
                                }
                                ui.label(RichText::new(human_size(a.size)).size(12.0).color(t.text_muted));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // Discord's download button, at the card's right.
                                let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                let colour = if resp.hovered() { t.interactive_hover } else { t.interactive_normal };
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::DOWNLOAD, icon_font(20.0), colour);
                                if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Download")).clicked() {
                                    crate::file_save::save(ui.ctx(), &a.url, &a.filename);
                                }
                                if text_file {
                                    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                    let colour = if resp.hovered() { t.interactive_hover } else { t.interactive_normal };
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, if open { icon::CHEVRON } else { icon::CHEVRON_DOWN }, icon_font(20.0), colour);
                                    if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr(if open { "Collapse" } else { "Expand" })).clicked() {
                                        toggle = Some(!open);
                                    }
                                }
                                if self.plugins.enabled(copy_file_contents::ID).is_some() && text_file {
                                    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                    let colour = if resp.hovered() { t.interactive_hover } else { t.interactive_normal };
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::COPY, icon_font(20.0), colour);
                                    if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Copy File Contents")).clicked() {
                                        crate::media_copy::request(&a.url, crate::media_copy::Kind::Text);
                                    }
                                }
                                if text_file {
                                    // Discord's "…" on the card: the file's own
                                    // actions, Wrap Text among them.
                                    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                    let colour = if resp.hovered() { t.interactive_hover } else { t.interactive_normal };
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::MORE, icon_font(20.0), colour);
                                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                    let mut act = None;
                                    egui::popup::popup_below_widget(
                                        ui,
                                        egui::Id::new(("file_menu", a.id.0)),
                                        &resp,
                                        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                                        |ui| {
                                            ui.set_width(168.0);
                                            if ui.button(crate::i18n::tr("Download")).clicked() {
                                                act = Some(0usize);
                                            }
                                            let mut wrapped = ui.ctx().data(|d| d.get_temp(Self::wrap_id())).unwrap_or(false);
                                            if ui.checkbox(&mut wrapped, crate::i18n::tr("Wrap Text")).clicked() {
                                                act = Some(1usize);
                                            }
                                            if ui.button(crate::i18n::tr("View whole file")).clicked() {
                                                act = Some(2usize);
                                            }
                                        },
                                    );
                                    match act {
                                        Some(0) => crate::file_save::save(ui.ctx(), &a.url, &a.filename),
                                        Some(1) => {
                                            let wrapped = !ui.ctx().data(|d| d.get_temp(Self::wrap_id())).unwrap_or(false);
                                            ui.ctx().data_mut(|d| d.insert_temp(Self::wrap_id(), wrapped));
                                        }
                                        Some(2) => ui.ctx().data_mut(|d| d.insert_temp(Self::file_view_id(), (a.filename.clone(), a.url.clone()))),
                                        _ => {}
                                    }
                                }
                            });
                        });
                    });
                if let Some(open) = toggle {
                    if open {
                        open_set.insert((channel, a.id));
                    } else {
                        open_set.remove(&(channel, a.id));
                    }
                }
                if open {
                    let proxy = if a.proxy_url.is_empty() { &a.url } else { &a.proxy_url };
                    self.file_preview_ui(ui, proxy, &a.filename);
                }
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(open_id, open_set));
    }

/// Where the "Wrap Text" toggle of the file previews lives (Discord's
/// "…" menu on the card).
fn wrap_id() -> egui::Id {
    egui::Id::new("file_wrap_text")
}

/// Where the file the "View whole file" viewer is open for lives: its name
/// and its address, in the context's memory.
fn file_view_id() -> egui::Id {
    egui::Id::new("file_view")
}

/// Where the "Apps" submenu is open for, until its popover takes it up.
fn apps_menu_id() -> egui::Id {
    egui::Id::new("apps_menu")
}

/// The message Discord's report modal is up for, until it takes it up.
fn report_msg_id() -> egui::Id {
    egui::Id::new("report_msg")
}

/// Discord's channel link: `/channels/{server}/{channel}`, with the message's
/// id after them. None for any other address.
fn channel_link_parts(url: &str) -> Option<(Option<Id>, Id, Option<Id>)> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let host = rest.split(['/', '?']).next().unwrap_or_default();
    if !matches!(host, "discord.com" | "canary.discord.com" | "ptb.discord.com" | "discordapp.com") {
        return None;
    }
    let mut segs = rest.split(['/', '?']).skip(1).filter(|s| !s.is_empty());
    if segs.next()? != "channels" {
        return None;
    }
    let guild = segs.next()?;
    let guild = if guild == "@me" { None } else { guild.parse::<u64>().ok().map(Id) };
    let channel = Id(segs.next()?.parse().ok()?);
    let msg = segs.next().and_then(|m| m.parse().ok()).map(Id);
    Some((guild, channel, msg))
}

/// Where the header's closure asks for a role's card, until the popover
/// takes it up.
fn role_open_id() -> egui::Id {
    egui::Id::new("role_open")
}

    /// A text attachment's preview, as Discord's plaintext preview is: the
    /// file's contents in its language's colours, scrollable both ways.
    fn file_preview_ui(&self, ui: &mut Ui, url: &str, filename: &str) {
        let t = &self.theme;
        match ui.ctx().try_load_bytes(url) {
            Ok(egui::load::BytesPoll::Ready { bytes, .. }) => {
                let code = String::from_utf8_lossy(&bytes);
                let s = t.syntax;
                let font = FontId::monospace(13.0);
                let mut job = egui::text::LayoutJob::default();
                // Wrapping follows the "Wrap Text" toggle of the "…" menu.
                job.wrap.max_width = if ui.ctx().data(|d| d.get_temp(Self::wrap_id())).unwrap_or(false) {
                    ui.available_width()
                } else {
                    f32::INFINITY
                };
                let push = |job: &mut egui::text::LayoutJob, text: &str, color: Color32| {
                    if !text.is_empty() {
                        job.append(text, 0.0, egui::TextFormat { font_id: font.clone(), color, line_height: Some(18.0), ..Default::default() });
                    }
                };
                let lang = filename.rsplit_once('.').map_or("", |(_, e)| e);
                let mut at = 0;
                for (start, end, tok) in crate::highlight::highlight(lang, &code) {
                    use crate::highlight::Tok;
                    push(&mut job, &code[at..start], s.code);
                    let color = match tok {
                        Tok::Keyword | Tok::Section => s.keyword,
                        Tok::Type | Tok::BuiltIn => s.r#type,
                        Tok::Title => s.title,
                        Tok::Attr => s.attribute,
                        Tok::Meta => s.decorator,
                        Tok::Number => s.number,
                        Tok::Str => s.string,
                        Tok::Comment => s.comment,
                        Tok::Addition => s.addition,
                        Tok::Deletion => s.deletion,
                        Tok::Literal | Tok::Plain => s.code,
                    };
                    push(&mut job, &code[start..end], color);
                    at = end;
                }
                push(&mut job, &code[at..], s.code);
                egui::ScrollArea::both().id_salt(("file_preview", filename)).max_height(350.0).show(ui, |ui| {
                    ui.add(Label::new(job));
                });
            }
            Ok(egui::load::BytesPoll::Pending { .. }) => {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(6.0);
                    ui.label(RichText::new(crate::i18n::tr("Loading…")).size(12.0).color(t.text_muted));
                });
            }
            Err(_) => {
                ui.label(RichText::new(crate::i18n::tr("Couldn't load that file.")).size(12.0).color(t.danger));
            }
        }
    }

    /// Discord's chip for a channel link: the server and the channel with
    /// their icons in one rounded chip, opened on a click.
    fn channel_link_chip(&self, ui: &mut Ui, guild: Option<Id>, channel: Id, msg: Option<Id>, size: f32, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let font = FontId::proportional(size);
        let gstore = guild.and_then(|g| self.store.guilds.get(&g));
        let gname = gstore.map(|g| g.guild.name.clone()).unwrap_or_default();
        let gicon = gstore.and_then(|g| g.guild.icon_url(32));
        let ch = self.store.channels.get(&channel);
        let cname = ch.and_then(|c| c.name.clone()).unwrap_or_default();
        let ckind = ch.map(|c| c.kind).unwrap_or(0);
        let fg = ui.painter().layout_no_wrap(gname.clone(), font.clone(), Color32::PLACEHOLDER);
        let fc = ui.painter().layout_no_wrap(cname.clone(), font.clone(), Color32::PLACEHOLDER);
        let fs = ui.painter().layout_no_wrap("›".to_string(), font.clone(), Color32::PLACEHOLDER);
        let w = 10.0 + if gicon.is_some() && !gname.is_empty() { 20.0 + fg.size().x } else { 0.0 } + 6.0 + fs.size().x + 6.0 + 20.0 + fc.size().x + 10.0;
        let h = (size + 8.0).max(fg.size().y.max(fc.size().y));
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().rect_filled(rect, 6.0, t.bg_secondary);
        let mut x = rect.left() + 5.0;
        if gicon.is_some() && !gname.is_empty() {
            let at = Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(16.0, 16.0));
            egui::Image::new(gicon.as_deref().unwrap()).rounding(8.0).paint_at(ui, at);
            x += 20.0;
            ui.painter().galley(pos2(x, rect.center().y - fg.size().y / 2.0), fg.clone(), t.text_link);
            x += fg.size().x + 6.0;
        }
        ui.painter().galley(pos2(x, rect.center().y - fs.size().y / 2.0), fs.clone(), t.text_muted);
        x += fs.size().x + 6.0;
        let at = Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(16.0, 16.0));
        super::paint_icon(ui.painter(), at, super::channel_icon(ckind), t.text_link);
        x += 20.0;
        ui.painter().galley(pos2(x, rect.center().y - fc.size().y / 2.0), fc, t.text_link);
        if resp.clicked() {
            match msg {
                Some(m) => actions.push(UiAction::OpenMessage { channel, msg: m }),
                None => actions.push(UiAction::SelectChannel(channel)),
            }
        }
    }

    /// Discord's "View whole file": the file's contents in a dialog of their
    /// own, with its size over it and a copy beside it.
    pub fn file_view_ui(&mut self, ctx: &egui::Context) {
        let Some((name, url)) = ctx.data(|d| d.get_temp::<(String, String)>(Self::file_view_id())) else { return };
        let t = self.theme.clone();
        let mut copied = None;
        let closed = super::guild_menu::dialog(ctx, &t, &name, None, 760.0, |ui| {
            match ctx.try_load_bytes(&url) {
                Ok(egui::load::BytesPoll::Ready { bytes, .. }) => {
                    let code = String::from_utf8_lossy(&bytes);
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new(human_size(bytes.len() as u64)).size(12.0).color(t.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(crate::i18n::tr("Copy")).clicked() {
                                copied = Some(code.to_string());
                            }
                        });
                    });
                    ui.add_space(6.0);
                    Frame::none().fill(t.bg_secondary).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                        egui::ScrollArea::vertical().id_salt(("file_view", name.clone())).max_height((ctx.screen_rect().height() * 0.5).max(120.0)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(Label::new(RichText::new(code.as_ref()).monospace().size(13.0).color(t.text_normal)).selectable(true));
                        });
                    });
                }
                Ok(egui::load::BytesPoll::Pending { .. }) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.add_space(8.0);
                        ui.label(RichText::new(crate::i18n::tr("Loading…")).size(12.0).color(t.text_muted));
                    });
                }
                Err(_) => {
                    ui.label(RichText::new(crate::i18n::tr("Couldn't load that file.")).size(12.0).color(t.danger));
                }
            }
        });
        if let Some(text) = copied {
            ctx.copy_text(text);
            self.toast(crate::i18n::tr("Copied!"), false);
        }
        if closed {
            ctx.data_mut(|d| d.remove::<(String, String)>(Self::file_view_id()));
        }
    }

    /// Discord's mosaic: several pictures laid out in its grids — a row for
    /// three, `twoByTwoGrid` (2×2) for four, `threeByThreeGrid` (three
    /// columns) for more — 4 px apart, 8 px rounded, each picture covering its
    /// cell. Two stacked keep their own shape, as Discord stacks them.
    fn mosaic_ui(&self, ui: &mut Ui, items: &[&Attachment], max_w: f32, blur: Option<u32>, actions: &mut Vec<UiAction>) {
        let gap = 4.0;
        // The 2×2 and the row's cell height: Discord caps those grids at
        // 350 px tall with 4 px between rows.
        let row_h = (350.0 - gap) / 2.0;
        let n = items.len();
        match n {
            2 => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    for a in items {
                        self.mosaic_item(ui, a, vec2(max_w, 0.0), blur, actions);
                    }
                });
            }
            3 => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let w = (max_w - 2.0 * gap) / 4.0;
                    for (k, a) in items.iter().enumerate() {
                        self.mosaic_item(ui, a, vec2(if k == 0 { 2.0 * w } else { w }, row_h), blur, actions);
                    }
                });
            }
            4 => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    let w = (max_w - gap) / 2.0;
                    for pair in items.chunks(2) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for a in pair {
                                self.mosaic_item(ui, a, vec2(w, row_h), blur, actions);
                            }
                        });
                    }
                });
            }
            _ => {
                let w = (max_w - 2.0 * gap) / 3.0;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    for row in items.chunks(3) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for a in row {
                                self.mosaic_item(ui, a, vec2(w, w), blur, actions);
                            }
                        });
                    }
                });
            }
        }
    }

    /// One cell of the mosaic: a picture (or a video) covering its cell, 8 px
    /// rounded, opened in the viewer on a click. A zero height means "the
    /// picture's own shape, capped at 350 px".
    fn mosaic_item(&self, ui: &mut Ui, a: &Attachment, size: egui::Vec2, blur: Option<u32>, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let video = crate::video_player::is_video(&a.filename, a.content_type.as_deref()) && a.width.is_some();
        let proxy = if a.proxy_url.is_empty() { &a.url } else { &a.proxy_url };
        let size = if size.y > 0.0 {
            size
        } else {
            fit(a.width.unwrap_or(550) as f32, a.height.unwrap_or(350) as f32, size.x, 350.0).into()
        };
        if video {
            let poster = format!("{proxy}{}format=webp&width={}&height={}", if proxy.contains('?') { '&' } else { '?' }, size.x as u32, size.y as u32);
            self.video_box(ui, &a.url, Some(&poster), size, 8.0, actions);
            return;
        }
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        // Cover: the picture cropped to the cell's shape (Discord's mosaic
        // crops with `object-fit: cover`), rounded 8 px like its cells.
        // A GIF keeps moving: its animated copy.
        let animated = is_gif_attachment(a).then(|| super::anim(&a.url));
        let url: &str = animated.as_deref().unwrap_or(proxy);
        match egui::Image::new(url).load_for_size(ui.ctx(), rect.size()) {
            Ok(egui::load::TexturePoll::Ready { texture, .. }) => {
                let ta = (texture.size.x / texture.size.y.max(1.0)).max(0.01);
                let ca = (rect.width() / rect.height().max(1.0)).max(0.01);
                let uv = if ta > ca {
                    Rect::from_center_size(pos2(0.5, 0.5), vec2(ca / ta, 1.0))
                } else {
                    Rect::from_center_size(pos2(0.5, 0.5), vec2(1.0, ta / ca))
                };
                egui::Image::from_texture(texture).uv(uv).rounding(8.0).paint_at(ui, rect);
            }
            Ok(_) => {
                ui.painter().rect_filled(rect, 8.0, t.bg_secondary);
            }
            Err(_) => {
                ui.painter().rect_filled(rect, 8.0, t.bg_secondary);
            }
        }
        if let Some(px) = blur {
            self.blur_over(ui, rect, proxy, px);
        }
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() {
            let natural = (a.width.unwrap_or(1200) as f32, a.height.unwrap_or(800) as f32);
            actions.push(UiAction::View(crate::features::MediaView { image: a.url.clone(), video: None, link: a.url.clone(), size: Some(natural) }));
        }
        super::note_media(ui, &resp, proxy, &a.url);
    }

    /// Whether a channel (or a thread's parent) is age-restricted.
    fn age_restricted(&self, channel: Id) -> bool {
        let nsfw = |id: Id| self.store.channels.get(&id).is_some_and(|c| c.nsfw);
        nsfw(channel) || self.store.channels.get(&channel).and_then(|c| c.parent_id).is_some_and(nsfw)
    }

    /// The BlurNSFW plugin: `rect` blurred (from a `px` copy of `proxy`) unless the pointer is on it.
    fn blur_over(&self, ui: &Ui, rect: Rect, proxy: &str, px: u32) {
        if ui.rect_contains_pointer(rect) {
            return;
        }
        ui.painter().rect_filled(rect, 8.0, spoiler_colors(&self.theme).0);
        if proxy.contains("discordapp.") {
            egui::Image::new(super::embeds::blurred_at(proxy, px)).rounding(8.0).paint_at(ui, rect);
        }
    }

    /// Discord's reaction: 1 px border, 8 px corners, 2 × 6 px padding, a
    /// 20 px emoji and the count (14 px semibold) 6 px after it.
    /// A reaction's pill; `pop`: a new one on its way in (Phoenix: the pill
    /// shows, then its emoji, then its count as it widens for it).
    /// A picture's name for screen readers (see [`media_alt`]); `url`: where
    /// the GIF is.
    pub(super) fn picture_alt<'a>(&self, description: Option<&'a str>, gif: bool, url: &str) -> std::borrow::Cow<'a, str> {
        match media_alt(description, gif) {
            "GIF" if gif => self.gif_alt(url),
            alt => alt.into(),
        }
    }

    /// A GIF's name for screen readers: Discord's is just "GIF" (BetterGifAltText:
    /// its tags or file name, from `url`).
    pub(super) fn gif_alt<'a>(&self, url: &str) -> std::borrow::Cow<'a, str> {
        match self.plugins.enabled(plugins::plugins::better_gif_alt_text::ID) {
            Some(_) => plugins::plugins::better_gif_alt_text::alt_text(url).into(),
            None => "GIF".into(),
        }
    }

    /// A super reaction's burst over its pill: when one is added while it's on
    /// screen, and again when the pointer comes onto it.
    #[allow(clippy::too_many_arguments)]
    fn super_reaction_burst(&self, ui: &Ui, chip: &Response, msg: Id, r: &Reaction, key: u64, pass: u64, now: f64) {
        let limit = self.burst_limit();
        let mut bursts = self.bursts.borrow_mut();
        bursts.note(msg, key, r.bursts(), pass, now, limit);
        bursts.hover(msg, key, chip.hovered(), now, limit);
        bursts.forget_old(pass);
        let Some(t) = bursts.progress(msg, key, now) else { return };
        let emoji = match (r.emoji.id, r.emoji.name.as_deref()) {
            (Some(id), _) => Some(super::emoji_img(id, r.emoji.animated, 48)),
            (None, Some(name)) => Some(twemoji_url(name)),
            _ => None,
        };
        // Over the chat (not cut to the row), but not over the rest of Patina.
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("super_reaction_bursts"));
        let painter = ui.ctx().layer_painter(layer).with_clip_rect(ui.clip_rect());
        super::super_reactions::paint(&painter, pos2(chip.rect.left() + 17.0, chip.rect.center().y), t, r, emoji.as_deref());
        ui.ctx().request_repaint();
    }

    /// How many super reaction bursts play at once (`None`: no limit).
    fn burst_limit(&self) -> Option<usize> {
        match self.plugins.enabled(plugins::plugins::super_reaction_tweaks::ID) {
            Some(e) => plugins::plugins::super_reaction_tweaks::playing_limit(&e.settings),
            None => Some(super::super_reactions::PLAYING_LIMIT),
        }
    }

    /// `burst`: the pill of its super reactions, in the emoji's colours.
    /// `avatars`: the WhoReacted plugin, after the count; with the one under
    /// the pointer.
    fn reaction_chip(&self, ui: &mut Ui, r: &Reaction, burst: bool, pop: Option<super::message_motion::Pop>, avatars: &[Reactor]) -> (Response, Option<usize>) {
        let font = FontId::new(14.0, egui::FontFamily::Name(crate::style::BOLD.into()));
        let count = if burst { r.bursts() } else { r.normals() };
        let galley = ui.painter().layout_no_wrap(count.to_string(), font, Color32::PLACEHOLDER);
        let p = pop.unwrap_or(super::message_motion::Pop::SHOWN);
        if pop.is_some() {
            ui.ctx().request_repaint();
        }
        // 16 px avatars overlapping by 4, 6 px after the count; the reactors
        // beyond them as a "+N" badge, as Discord's do.
        const AVATAR: f32 = 16.0;
        const STEP: f32 = 12.0;
        let badge_font = FontId::new(11.0, egui::FontFamily::Name(crate::style::BOLD.into()));
        let over = count.saturating_sub(avatars.len() as u32);
        let badge = (!avatars.is_empty() && over > 0).then(|| format!("+{over}"));
        let badge_w = badge.as_ref().map_or(0.0, |t| ui.painter().layout_no_wrap(t.clone(), badge_font.clone(), Color32::PLACEHOLDER).size().x + 10.0);
        let faces = if avatars.is_empty() { 0.0 } else { 6.0 + AVATAR + STEP * (avatars.len() - 1) as f32 + 4.0 + badge_w };
        let size = vec2(1.0 + 6.0 + 20.0 + 6.0 + ((galley.size().x + 6.0 + faces) * p.count).round() + 1.0, 30.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let grey = |a: u8| crate::style::rgba(151, 151, 159, a);
        let (fill, border, text_color) = if burst {
            let look = super::super_reactions::look(r, resp.hovered());
            (look.fill, look.edge, look.text)
        } else if r.me {
            let t = &self.theme;
            (t.accent_alpha(61), t.accent, t.brand_shade(Color32::from_rgb(185, 200, 255)))
        } else if resp.hovered() {
            (grey(41), grey(10), Color32::from_rgb(251, 251, 251))
        } else {
            (grey(31), Color32::TRANSPARENT, Color32::from_rgb(171, 172, 178))
        };
        ui.painter().rect(rect, 8.0, fill.gamma_multiply(p.pill), Stroke::new(1.0_f32, border.gamma_multiply(p.pill)));
        let icon = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(20.0, 20.0));
        let tint = Color32::WHITE.gamma_multiply(p.emoji);
        match (r.emoji.id, r.emoji.name.as_deref()) {
            (Some(id), _) => egui::Image::new(super::emoji_img(id, r.emoji.animated, 48)).tint(tint).paint_at(ui, icon),
            (None, Some(name)) => egui::Image::new(twemoji_url(name)).tint(tint).paint_at(ui, icon),
            _ => {}
        }
        let text_pos = pos2(icon.right() + 6.0, rect.center().y - galley.size().y / 2.0);
        let faces_left = text_pos.x + galley.size().x + 6.0;
        // (Cut to the pill while it widens for the count.)
        ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())).galley_with_override_text_color(text_pos, galley, text_color.gamma_multiply(p.count));
        let mut under = None;
        if !avatars.is_empty() {
            let mut face = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            face.set_clip_rect(rect.intersect(ui.clip_rect()));
            face.multiply_opacity(p.count);
            let pointer = resp.hover_pos();
            for (i, a) in avatars.iter().enumerate() {
                let at = Rect::from_min_size(pos2(faces_left + STEP * i as f32, rect.center().y - AVATAR / 2.0), vec2(AVATAR, AVATAR));
                egui::Image::new(a.avatar.as_str()).texture_options(super::SMOOTH).rounding(AVATAR / 2.0).paint_at(&face, at);
                // (The later ones are on top.)
                if pointer.is_some_and(|p| at.contains(p)) {
                    under = Some(i);
                }
            }
            if let Some(text) = &badge {
                // (Discord counts the reactors the avatars don't show.)
                let g = ui.painter().layout_no_wrap(text.clone(), badge_font, Color32::WHITE);
                let at = Rect::from_min_size(pos2(faces_left + AVATAR + STEP * (avatars.len() - 1) as f32 + 4.0, rect.center().y - 9.0), vec2(g.size().x + 10.0, 18.0));
                face.painter().rect_filled(at, 9.0, Color32::from_black_alpha(153));
                face.painter().galley(at.center() - g.size() / 2.0, g, Color32::WHITE);
            }
        }
        (resp.on_hover_cursor(CursorIcon::PointingHand), under)
    }

    /// Discord's reaction tooltip: the emoji, big, and who reacted with it
    /// ("Ana, Ben and 3 others reacted with :tada:").
    fn reactors_tooltip(&self, chip: Response, m: &Message, r: &Reaction, count: u32, burst: bool, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let name = r.emoji.name.clone().unwrap_or_default();
        let label = match r.emoji.id {
            Some(_) => format!(":{name}:"),
            None => crate::emoji::shortcode_of(&name).map(|n| format!(":{n}:")).unwrap_or_else(|| name.clone()),
        };
        // It stays while the pointer is on the reaction or on the card itself
        // (and the gap between), so the card can be clicked.
        let tip_id = egui::Id::new(("reactors_tip", m.id.0, &label, burst));
        let was: Option<Rect> = chip.ctx.data(|d| d.get_temp(tip_id));
        let pointer = chip.ctx.input(|i| i.pointer.hover_pos());
        let on_tip = was.zip(pointer).is_some_and(|(r, p)| r.expand2(vec2(0.0, 10.0)).contains(p));
        if !(chip.hovered() || on_tip) || self.context_menu.is_some() || self.reactions_dialog.is_some() {
            chip.ctx.data_mut(|d| d.remove::<Rect>(tip_id));
            return;
        }
        // (Who reacted is only worked out for the reaction under the pointer.)
        let guild = self.guild_of(m);
        let names: Option<Vec<String>> = match self.api_result(&reactors_tag(m.id, &r.emoji, count, burst)) {
            Some(Ok(v)) => v.as_array().map(|users| {
                users
                    .iter()
                    .filter_map(|u| {
                        let id = u["id"].as_str().and_then(|s| s.parse::<u64>().ok()).map(Id);
                        let nick = id.zip(guild).and_then(|(id, g)| self.store.members.get(&(g, id))).and_then(|i| i.nick.clone());
                        nick.or_else(|| u["global_name"].as_str().map(str::to_string)).or_else(|| u["username"].as_str().map(str::to_string))
                    })
                    .collect()
            }),
            _ => None,
        };
        let text = match names.as_deref() {
            Some([]) | None => label.clone(),
            Some(n) => {
                let others = (count as usize).saturating_sub(n.len());
                let who = match (n, others) {
                    ([a], 0) => a.clone(),
                    ([a, b], 0) => crate::i18n::trf("{a} and {b}", &[("a", a), ("b", b)]),
                    ([a, b, c], 0) => crate::i18n::trf("{a}, {b} and {c}", &[("a", a), ("b", b), ("c", c)]),
                    (n, 1) => crate::i18n::trf("{names} and 1 other", &[("names", &n.join(", "))]),
                    (n, k) => crate::i18n::trf("{names} and {k} others", &[("names", &n.join(", ")), ("k", &k)]),
                };
                crate::i18n::trf("{who} reacted with {label}", &[("who", &who), ("label", &label)])
            }
        };
        let image = match (r.emoji.id, r.emoji.name.as_deref()) {
            (Some(id), _) => Some(super::emoji_img(id, r.emoji.animated, 96)),
            (None, Some(n)) => Some(twemoji_url(n)),
            _ => None,
        };
        // Discord's card: surface-high, 4 px corners, 16 px padding, at most
        // 288 px wide, a 32 px emoji and the text 12 px after it; centred
        // above the reaction.
        let ctx = chip.ctx.clone();
        let area = egui::Area::new(tip_id)
            .order(egui::Order::Tooltip)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(chip.rect.center_top() - vec2(0.0, 8.0))
            .constrain(true)
            .show(&ctx, |ui| {
                Frame::none()
                    .fill(if t.gradient.is_some() { t.bg_floating } else { t.surface_high })
                    .stroke(Stroke::new(1.0_f32, t.border_subtle))
                    .rounding(4.0)
                    .inner_margin(Margin::same(16.0))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 8.0), blur: 16.0, spread: 0.0, color: Color32::from_black_alpha(60) })
                    .show(ui, |ui| {
                        ui.set_max_width(256.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            if let Some(url) = &image {
                                ui.add(egui::Image::new(url.as_str()).fit_to_exact_size(vec2(32.0, 32.0)));
                            }
                            ui.add(Label::new(RichText::new(&text).font(crate::style::medium(14.0)).color(t.text_normal)).wrap());
                        });
                    });
                // Clicking the card lists everyone (Discord's Reactions dialog).
                ui.interact(ui.min_rect(), tip_id.with("click"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked()
            });
        let rect = area.response.rect;
        ctx.data_mut(|d| d.insert_temp(tip_id, rect));
        if area.inner {
            actions.push(UiAction::OpenReactions { channel: m.channel_id, msg: m.id, emoji: r.emoji.clone() });
        }
    }

    /// The message's server (history messages don't say; their channel does).
    fn guild_of(&self, m: &Message) -> Option<Id> {
        m.guild_id.or_else(|| self.store.channels.get(&m.channel_id).and_then(|c| c.guild_id))
    }

    /// The author's roles here: from the message, else what Patina knows of them.
    fn author_roles(&self, m: &Message) -> Vec<Id> {
        if let Some(mem) = &m.member {
            return mem.roles.clone();
        }
        self.guild_of(m).and_then(|g| self.store.members.get(&(g, m.author.id))).map(|i| i.roles.clone()).unwrap_or_default()
    }

    /// `base` in the author's display-name font: the one they set for this
    /// server when they did, else their own.
    pub(super) fn author_font(&self, m: &Message, base: FontId) -> FontId {
        let own = m.member.as_ref().and_then(|mem| mem.display_name_styles.as_ref()).or_else(|| self.store.member_style(self.guild_of(m), m.author.id));
        match own {
            Some(style) => {
                let mut author = m.author.clone();
                author.display_name_styles = Some(style.clone());
                super::name_font(&author, base)
            }
            None => super::name_font(&m.author, base),
        }
    }

    /// A system message's line ("X started a call.") and the author's name in it.
    fn system_line(&self, m: &Message) -> Option<(String, String)> {
        if matches!(m.kind, 0 | 19 | 20 | 23) {
            return None;
        }
        let who = self.author_name(m);
        let line = system_text(m, &who)?;
        Some((if m.kind == 3 { call_text(m, &who, self.store.me_id()).0 } else { line }, who))
    }

    /// The message header's name, and with the ShowMeYourName plugin
    /// (Vencord's) the other name in brackets after it.
    fn header_names(&self, m: &Message) -> (String, Option<String>) {
        let name = self.author_name(m);
        match self.plugins.enabled(plugins::plugins::ui_plugins::SHOW_ME_YOUR_NAME_ID) {
            Some(p) => plugins::plugins::ui_plugins::shown_names(&p.settings.text("mode"), &name, &m.author.username),
            None => (name, None),
        }
    }

    /// Server nickname in a server, friend nickname in a DM, else display name.
    pub(super) fn author_name(&self, m: &Message) -> String {
        m.member
            .as_ref()
            .and_then(|mem| mem.nick.clone())
            .filter(|n| !n.is_empty())
            .or_else(|| self.store.nick_in(self.guild_of(m), Some(m.channel_id), m.author.id))
            .unwrap_or_else(|| m.author.display_name().to_string())
    }

    /// `<@id>`, `<#id>`, `<@&id>` and `<:emoji:id>` as Discord shows them in
    /// one-line previews: @name, #channel, @role, :emoji:.
    pub(super) fn plain_mentions(&self, m: &Message, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('<') {
            out.push_str(&rest[..start]);
            let tail = &rest[start..];
            let Some(end) = tail.find('>') else {
                out.push_str(tail);
                return out;
            };
            let inner = &tail[1..end];
            let id = |s: &str| s.parse::<u64>().ok().map(Id);
            let replaced = if let Some(r) = inner.strip_prefix("@&") {
                id(r).map(|r| format!("@{}", self.store.role_name(self.guild_of(m), r).unwrap_or_else(|| "deleted-role".into())))
            } else if let Some(u) = inner.strip_prefix("@!").or_else(|| inner.strip_prefix('@')) {
                id(u).map(|u| format!("@{}", self.user_name(m, u)))
            } else if let Some(c) = inner.strip_prefix('#') {
                id(c).map(|c| format!("#{}", self.store.channel_name(c)))
            } else if inner.starts_with(':') || inner.starts_with("a:") {
                inner.trim_start_matches("a").split(':').nth(1).map(|n| format!(":{n}:"))
            } else {
                None
            };
            match replaced {
                Some(r) => out.push_str(&r),
                None => out.push_str(&tail[..=end]),
            }
            rest = &tail[end + 1..];
        }
        out.push_str(rest);
        out
    }

    /// Is this spoiler open: clicked, or "Show spoiler content" says so
    /// (always, or on servers you moderate).
    pub(super) fn spoiler_shown(&self, key: (Id, usize)) -> bool {
        self.revealed.contains(&key)
            || match super::SPOILERS.load(std::sync::atomic::Ordering::Relaxed) {
                2 => true,
                1 => self.current_guild.is_some_and(|g| self.store.has_perm(g, 1 << 13)),
                _ => false,
            }
    }

    /// What a picture or video is hidden under until clicked: a spoiler
    /// (false) or, flagged by Discord as explicit, its sensitive-media cover
    /// (true; Accessibility's "always show spoilers" doesn't lift that one).
    pub(super) fn media_cover(&self, a: &Attachment) -> Option<bool> {
        if a.is_spoiler() && !self.spoiler_shown((a.id, 0)) {
            Some(false)
        } else if a.is_explicit() && !self.revealed.contains(&(a.id, 0)) {
            Some(true)
        } else {
            None
        }
    }

    /// The author's role colour as a dot beside the name (Accessibility →
    /// Role Colours → "Show role colours next to names"). With the plugins'
    /// BetterRoleDot, clicking it copies the colour.
    fn role_dot(&self, ui: &mut Ui, m: &Message) {
        if super::ROLE_COLORS.load(std::sync::atomic::Ordering::Relaxed) != 1 {
            return;
        }
        let roles = self.author_roles(m);
        if let Some(c) = self.store.role_color(self.guild_of(m), &roles) {
            let copy = self.plugins.enabled(plugins::plugins::better_role_dot::ID).is_some();
            let (r, resp) = ui.allocate_exact_size(vec2(10.0, 10.0), if copy { Sense::click() } else { Sense::hover() });
            ui.painter().circle_filled(r.center(), 5.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
            if copy && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                // The role's own colour, not the one saturation has changed.
                let raw = self.guild_of(m).and_then(|g| self.store.guilds.get(&g)).and_then(|g| {
                    g.guild.roles.iter().filter(|r| r.color != 0 && roles.contains(&r.id)).max_by_key(|r| r.position).map(|r| r.color)
                });
                ui.ctx().copy_text(plugins::plugins::better_role_dot::color_hex(raw.unwrap_or(c)));
            }
        }
    }

    /// The ViewRaw plugin: the message's text as written and its data, each
    /// in a box of its own with a copy button.
    pub(super) fn view_raw_ui(&mut self, ctx: &egui::Context) {
        let Some((content, json)) = self.view_raw.as_ref() else { return };
        let t = self.theme.clone();
        let mut copied = None;
        let closed = super::guild_menu::dialog(ctx, &t, "View Raw", None, 560.0, |ui| {
            let max = (ctx.screen_rect().height() * 0.3).max(120.0);
            for (i, (heading, text, copy)) in [("Content", content, "Copy Content"), ("Message Data", json, "Copy Message JSON")].into_iter().enumerate() {
                if text.is_empty() {
                    continue;
                }
                ui.label(bold(crate::i18n::tr(heading)).size(12.0).color(t.header_secondary));
                ui.add_space(6.0);
                Frame::none().fill(t.bg_secondary).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                    ScrollArea::vertical().id_salt(("view_raw", i)).max_height(max).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(Label::new(RichText::new(text.as_str()).monospace().size(13.0).color(t.text_normal)).selectable(true).wrap());
                    });
                });
                ui.add_space(8.0);
                if ui.button(crate::i18n::tr(copy)).clicked() {
                    copied = Some(text.clone());
                }
                ui.add_space(16.0);
            }
        });
        if let Some(text) = copied {
            ctx.copy_text(text);
            self.toast(crate::i18n::tr("Copied!"), false);
        }
        if closed {
            self.view_raw = None;
        }
    }

    /// The FriendInvites plugin: Discord's answer to the last command, shown
    /// to you only (where Vencord posts a message only you see), with a
    /// copy button.
    pub(super) fn friend_invites_ui(&mut self, ctx: &egui::Context) {
        let Some(text) = self.friend_invites.as_ref() else { return };
        let t = self.theme.clone();
        let mut copied = None;
        let closed = super::guild_menu::dialog(ctx, &t, "Friend Invites", None, 520.0, |ui| {
            Frame::none().fill(t.bg_secondary).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(Label::new(RichText::new(text.as_str()).size(14.0).color(t.text_normal)).selectable(true).wrap());
            });
            ui.add_space(8.0);
            if text.contains("discord.gg/") && ui.button(crate::i18n::tr("Copy")).clicked() {
                copied = Some(text.lines().filter_map(|l| l.split(" · ").next()).map(|l| format!("https://{l}")).collect::<Vec<_>>().join("\n"));
            }
        });
        if let Some(text) = copied {
            ctx.copy_text(text);
            self.toast(crate::i18n::tr("Copied!"), false);
        }
        if closed {
            self.friend_invites = None;
        }
    }

    /// The EditUsers plugin: the edit of one person, saved to the plugin's
    /// settings (Reset removes it).
    pub(super) fn edit_user_ui(&mut self, ctx: &egui::Context) {
        let Some((user, mut draft)) = self.edit_user.take() else { return };
        let t = self.theme.clone();
        let who = self.store.users.get(&user).map_or_else(|| user.to_string(), |u| u.username.clone());
        let (mut save, mut reset) = (false, false);
        let closed = super::guild_menu::dialog(ctx, &t, "Edit User", None, 440.0, |ui| {
            ui.label(RichText::new(&who).size(14.0).color(t.text_muted));
            ui.add_space(8.0);
            for (label, hint, value) in [
                ("Username", "", &mut draft.username),
                ("Display Name", "", &mut draft.global_name),
                ("Avatar URL", "https://", &mut draft.avatar_url),
                ("Banner URL", "https://", &mut draft.banner_url),
            ] {
                ui.label(bold(crate::i18n::tr(label)).size(12.0).color(t.header_secondary));
                let mut text = value.clone().unwrap_or_default();
                if ui.add(egui::TextEdit::singleline(&mut text).hint_text(hint).desired_width(f32::INFINITY)).changed() {
                    *value = (!text.is_empty()).then_some(text);
                }
                ui.add_space(8.0);
            }
            ui.checkbox(&mut draft.disable_nicks, crate::i18n::tr("Disable nicknames"));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                save = ui.button(crate::i18n::tr("Save")).clicked();
                reset = ui.button(crate::i18n::tr("Reset")).clicked();
            });
        });
        if save || reset {
            let index = self.plugins.entries().iter().position(|e| e.meta.id == plugins::plugins::edit_users::ID);
            if let (Some(i), Some(e)) = (index, self.plugins.enabled(plugins::plugins::edit_users::ID)) {
                let json = plugins::plugins::edit_users::with_override(&e.settings, user, if reset { Default::default() } else { draft });
                self.plugins.set_setting(i, "users", plugins::SettingValue::Text(json));
                self.sync_plugins();
            }
            return;
        }
        if !closed {
            self.edit_user = Some((user, draft));
        }
    }

    /// The UserMessagesPronouns plugin: " • they/them" after the author's
    /// name, from a profile Patina already has.
    fn pronouns_label(&self, ui: &mut Ui, m: &Message) {
        let Some(p) = self.plugins.enabled(plugins::plugins::user_messages_pronouns::ID) else { return };
        if m.author.bot || (!p.settings.bool("showSelf") && self.store.me_id() == Some(m.author.id)) {
            return;
        }
        let guild = self.guild_of(m);
        let profile = |g| self.profiles.get(&(m.author.id, g)).and_then(|r| r.as_ref().ok());
        let Some(pronouns) = profile(guild).or_else(|| profile(None)).and_then(|pr| pr.pronouns()) else { return };
        let text = format!("• {}", plugins::plugins::user_messages_pronouns::format(&p.settings, pronouns));
        ui.label(RichText::new(text).font(crate::style::medium(12.0)).color(self.theme.text_muted));
    }

    /// The ShowTimeoutDuration plugin: a timeout icon after the name of someone
    /// timed out in this server, with the time left beside it or in its tooltip.
    fn timeout_badge(&self, ui: &mut Ui, m: &Message) {
        use plugins::plugins::show_timeout_duration as timeout;
        let Some(p) = self.plugins.enabled(timeout::ID) else { return };
        let Some(until) = self.store.timeout_until(self.guild_of(m), m.author.id) else { return };
        let Some(left) = timeout::remaining(until, chrono::Utc::now().timestamp()) else { return };
        let t = &self.theme;
        let (rect, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        let (centre, r) = (rect.center(), 5.5);
        let stroke = Stroke::new(1.5_f32, t.danger);
        ui.painter().circle_stroke(centre, r, stroke);
        ui.painter().line_segment([centre, centre - vec2(0.0, r - 2.0)], stroke);
        ui.painter().line_segment([centre, centre + vec2(r - 2.5, 0.0)], stroke);
        if timeout::inline(&p.settings) {
            resp.on_hover_text(crate::i18n::tr("Timed out"));
            ui.label(RichText::new(left).font(crate::style::medium(12.0)).color(t.danger));
        } else {
            resp.on_hover_text(crate::i18n::trf("Timeout ends in {left}", &[("left", &left)]));
        }
        // (The time left counts down.)
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// The MessageLatency plugin: a clock after the time of a message that
    /// took a while to send, with how long in its tooltip.
    fn latency_clock(&self, ui: &mut Ui, m: &Message) {
        let Some(p) = self.plugins.enabled(plugins::plugins::message_latency::ID) else { return };
        let mine = self.store.me_id() == Some(m.author.id);
        if m.author.bot || m.meta.pending || (mine && p.settings.bool("ignoreSelf")) {
            return;
        }
        let nonce = match m.nonce.as_ref() {
            Some(serde_json::Value::String(s)) => s.parse().ok(),
            Some(serde_json::Value::Number(n)) => n.as_u64(),
            _ => None,
        };
        let Some(d) = nonce.and_then(|n| plugins::plugins::message_latency::delay(&p.settings, m.id.0, n)) else { return };
        let (rect, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        let c = Color32::from_rgb(0xf0, 0xb2, 0x32);
        let (centre, r) = (rect.center(), 5.5);
        let stroke = Stroke::new(1.5_f32, c);
        ui.painter().circle_stroke(centre, r, stroke);
        ui.painter().line_segment([centre, centre - vec2(0.0, r - 2.0)], stroke);
        ui.painter().line_segment([centre, centre + vec2(r - 2.5, 0.0)], stroke);
        let mut tip = crate::i18n::trf("This message was sent with a delay of {delay}.", &[("delay", &plugins::plugins::message_latency::describe(d.ms))]);
        if d.kotlin {
            tip.push_str(&format!("\n{}", crate::i18n::tr("It was sent from an old Discord Android client.")));
        }
        resp.on_hover_text(tip);
    }

    pub(super) fn name_color(&self, m: &Message) -> Color32 {
        let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
        let guild = self.guild_of(m);
        if let Some(p) = self.plugins.enabled(plugins::plugins::irc_colors::ID) {
            // (The role colour only matters with "Only people without a colour".)
            let coloured = p.settings.bool("applyColorOnlyToUsersWithoutColor") && self.store.role_color(guild, &self.author_roles(m)).is_some();
            if plugins::plugins::irc_colors::applies(&p.settings, coloured, guild.is_none(), false) {
                let [r, g, b] = plugins::plugins::irc_colors::colour(m.author.id.0, p.settings.number("lightness"));
                return Color32::from_rgb(r, g, b);
            }
        }
        let shown = match super::ROLE_COLORS.load(std::sync::atomic::Ordering::Relaxed) {
            0 => true,
            // The BetterRoleDot plugin can colour names beside the dot.
            1 => self.plugins.enabled(plugins::plugins::better_role_dot::ID).is_some_and(|e| e.settings.bool(plugins::plugins::better_role_dot::BOTH_STYLES)),
            _ => false,
        };
        if !shown {
            return self.theme.header_primary;
        }
        // Discord's chat: the role colour, else plain white (a Nitro name
        // style only lends its font here; its colours are for profiles).
        self.store.role_color(guild, &self.author_roles(m)).map(rgb).unwrap_or(self.theme.header_primary)
    }

    /// Chat Message Display → Compact: the time, the name and the text on one
    /// line, with no avatar column (a small avatar with "Show user avatars").
    fn compact_row(&self, ui: &mut Ui, m: &Message, color: Color32, forced: bool, editing: &mut Option<EditState>, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(8.0);
            let line = (text_px() * 1.375).round();
            let (time, _) = ui.allocate_exact_size(vec2(54.0, line), Sense::hover());
            ui.painter().text(time.right_center(), Align2::RIGHT_CENTER, super::short_time(&m.timestamp), FontId::proportional(11.0), t.text_muted);
            let open_profile = |resp: &Response, actions: &mut Vec<UiAction>| {
                if m.kind == 24 {
                    return;
                }
                if resp.hovered() && m.webhook_id.is_none() {
                    self.profiles_wanted.borrow_mut().push((m.author.id, self.guild_of(m)));
                }
                if resp.clicked() {
                    let at = resp.interact_pointer_pos().unwrap_or(resp.rect.right_top());
                    actions.push(UiAction::OpenProfile { user: Box::new(m.author.clone()), guild: self.guild_of(m), pos: at + vec2(12.0, -40.0) });
                }
                self.author_menu(m, self.guild_of(m), resp, actions);
            };
            if is_system(m) {
                let (rect, _) = ui.allocate_exact_size(vec2(20.0, line), Sense::hover());
                let kind = if m.kind == 3 && call_text(m, "", self.store.me_id()).1 { MISSED_CALL } else { m.kind };
                system_icon(ui, t, kind, rect);
            } else {
                if super::COMPACT_AVATARS.load(std::sync::atomic::Ordering::Relaxed) {
                    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, line), Sense::click());
                    paint_avatar(ui, Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), Some(m.author.avatar_or_default(32)), m.display_name());
                    open_profile(&resp.on_hover_cursor(CursorIcon::PointingHand), actions);
                }
                let name_font = self.author_font(m, crate::style::medium(text_px()));
                let (shown, also) = self.header_names(m);
                let name = ui
                    .add(Label::new(RichText::new(shown).font(name_font).color(self.name_color(m))).selectable(false).sense(Sense::click()))
                    .on_hover_cursor(CursorIcon::PointingHand);
                open_profile(&name, actions);
                if let Some(also) = also {
                    ui.label(RichText::new(format!("({also})")).size(text_px() * 0.85).color(t.text_muted));
                }
                self.pronouns_label(ui, m);
                self.role_dot(ui, m);
                self.timeout_badge(ui, m);
                super::bot_badge(ui, t, &m.author);
                self.op_badge(ui, m);
                if self.plugins.enabled("PlatformIndicators").is_some_and(|e| e.settings.bool("messages")) {
                    if let Some(cs) = self.store.client_status_of(m.author.id) {
                        super::platform_indicators_ui(ui, cs);
                    }
                }
                self.latency_clock(ui, m);
            }
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 24.0).max(100.0));
                ui.spacing_mut().item_spacing.y = 3.0;
                self.message_body(ui, m, color, forced, editing, actions);
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn message_row(
        &self,
        ui: &mut Ui,
        m: &Message,
        grouped: bool,
        me: Option<Id>,
        prev_toolbar: Option<(Id, Rect)>,
        editing: &mut Option<EditState>,
        actions: &mut Vec<UiAction>,
    ) {
        let t = &self.theme;
        let top = ui.cursor().top();
        let bg = ui.painter().add(Shape::Noop);
        // Discord: each message padded 2 px top and bottom, 17 px more above
        // a group (the trailing gap below is the list's 3 px item spacing).
        // (The 16 px is Accessibility → Space Between Message Groups.)
        let compact = super::COMPACT.load(std::sync::atomic::Ordering::Relaxed);
        let pad = if compact { 1.0 } else { 2.0 };
        ui.add_space(if grouped { pad } else { pad + f32::from_bits(super::GROUP_SPACING.load(std::sync::atomic::Ordering::Relaxed)) });
        // (Compact: every message has its time and name, grouped or not.)
        let grouped = grouped && !compact;
        let full_w = ui.available_width();
        let left = ui.max_rect().left();

        let deleted_text = m.meta.deleted && m.meta.deleted_style == DeletedStyle::Text;
        let (color, forced) = if deleted_text {
            (t.danger, true)
        } else if m.meta.pending || m.meta.failed {
            (t.text_muted, true)
        } else {
            (t.text_normal, false)
        };

        // Reply preview, joined to the avatar by Discord's curved "spine".
        if m.kind == 19 {
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(if compact { 64.0 } else { 72.0 });
                // (A reply only you can see names its message without carrying it.)
                let ref_id = m.message_reference.as_ref().and_then(|x| x.message_id);
                // (the ValidReply plugin: or the one Discord sent when it was hovered.)
                let valid_reply = self.plugins.enabled(plugins::plugins::valid_reply::ID).is_some();
                let referenced = m
                    .referenced_message
                    .as_deref()
                    .or_else(|| ref_id.and_then(|id| self.store.message(m.channel_id, id)))
                    .or_else(|| ref_id.filter(|_| valid_reply).and_then(|id| self.valid_replies.get(&id)));
                match referenced {
                    Some(r) => {
                        // The ReplyTimestamp plugin: when it was sent, as Discord's compact
                        // timestamp (just the time on the reply's own day), dated in its tooltip.
                        if self.plugins.enabled(reply_timestamp::ID).is_some() {
                            let how = if reply_timestamp::same_day(&r.timestamp, &m.timestamp) { Shown::Format(Format::Time) } else { Shown::Relative(Relative::Calendar) };
                            ui.add(Label::new(RichText::new(&*crate::dates::cached_iso(&r.timestamp, how)).font(crate::style::medium(12.0)).color(t.text_muted)).selectable(false))
                                .on_hover_ui(|ui| {
                                    ui.label(&*crate::dates::cached_iso(&r.timestamp, Shown::Format(Format::FullDateTime)));
                                });
                            ui.add_space(4.0);
                        }
                        let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        paint_avatar(ui, rect, Some(r.author.avatar_or_default(32)), r.display_name());
                        // "@name" only when the reply pinged its author, like Discord.
                        let pinged = m.mentions.iter().any(|u| u.id == r.author.id);
                        let rname = self.author_name(r);
                        let label = if pinged { format!("@{rname}") } else { rname };
                        let name = ui
                            .add(Label::new(RichText::new(label).font(self.author_font(r, crate::style::medium(14.0))).color(self.name_color(r).gamma_multiply(0.64))).selectable(false).sense(Sense::click()))
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if name.clicked() {
                            let at = name.interact_pointer_pos().unwrap_or(name.rect.right_top());
                            actions.push(UiAction::OpenProfile { user: Box::new(r.author.clone()), guild: self.guild_of(m), pos: at + vec2(12.0, -40.0) });
                        }
                        if let Some((tag, badge)) = r.author.server_tag() {
                            if let (Some(pos), Some(guild)) = (self.tag_chip(ui, &tag, badge), r.author.server_tag_guild()) {
                                actions.push(UiAction::OpenTag { guild, pos });
                            }
                        }
                        // A GIF / picture link (hidden in the message itself), an
                        // attachment or a sticker: Discord's italic placeholder and
                        // its picture icon, never the bare link.
                        let placeholder = reply_placeholder(r);
                        let snippet: String = match placeholder {
                            Some(p) => p.to_string(),
                            None => self.plain_mentions(r, r.content.lines().next().unwrap_or("")).chars().take(140).collect(),
                        };
                        // Like Discord: clicking the quoted line jumps to the original
                        // (and flashes it); the text brightens on hover.
                        let hovered = ui.rect_contains_pointer(ui.available_rect_before_wrap().with_max_y(ui.cursor().top() + 20.0));
                        let quote_color = if hovered { t.header_primary } else { t.text_normal };
                        let mut quote = RichText::new(snippet).size(14.0).color(quote_color);
                        if placeholder.is_some() {
                            quote = quote.family(crate::style::markup_family(false, true));
                        }
                        // (Not selectable: a selectable label takes the press as the
                        // start of a text selection, and the slightest movement as a
                        // drag, which swallowed the click that jumps.)
                        let mut jump = ui.add(Label::new(quote).truncate().selectable(false).sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand);
                        if placeholder.is_some() {
                            let pic = ui
                                .add(Label::new(RichText::new("\u{E8B9}").font(icon_font(14.0)).color(quote_color)).selectable(false).sense(Sense::click()))
                                .on_hover_cursor(CursorIcon::PointingHand);
                            jump = jump.union(pic);
                        }
                        if jump.clicked() {
                            let target = m.message_reference.as_ref().and_then(|x| x.message_id).unwrap_or(r.id);
                            actions.push(UiAction::JumpTo { channel: m.channel_id, msg: target });
                        }
                    }
                    None => {
                        let gone = ui.label(RichText::new(crate::i18n::tr("Original message was deleted")).family(crate::style::markup_family(false, true)).size(14.0).color(t.text_muted));
                        if let Some(msg) = ref_id.filter(|_| valid_reply && gone.hovered()) {
                            let channel = m.message_reference.as_ref().and_then(|x| x.channel_id).unwrap_or(m.channel_id);
                            actions.push(UiAction::FetchReply { channel, msg });
                        }
                    }
                }
            });
            let r = row.response.rect;
            let (x0, x1, y_mid, y_end, rad) = (left + 36.0, left + 68.0, r.center().y, r.bottom() + 4.0, 6.0);
            let mut pts = vec![pos2(x0, y_end), pos2(x0, y_mid + rad)];
            for k in 1..=6 {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 / 6.0;
                pts.push(pos2(x0 + rad - rad * a.cos(), y_mid + rad - rad * a.sin()));
            }
            pts.push(pos2(x1, y_mid));
            if !compact {
                ui.painter().add(Shape::line(pts, Stroke::new(2.0_f32, t.interactive_muted)));
            }
        }

        if compact {
            self.compact_row(ui, m, color, forced, editing, actions);
        } else {
        // (The avatar column's middle: a grouped message has no avatar, but
        // its thread still gets the spine.)
        let (mut avatar, mut spine_x, mut thread_card) = (None, None, None);
        ui.horizontal_top(|ui| {
            ui.add_space(16.0);
            let open_profile = |resp: &Response, actions: &mut Vec<UiAction>| {
                // AutoMod alerts come from Discord's system "user": no profile.
                if m.kind == 24 {
                    return;
                }
                // Hovering a name / avatar fetches the profile ahead of the click.
                if resp.hovered() && m.webhook_id.is_none() {
                    self.profiles_wanted.borrow_mut().push((m.author.id, self.guild_of(m)));
                }
                if resp.clicked() {
                    let at = resp.interact_pointer_pos().unwrap_or(resp.rect.right_top());
                    actions.push(UiAction::OpenProfile { user: Box::new(m.author.clone()), guild: self.guild_of(m), pos: at + vec2(12.0, -40.0) });
                }
                self.author_menu(m, self.guild_of(m), resp, actions);
            };
            let system = is_system(m);
            if grouped {
                let (gutter, _) = ui.allocate_exact_size(vec2(40.0, 1.0), Sense::hover());
                spine_x = Some(gutter.center().x);
            } else if system {
                // The gutter icon, level with the 22 px line.
                let (rect, _) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::hover());
                let kind = if m.kind == 3 && call_text(m, "", self.store.me_id()).1 { MISSED_CALL } else { m.kind };
                system_icon(ui, t, kind, rect);
            } else {
                let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                avatar = Some(rect);
                spine_x = Some(rect.center().x);
                // Like Discord: an animated avatar and decoration play while the
                // message is hovered (last frame's hover: the row's size isn't
                // known until it's laid out).
                let frame = ui.ctx().cumulative_pass_nr();
                let playing = ui.data(|d| d.get_temp::<(Id, u64)>(egui::Id::new("chat_hover_msg"))).is_some_and(|(id, f)| id == m.id && f + 2 >= frame);
                paint_avatar(ui, rect, Some(super::avatar_uri(&m.author, 80, playing)), m.display_name());
                if let Some(deco) = super::decoration_uri(&m.author, playing) {
                    egui::Image::new(deco).paint_at(ui, rect.expand(rect.width() * 0.1));
                }
                open_profile(&resp.on_hover_cursor(CursorIcon::PointingHand), actions);
            }
            // Discord's text starts 72 px in: 16 + 40 + 16 (the row's 8 px item
            // spacing is half of that last gap).
            ui.add_space(16.0 - ui.spacing().item_spacing.x);
            ui.vertical(|ui| {
                ui.set_max_width((full_w - 72.0 - 24.0).max(100.0));
                ui.spacing_mut().item_spacing.y = 3.0;
                if !grouped && !system {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        // Their Nitro display-name font (Discord's chat shows the font
                        // with the role colour; the effects are for profiles).
                        let name_font = self.author_font(m, crate::style::medium(text_px()));
                        let (shown, also) = self.header_names(m);
                        let name = ui
                            .add(Label::new(RichText::new(shown).font(name_font).color(self.name_color(m))).sense(Sense::click()))
                            .on_hover_cursor(CursorIcon::PointingHand);
                        open_profile(&name, actions);
                        if let Some(also) = also {
                            ui.label(RichText::new(format!("({also})")).size(text_px() * 0.85).color(self.theme.text_muted));
                        }
                        self.pronouns_label(ui, m);
                        self.role_dot(ui, m);
                        if let Some((tag, badge)) = m.author.server_tag() {
                            if let (Some(pos), Some(guild)) = (self.tag_chip(ui, &tag, badge), m.author.server_tag_guild()) {
                                actions.push(UiAction::OpenTag { guild, pos });
                            }
                        }
                        if let Some(url) = self.store.role_icon(self.guild_of(m), &self.author_roles(m)) {
                            // Discord's card waits a moment beside the badge.
                            let role = self.guild_of(m).and_then(|g| self.store.guilds.get(&g)).and_then(|gs| {
                                self.author_roles(m).iter().find_map(|rid| gs.guild.roles.iter().find(|r| r.icon.is_some() && r.id == *rid))
                            });
                            match role {
                                Some(role) => {
                                    let (rect, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                                    egui::Image::new(&url).fit_to_exact_size(vec2(20.0, 20.0)).paint_at(ui, rect);
                                    let now = ui.input(|i| i.time);
                                    let key = egui::Id::new(("role_hover", role.id.0));
                                    if resp.hovered() {
                                        let start = ui.ctx().data(|d| d.get_temp::<f64>(key)).unwrap_or(now);
                                        ui.ctx().data_mut(|d| d.insert_temp(key, start));
                                        if now - start > 0.5 && ui.ctx().data(|d| d.get_temp::<(Id, Id, Pos2)>(Self::role_open_id())).is_none() {
                                            ui.ctx().data_mut(|d| d.insert_temp(Self::role_open_id(), (self.guild_of(m).unwrap_or_default(), role.id, rect.right_top() + vec2(8.0, 0.0))));
                                        }
                                    } else {
                                        ui.ctx().data_mut(|d| d.remove::<f64>(key));
                                    }
                                }
                                None => {
                                    ui.add(egui::Image::new(url).fit_to_exact_size(vec2(20.0, 20.0)));
                                }
                            }
                        }
                        self.timeout_badge(ui, m);
                        super::bot_badge(ui, t, &m.author);
                        self.op_badge(ui, m);
                        if self.plugins.enabled("PlatformIndicators").is_some_and(|e| e.settings.bool("messages")) {
                            if let Some(cs) = self.store.client_status_of(m.author.id) {
                                super::platform_indicators_ui(ui, cs);
                            }
                        }
                        if let Some((ch, tip)) = self.voice_indicator(m.author.id, "showInMessages") {
                            let speaker = ui.add(Label::new(RichText::new(icon::VOICE).font(icon_font(14.0)).color(t.text_muted)).selectable(false).sense(Sense::click()));
                            if speaker.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                                actions.push(UiAction::SelectChannel(ch));
                            }
                        }
                        // ShowHiddenThings: the author's timeout, from the message's
                        // member object or the one Patina keeps.
                        let until = m.member.as_ref().and_then(|p| p.communication_disabled_until.as_deref()).and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|t| t.timestamp()).or_else(|| self.store.timeout_until(m.guild_id, m.author.id));
                        if let Some(tip) = until.and_then(|u| self.timeout_tip(u)) {
                            ui.add(Label::new(RichText::new(icon::SHIELD).font(icon_font(14.0)).color(t.danger)).selectable(false)).on_hover_text(tip);
                        }
                        ui.add_space(2.0);
                        ui.label(RichText::new(&*format_timestamp(&m.timestamp)).font(crate::style::medium(12.0)).color(t.text_muted));
                        self.latency_clock(ui, m);
                    });
                    // Discord's header line is 22 px: the text follows 2 px sooner.
                    ui.add_space(-2.0);
                }
                thread_card = self.message_body(ui, m, color, forced, editing, actions);
            });
        });
        // Discord's spine down into the thread's card: from where the
        // message's accessories begin, below the avatar if there is one.
        if let (Some(x0), Some((accessories_top, card))) = (spine_x, thread_card) {
            let top = avatar.map_or(accessories_top, |av: Rect| accessories_top.max(av.bottom() + 4.0));
            let (y_mid, rad) = (card.center().y, 6.0);
            let mut pts = vec![pos2(x0, top.min(y_mid - rad)), pos2(x0, y_mid - rad)];
            for k in 1..=6 {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 / 6.0;
                pts.push(pos2(x0 + rad - rad * a.cos(), y_mid - rad + rad * a.sin()));
            }
            pts.push(pos2(card.left() - 4.0, y_mid));
            ui.painter().add(Shape::line(pts, Stroke::new(2.0_f32, self.theme.interactive_muted)));
        }
        }

        // Hover background, deleted overlay, hover time and toolbar.
        let rect = Rect::from_min_max(pos2(left, top), pos2(ui.max_rect().right(), ui.cursor().top()));
        // The toolbar sticks out above its message, so while the pointer is on
        // last frame's toolbar, its message keeps the hover.
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let on_toolbar = match (prev_toolbar, pointer) {
            (Some((_, bar)), Some(p)) => bar.contains(p),
            _ => false,
        };
        let hovered = self.context_menu.is_none()
            && if on_toolbar {
                prev_toolbar.is_some_and(|(id, _)| id == m.id)
            } else {
                ui.rect_contains_pointer(rect)
            };
        // Highlighted like Discord: you, @everyone / @here, or one of your roles.
        // (A message loaded from history carries no guild_id: from its channel.)
        let my_roles = self.guild_of(m).and_then(|g| self.store.my_roles.get(&g));
        let mentions_me = me.is_some_and(|me| m.mentions.iter().any(|u| u.id == me))
            || m.mention_everyone
            || my_roles.is_some_and(|r| m.mention_roles.iter().any(|id| r.contains(id)));
        // The MessageSelect plugin: a circle beside the message while Ctrl +
        // Shift is held (and on the checked ones after), the row one big button.
        let picked = self.picked_msgs.0 == m.channel_id && self.picked_msgs.1.contains(&m.id);
        if self.picking {
            // Added last, so it's above the row's own links, names and pictures.
            let pick = ui.interact(rect, egui::Id::new(("pick_msg", m.id)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
            if pick.clicked() {
                actions.push(UiAction::PickMessage { channel: m.channel_id, msg: m.id });
            }
        }
        if self.picking || picked {
            // On the first line; on a message taller than the view, it stays
            // in sight while the message does.
            let first = top + if grouped { 13.0 } else { 29.0 };
            let y = first.max(ui.clip_rect().top() + 16.0).min((rect.bottom() - 13.0).max(first));
            let c = pos2(rect.right() - 28.0, y);
            if picked {
                ui.painter().circle_filled(c, 10.0, t.accent);
                let tick = vec![c + vec2(-4.5, 0.5), c + vec2(-1.5, 3.5), c + vec2(4.5, -3.0)];
                ui.painter().add(Shape::line(tick, Stroke::new(2.0_f32, Color32::WHITE)));
            } else {
                let ring = if hovered { t.header_primary } else { t.interactive_muted };
                ui.painter().circle_stroke(c, 9.0, Stroke::new(2.0_f32, ring));
            }
        }
        let mut fill = Color32::TRANSPARENT;
        if picked {
            fill = t.accent.gamma_multiply(0.12);
        } else if m.meta.deleted && m.meta.deleted_style == DeletedStyle::Overlay {
            fill = t.danger.gamma_multiply(0.15);
        } else if mentions_me {
            fill = t.bg_mentioned;
        } else if hovered {
            fill = t.bg_message_hover;
        }
        ui.painter().set(bg, Shape::rect_filled(rect, 0.0, fill));
        if mentions_me {
            ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(2.0, rect.height())), 0.0, Color32::from_rgb(0xf0, 0xb2, 0x32));
        }

        if hovered {
            let frame = ui.ctx().cumulative_pass_nr();
            ui.data_mut(|d| d.insert_temp(egui::Id::new("chat_hover_msg"), (m.id, frame)));
            if grouped {
                ui.painter().text(
                    pos2(rect.left() + 36.0, top + 12.0),
                    Align2::CENTER_CENTER,
                    short_time(&m.timestamp),
                    FontId::proportional(10.5),
                    t.text_muted,
                );
            }
            // Painted + interacted by hand: `ui.put` would move the layout
            // cursor back up and make the following messages overlap.
            // (Not while picking messages: it would sit on the circle.)
            if !self.picking && !picked && self.message_preview.as_ref().is_none_or(|p| p.id != m.id) {
                self.hover_toolbar_ui(ui, m, rect, me, actions);
            }
            // (Not when the author's name / avatar took it for the member menu.)
            if ui.input(|i| i.pointer.secondary_clicked()) && !actions.iter().any(|a| matches!(a, UiAction::MemberMenu { .. })) {
                let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or(rect.center());
                actions.push(UiAction::OpenContext { channel: m.channel_id, msg: m.id, pos });
            }
            // Discord's Alt + click: unread from this message. Not on what takes
            // clicks itself (links, buttons, names, pictures: the pointing hand),
            // nor with Ctrl (AltGr) or Shift held.
            let alt_click = ui.input(|i| {
                let k = i.modifiers;
                i.pointer.primary_clicked() && k.alt && !k.ctrl && !k.shift && !k.command
            });
            if alt_click
                && !on_toolbar
                && !m.meta.deleted
                && !m.meta.pending
                && !m.meta.failed
                && ui.ctx().output(|o| o.cursor_icon) != CursorIcon::PointingHand
            {
                actions.push(UiAction::MarkUnreadFrom { channel: m.channel_id, msg: m.id });
            }
            // The MessageClickActions plugin. Not on links, buttons and the like, nor
            // in the message's own edit box.
            let live = !m.meta.deleted && !m.meta.pending && !m.meta.failed;
            if let Some(p) = self.plugins.enabled(plugins::plugins::message_click_actions::ID).filter(|_| {
                live && !on_toolbar && editing.as_ref().is_none_or(|e| e.msg != m.id) && ui.ctx().output(|o| o.cursor_icon) != CursorIcon::PointingHand
            }) {
                use plugins::plugins::message_click_actions::{double_click, DoubleClick};
                let (delete, double, modifier) = ui.input(|i| {
                    (i.pointer.primary_clicked() && i.key_down(Key::Backspace), i.pointer.button_double_clicked(egui::PointerButton::Primary), i.modifiers.shift || i.modifiers.command)
                });
                let mine = Some(m.author.id) == me;
                if delete && p.settings.bool("enableDeleteOnClick") && (mine || self.moderates(m.channel_id)) {
                    actions.push(UiAction::Delete { channel: m.channel_id, msg: m.id });
                } else if double {
                    match double_click(&p.settings, mine && editable(m), modifier) {
                        DoubleClick::Edit => actions.push(UiAction::StartEdit { channel: m.channel_id, msg: m.id }),
                        DoubleClick::Reply if is_regular(m) => actions.push(UiAction::Reply { channel: m.channel_id, msg: m.id }),
                        _ => {}
                    }
                }
            }
        }
    }

    /// AutoMod's messages (type 24), drawn like Discord's: a raid alert card
    /// ("Unusual Mention Activity Detected", what it did, Remove
    /// Restrictions / Configure Settings), or "AutoMod has blocked a message"
    /// with the blocked text and the rule. False if it isn't one Patina knows.
    fn automod_ui(&self, ui: &mut Ui, m: &Message, actions: &mut Vec<UiAction>) -> bool {
        let t = &self.theme;
        let Some(e) = m.embeds.first() else { return false };
        let field = |name: &str| e.fields.iter().find(|f| f.name == name).map(|f| f.value.as_str()).filter(|v| !v.is_empty());
        let guild = self.guild_of(m);
        let card = |ui: &mut Ui, add: &mut dyn FnMut(&mut Ui)| {
            Frame::none().fill(t.bg_secondary).stroke(Stroke::new(1.0_f32, t.border_subtle)).rounding(8.0).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(520.0));
                ui.spacing_mut().item_spacing.y = 4.0;
                add(ui);
            });
        };
        match e.kind.as_deref() {
            Some("auto_moderation_notification") => {
                let kind = field("notification_type").unwrap_or("");
                let (title, body) = match kind {
                    "mention_raid" => (crate::i18n::tr("Unusual Mention Activity Detected"), crate::i18n::tr("We're restricting some messages due to a potential mention raid.")),
                    "raid" | "join_raid" => (crate::i18n::tr("Unusual Join Activity Detected"), crate::i18n::tr("We've noticed a lot of new members joining at once. This may be a raid.")),
                    "dm_raid" => (crate::i18n::tr("Unusual DM Activity Detected"), crate::i18n::tr("We've noticed members of this server sending a lot of DMs. This may be spam.")),
                    "activity_alerts_enabled" => (crate::i18n::tr("Activity Alerts Enabled"), crate::i18n::tr("AutoMod will post here when it notices unusual activity in the server.")),
                    "interaction_blocked" => (crate::i18n::tr("Interaction Blocked"), crate::i18n::tr("AutoMod blocked an app's response in this server.")),
                    _ => (crate::i18n::tr("AutoMod Alert"), ""),
                };
                let when = field("raid_datetime")
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .or_else(|| chrono::DateTime::parse_from_rfc3339(&m.timestamp).ok())
                    .map(|d| super::relative_time(d.timestamp() - chrono::Utc::now().timestamp()));
                card(ui, &mut |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        // Discord's ⊘ "restricted" mark.
                        ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(2.0_f32, t.danger));
                        ui.painter().line_segment([r.center() + vec2(-4.5, 4.5), r.center() + vec2(4.5, -4.5)], Stroke::new(2.0_f32, t.danger));
                        ui.label(bold(title).size(15.0).color(t.header_primary));
                    });
                    if let Some(w) = &when {
                        ui.label(RichText::new(w).size(12.0).color(t.text_muted));
                    }
                    if !body.is_empty() {
                        ui.label(RichText::new(body).size(14.0).color(t.text_normal));
                    } else if !kind.is_empty() {
                        ui.label(RichText::new(kind.replace('_', " ")).size(14.0).color(t.text_normal));
                    }
                    let manage = guild.is_some_and(|g| self.store.has_perm(g, discord::model::permissions::MANAGE_GUILD));
                    if let (Some(g), true) = (guild, manage) {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let button = |ui: &mut Ui, label: &str| {
                                ui.add(Button::new(bold(crate::i18n::tr(label)).size(13.0).color(t.header_primary)).fill(crate::style::overlay(0.12)).rounding(6.0).min_size(vec2(0.0, 28.0)))
                            };
                            if kind == "mention_raid" && button(ui, crate::i18n::tr("Remove Restrictions")).clicked() {
                                actions.push(UiAction::AutoMod { guild: g, clear_raid: true });
                            }
                            if button(ui, crate::i18n::tr("Configure Settings")).clicked() {
                                actions.push(UiAction::AutoMod { guild: g, clear_raid: false });
                            }
                        });
                    }
                });
                true
            }
            Some("auto_moderation_message") => {
                let channel = field("channel_id").and_then(|c| c.parse::<u64>().ok()).and_then(|c| self.store.channels.get(&Id(c)));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(icon::SHIELD).font(icon_font(14.0)).color(t.text_muted));
                    let text = match channel {
                        Some(c) => crate::i18n::trf("AutoMod has blocked a message in #{channel}", &[("channel", &Store::channel_label(c))]),
                        None => crate::i18n::tr("AutoMod has blocked a message").to_string(),
                    };
                    ui.label(RichText::new(text).size(14.0).color(t.text_muted));
                });
                card(ui, &mut |ui| {
                    if let Some(d) = e.description.as_deref().filter(|d| !d.is_empty()) {
                        self.render_markdown(ui, m, d, t.text_normal, false, actions);
                    }
                    let mut facts = Vec::new();
                    if let Some(r) = field("rule_name") {
                        facts.push(crate::i18n::trf("Rule: {rule}", &[("rule", &r)]));
                    }
                    if let Some(k) = field("keyword") {
                        facts.push(crate::i18n::trf("Keyword: {keyword}", &[("keyword", &k)]));
                    }
                    if let Some(s) = field("timeout_duration").and_then(|s| s.parse::<u64>().ok()) {
                        facts.push(crate::i18n::trf("Timed out for {duration}", &[("duration", &if s >= 3600 { format!("{}h", s / 3600) } else { format!("{}m", (s / 60).max(1)) })]));
                    }
                    if !facts.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(facts.join("  •  ")).size(12.5).color(t.text_muted));
                    }
                });
                true
            }
            _ => false,
        }
    }

    /// A message's content and accessories; the card of a thread started
    /// from it comes back with where the accessories begin, for the spine
    /// joining it to the avatar column.
    fn message_body(
        &self,
        ui: &mut Ui,
        m: &Message,
        color: Color32,
        forced: bool,
        editing: &mut Option<EditState>,
        actions: &mut Vec<UiAction>,
    ) -> Option<(f32, Rect)> {
        let t = &self.theme;

        if let Some(es) = editing.as_mut().filter(|e| e.msg == m.id) {
            let id = egui::Id::new(("edit", m.id.0));
            let has_focus = ui.memory(|mem| mem.has_focus(id));
            let save = has_focus && ui.input_mut(|i| !i.modifiers.shift && i.consume_key(Modifiers::NONE, Key::Enter));
            let mut cancel = ui.input(|i| i.key_pressed(Key::Escape));
            Frame::none()
                .fill(t.input_bg)
                .rounding(8.0)
                .inner_margin(Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    let r = ui.add(
                        TextEdit::multiline(&mut es.text)
                            .id(id)
                            .frame(false)
                            .desired_rows(1)
                            .desired_width(f32::INFINITY)
                            .font(FontId::proportional(15.0)),
                    );
                    if es.focus {
                        r.request_focus();
                        es.focus = false;
                    }
                });
            // The AddAttachments plugin: the files to go with the edit (a click
            // takes one out), and a way to add more.
            if self.plugins.enabled(plugins::plugins::add_attachments::ID).is_some() {
                let mut gone = None;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (i, u) in es.uploads.iter().enumerate() {
                        let chip = ui
                            .add(Button::new(RichText::new(format!("{}  ✕", u.filename)).size(12.5)).rounding(6.0))
                            .on_hover_text(crate::i18n::tr("Remove"));
                        if chip.clicked() {
                            gone = Some(i);
                        }
                    }
                    let room = plugins::plugins::add_attachments::room(m.attachments.len(), es.uploads.len());
                    if room > 0 && ui.add(Button::new(RichText::new(crate::i18n::tr("+ Add files")).size(12.5)).rounding(6.0)).clicked() {
                        actions.push(UiAction::EditAddFiles);
                    }
                });
                if let Some(i) = gone {
                    es.uploads.remove(i);
                }
            }
            let mut save_click = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                ui.label(RichText::new(crate::i18n::tr("escape to")).size(11.5).color(t.text_muted));
                cancel |= ui.link(RichText::new(crate::i18n::tr("cancel")).size(11.5)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                ui.label(RichText::new(crate::i18n::tr("• enter to")).size(11.5).color(t.text_muted));
                save_click = ui.link(RichText::new(crate::i18n::tr("save")).size(11.5)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            });
            if save || save_click {
                actions.push(UiAction::SaveEdit);
            } else if cancel {
                actions.push(UiAction::CancelEdit);
            }
        } else {
            if m.meta.edits_inline {
                for past in &m.meta.edit_history {
                    self.edited_suffix.set(true);
                    self.render_markdown(ui, m, &past.content, t.text_muted, true, actions);
                    if self.edited_suffix.take() {
                        ui.label(RichText::new(crate::i18n::tr("(edited)")).size(10.5).color(t.text_muted));
                    }
                }
            }
            if m.kind == 24 && self.automod_ui(ui, m, actions) {
                return None;
            }
            let mut edited_shown = false;
            if matches!(m.kind, 18 | 46 | FRIEND_REQUEST_ACCEPTED) {
                self.rich_system_message(ui, m, actions);
            } else if m.kind == 6 {
                self.pin_notice(ui, m, actions);
            } else if let Some((sys, who)) = self.system_line(m) {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    match sys.strip_prefix(&who) {
                        Some(rest) => {
                            // The name opens their profile, as in a normal message
                            // ("X joined the server", "X boosted…", "X started a call").
                            let name = ui
                                .add(
                                    Label::new(RichText::new(self.author_name(m)).font(self.author_font(m, crate::style::medium(text_px()))).color(self.name_color(m)))
                                        .selectable(false)
                                        .sense(Sense::click()),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand);
                            if name.hovered() {
                                let y = name.rect.bottom() - 2.0;
                                ui.painter().hline(name.rect.x_range(), y, Stroke::new(1.0_f32, self.name_color(m)));
                            }
                            if name.clicked() && m.kind != 24 {
                                let at = name.interact_pointer_pos().unwrap_or(name.rect.left_bottom());
                                actions.push(UiAction::OpenProfile { user: Box::new(m.author.clone()), guild: self.guild_of(m), pos: at + vec2(12.0, -40.0) });
                            }
                            ui.label(RichText::new(rest).size(text_px()).color(t.text_muted));
                        }
                        None => {
                            ui.label(RichText::new(&sys).size(text_px()).color(t.text_muted));
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(&*format_timestamp(&m.timestamp)).font(crate::style::medium(12.0)).color(t.text_muted));
                });
            } else if !m.content.is_empty() && (!link_only_media(m) || self.plugins.enabled(plugins::plugins::image_link::ID).is_some()) {
                // "(edited)" goes at the end of the text, when it ends in a line of text.
                self.edited_suffix.set(m.edited_timestamp.is_some());
                self.render_markdown(ui, m, &m.content, color, forced, actions);
                edited_shown = m.edited_timestamp.is_some() && !self.edited_suffix.take();
            }

            // Forwarded message: "Forwarded" header, then the snapshot in a quote box.
            if m.is_forward() {
                for snap in &m.message_snapshots {
                    let s = &snap.message;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(icon::FORWARD).font(icon_font(14.0)).color(t.text_muted));
                        ui.label(RichText::new(crate::i18n::tr("Forwarded")).family(crate::style::markup_family(false, true)).size(14.0).color(t.text_muted));
                    });
                    let inner = ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width().min(560.0));
                            if !s.content.is_empty() {
                                self.render_markdown(ui, m, &s.content, t.text_normal, false, actions);
                            }
                            self.attachments_ui(ui, m.channel_id, &s.attachments, actions);
                            // Its link previews and bot embeds, under the forward's own
                            // id (a forward has none of its own).
                            if !s.embeds.is_empty() {
                                let mut view = (**s).clone();
                                view.id = m.id;
                                view.channel_id = m.channel_id;
                                view.guild_id = m.guild_id;
                                view.message_reference = m.message_reference.clone();
                                self.embeds_ui(ui, &view, actions);
                            }
                            // Discord's footer: the origin server's icon and
                            // name (the channel's, off a server), the time, and
                            // a chevron when the original can be opened.
                            let origin = m
                                .message_reference
                                .as_ref()
                                .and_then(|r| r.channel_id)
                                .and_then(|c| self.store.channels.get(&c));
                            let origin_guild = origin.and_then(|c| c.guild_id).and_then(|g| self.store.guilds.get(&g));
                            let origin_text = match &origin_guild {
                                Some(g) => g.guild.name.clone(),
                                None => origin.map(|c| format!("#{}", Store::channel_label(c))).unwrap_or_default(),
                            };
                            // Discord's: the time today, "Yesterday at …", a weekday within the week.
                            let when = crate::dates::cached_iso(&s.timestamp, Shown::Relative(Relative::Recent));
                            let when: String = when.to_string();
                            let mut footer = RichText::new(if origin_text.is_empty() { when } else { format!("{origin_text} • {when}") }).size(12.0).color(t.text_muted);
                            // Like Discord, only a channel Patina can open jumps to the original.
                            let jump = forward_source(m.message_reference.as_ref(), |c| self.store.channels.contains_key(&c));
                            // Last frame's hover: the text is laid out before its response exists.
                            let hover_id = egui::Id::new(("forward_footer", m.id.0));
                            let was = ui.ctx().data(|d| d.get_temp::<bool>(hover_id)).unwrap_or(false);
                            if was {
                                footer = footer.underline();
                            }
                            ui.horizontal(|ui| {
                                if let Some(g) = origin_guild {
                                    match g.guild.icon_url(32) {
                                        Some(url) => {
                                            ui.add(egui::Image::new(url).fit_to_exact_size(vec2(14.0, 14.0)).rounding(7.0));
                                        }
                                        None => {
                                            ui.label(RichText::new(super::acronym(&g.guild.name)).size(11.0).color(t.text_muted));
                                        }
                                    }
                                    ui.add_space(4.0);
                                }
                                let r = ui.add(Label::new(footer).selectable(false).sense(if jump.is_some() { Sense::click() } else { Sense::hover() }));
                                if let Some((channel, msg)) = jump {
                                    let r = r.on_hover_cursor(CursorIcon::PointingHand);
                                    if r.hovered() != was {
                                        ui.ctx().data_mut(|d| d.insert_temp(hover_id, r.hovered()));
                                        ui.ctx().request_repaint();
                                    }
                                    if r.clicked() {
                                        actions.push(UiAction::OpenMessage { channel, msg });
                                    }
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(icon::CHEVRON_SMALL_RIGHT).font(icon_font(12.0)).color(t.text_muted));
                                }
                            });
                        });
                    });
                    let r = inner.response.rect;
                    ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 2.0, t.interactive_muted);
                }
            }
            if m.meta.uploading > 0 {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let n = m.meta.uploading;
                    ui.label(RichText::new(if n == 1 { crate::i18n::tr("Uploading 1 file…").to_string() } else { crate::i18n::trf("Uploading {n} files…", &[("n", &n)]) }).color(t.text_muted));
                });
            }

            // (Without text, "(edited)" goes under the embeds and buttons.)
            let edited = !edited_shown && ((m.edited_timestamp.is_some() && !m.content.is_empty()) || !m.meta.edit_history.is_empty());
            if edited || m.meta.deleted || m.meta.failed {
                ui.horizontal(|ui| {
                    if edited {
                        self.edited_label(ui, m);
                    }
                    if m.meta.deleted {
                        ui.label(RichText::new(crate::i18n::tr("(deleted)")).size(10.5).color(t.danger));
                    }
                    if m.meta.failed {
                        ui.label(RichText::new(crate::i18n::tr("Failed to send. Right-click to delete.")).size(11.5).color(t.danger));
                    }
                });
            }
        }

        // Discord's thread spine starts where the accessories do.
        let accessories_top = ui.cursor().top();
        self.attachments_ui(ui, m.channel_id, &m.attachments, actions);

        // Stickers.
        // Discord's "Play sticker animations": 0 always, 1 on hover, 2 never.
        let sticker_anim = super::sticker_animation();
        for s in &m.sticker_items {
            let (rect, resp) = ui.allocate_exact_size(vec2(160.0, 160.0), egui::Sense::click());
            let open = self.sticker_popout.as_ref().is_some_and(|p| p.sticker.id == s.id && p.message == m.id);
            if open {
                // Where it is this frame: the popout follows it while scrolling.
                let frame = ui.ctx().cumulative_pass_nr();
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("sticker_popout_anchor"), (rect, frame)));
            }
            if ui.is_rect_visible(rect) {
                // (`paint_sticker` also stops when Patina isn't focused.)
                // "On hover" stickers also play while their popout is open
                // (Discord's isInteracting).
                let play = match sticker_anim {
                    0 => true,
                    1 => resp.hovered() || open,
                    _ => false,
                };
                super::expression::paint_sticker(ui, rect, s.id, s.format_type, play, None);
            }
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if self.plugins.enabled(plugins::plugins::expression_manager::ID).is_some() {
                super::expression_manager::note_menu_expression(ui, &resp, || plugins::plugins::expression_manager::Expression::Sticker { id: s.id, name: s.name.clone(), format: s.format_type });
            }
            // Discord's tooltip: the small sticker icon and the name, above it;
            // hidden while the popout is open.
            let resp = if open {
                resp
            } else {
                resp.on_hover_ui_at_pointer(|ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(icon::STICKER_SMALL).font(icon_font(14.0)).color(t.header_primary));
                        ui.label(RichText::new(&s.name).size(14.0).color(t.header_primary));
                    });
                })
            };
            if resp.clicked() {
                actions.push(UiAction::OpenSticker { sticker: s.clone(), channel: m.channel_id, message: m.id, anchor: rect });
            }
        }

        // Poll.
        if let Some(poll) = &m.poll {
            ui.add_space(4.0);
            self.poll_ui(ui, m, poll, actions);
        }

        if let Some(p) = self.plugins.enabled(plugins::plugins::message_link_embeds::ID) {
            self.message_link_previews(ui, m, &p.settings, actions);
        }

        // Embeds (a poll result's data embed is drawn as its card instead).
        self.embeds_ui(ui, m, actions);

        // Server invites linked in the text: Discord's invite cards.
        self.invite_cards(ui, m, actions);

        // Buttons, select menus and Components V2 layout.
        self.components_ui(ui, m, &m.components, actions);

        // Reactions (a new one pops in: see message_motion).
        let reactions_shown = self.discord_setting("render_reactions", true);
        let (now, popping) = (ui.input(|i| i.time), reactions_shown && super::message_motion::live());
        // A reaction's super ones have their own pill, before its normal one.
        let pills = || m.reactions.iter().flat_map(|r| [(r, true), (r, false)]).filter(|(r, burst)| if *burst { r.bursts() > 0 } else { r.normals() > 0 });
        let pill_key = |r: &Reaction, burst: bool| {
            let key = super::message_motion::emoji_key(&r.emoji);
            if burst { !key } else { key }
        };
        if popping {
            let keys: Vec<u64> = pills().map(|(r, burst)| pill_key(r, burst)).collect();
            self.message_motion.borrow_mut().note_reactions(m.id, keys.into_iter(), ui.ctx().cumulative_pass_nr(), now);
        }
        if !m.reactions.is_empty() && reactions_shown {
            // The WhoReacted plugin: who used each one (when Patina knows).
            let who = self.plugins.enabled(who_reacted::ID).map(|p| &p.settings).filter(|s| {
                who_reacted::shows_on_message(s, m.reactions.len())
                    && !(s.bool("disableReadOnlyChannels") && self.store.channels.get(&m.channel_id).is_some_and(|c| !self.store.can_send(c)))
            });
            ui.add_space(2.0);
            let pass = ui.ctx().cumulative_pass_nr();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for (r, burst) in pills() {
                    let key = pill_key(r, burst);
                    let pop = popping.then(|| self.message_motion.borrow().pop(m.id, key, now)).flatten();
                    // (WhoReacted lists who used the normal reaction.)
                    let normals = r.normals();
                    let avatars = who
                        .filter(|s| !burst && who_reacted::shows_on_reaction(s, normals))
                        .and_then(|_| self.who_reacted.get(&(m.id, super::message_motion::emoji_key(&r.emoji))))
                        .map_or(&[][..], |k| k.shown(normals));
                    let (chip, face) = self.reaction_chip(ui, r, burst, pop, avatars);
                    if burst {
                        self.super_reaction_burst(ui, &chip, m.id, r, key, pass, now);
                    }
                    let profile = face.filter(|_| who.is_some_and(|s| s.bool("clickableAvatars"))).map(|i| &avatars[i].user);
                    // (A super reaction is added only with Nitro; yours can always be taken back.)
                    let may = !burst || r.me_burst || self.can_super_react();
                    if let Some(user) = profile.filter(|_| chip.clicked()) {
                        actions.push(UiAction::OpenProfile { user: Box::new(user.clone()), guild: self.guild_of(m), pos: chip.rect.right_top() + vec2(8.0, 0.0) });
                    } else if chip.clicked() && may {
                        actions.push(UiAction::React { channel: m.channel_id, msg: m.id, emoji: r.emoji.clone(), burst });
                    }
                    let count = if burst { r.bursts() } else { r.normals() };
                    // Discord shows the avatars without being hovered: the
                    // lookup goes out for every reaction on screen (asked once).
                    if who.is_some() && !burst && self.who_reacted.get(&(m.id, super::message_motion::emoji_key(&r.emoji))).is_none() {
                        actions.push(UiAction::FetchReactors { channel: m.channel_id, msg: m.id, emoji: r.emoji.clone(), count, burst, hovered: false });
                    }
                    if chip.hovered() {
                        actions.push(UiAction::FetchReactors { channel: m.channel_id, msg: m.id, emoji: r.emoji.clone(), count, burst, hovered: true });
                    }
                    self.reactors_tooltip(chip, m, r, count, burst, actions);
                }
                // Discord's "Add Reaction" smiley after the last one, while
                // the pointer is over the row.
                let row_id = egui::Id::new(("reactions_row", m.id.0));
                let was: Option<Rect> = ui.ctx().data(|d| d.get_temp(row_id));
                if was.is_some_and(|r| ui.rect_contains_pointer(r.expand(2.0))) && self.context_menu.is_none() && self.can_add_reactions(m.channel_id) {
                    let (r, b) = ui.allocate_exact_size(vec2(26.0, 30.0), Sense::click());
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::EMOJI, icon_font(16.0), if b.hovered() { t.interactive_hover } else { t.interactive_normal });
                    if b.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Add Reaction")).clicked() {
                        actions.push(UiAction::OpenPicker { channel: m.channel_id, msg: m.id, pos: r.right_top() });
                    }
                }
                let row = ui.min_rect();
                ui.ctx().data_mut(|d| d.insert_temp(row_id, Rect::from_min_max(row.min, pos2(row.right() + 30.0, row.bottom()))));
            });
        }

        // The thread started from this message (it has the message's id).
        const HAS_THREAD: u64 = 1 << 5;
        let thread = (m.flags & HAS_THREAD != 0).then(|| self.store.channels.get(&m.id)).flatten().filter(|c| channel_kind::is_thread(c.kind))?;
        ui.add_space(4.0);
        Some((accessories_top, self.thread_card(ui, Some(thread.id), &Store::channel_label(thread), actions)))
    }

    /// A thread's card (Discord: mod-subtle fill, 4 px corners, 8 px padding;
    /// name + "N Messages ›", then its latest news); opens the thread.
    fn thread_card(&self, ui: &mut Ui, thread: Option<Id>, name: &str, actions: &mut Vec<UiAction>) -> Rect {
        let t = &self.theme;
        let known = thread.and_then(|id| self.store.channels.get(&id));
        let cta = match known.and_then(|c| c.message_count) {
            Some(1) => crate::i18n::tr("1 Message ›").to_string(),
            Some(n) if n > 0 => crate::i18n::trf("{n} Messages ›", &[("n", &n)]),
            _ => crate::i18n::tr("See Thread ›").to_string(),
        };
        let last = known.and_then(|c| c.last_message_id).or(thread).map(|id| id.timestamp_ms());
        let semibold = egui::FontId::new(14.0, egui::FontFamily::Name(crate::style::BOLD.into()));
        let g_name = ui.painter().layout_no_wrap(name.to_string(), semibold.clone(), t.header_primary);
        let g_cta = ui.painter().layout_no_wrap(cta, semibold, t.text_link);
        let g_body = ui.painter().layout_no_wrap(crate::i18n::tr("There are no recent messages in this thread.").into(), egui::FontId::proportional(14.0), t.text_normal);
        let g_ago = ui.painter().layout_no_wrap(last.map(short_ago).unwrap_or_default(), egui::FontId::proportional(14.0), t.text_muted);
        let inner_w = (g_name.size().x + 8.0 + g_cta.size().x).max(g_body.size().x + 8.0 + g_ago.size().x);
        let (card, resp) = ui.allocate_exact_size(vec2((inner_w + 18.0).min(ui.available_width()), 56.0), Sense::click());
        ui.painter().rect_filled(card, 4.0, crate::style::rgba(151, 151, 159, if resp.hovered() { 41 } else { 31 }));
        let p = ui.painter_at(card);
        let (x, y1, y2) = (card.left() + 9.0, card.top() + 9.0, card.top() + 29.0);
        let name_w = g_name.size().x;
        p.galley(pos2(x, y1 + (18.0 - g_name.size().y) / 2.0), g_name, t.header_primary);
        p.galley(pos2(x + name_w + 8.0, y1 + (18.0 - g_cta.size().y) / 2.0), g_cta, t.text_link);
        let body_w = g_body.size().x;
        p.galley(pos2(x, y2 + (18.0 - g_body.size().y) / 2.0), g_body, t.text_normal);
        p.galley(pos2(x + body_w + 8.0, y2 + (18.0 - g_ago.size().y) / 2.0), g_ago, t.text_muted);
        if let Some(id) = thread {
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                actions.push(UiAction::OpenThread(id));
            }
        }
        card
    }

    // ---- markdown -------------------------------------------------------

    fn render_markdown(&self, ui: &mut Ui, m: &Message, text: &str, color: Color32, forced: bool, actions: &mut Vec<UiAction>) {
        self.render_markdown_with(ui, m, text, text_px(), color, forced, actions);
    }

    /// Markdown at a different base size (profile bios use 14px).
    pub(crate) fn render_markdown_sized(&self, ui: &mut Ui, m: &Message, text: &str, base: f32, color: Color32, actions: &mut Vec<UiAction>) {
        self.render_markdown_with(ui, m, text, base, color, false, actions);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_markdown_with(&self, ui: &mut Ui, m: &Message, text: &str, base: f32, color: Color32, forced: bool, actions: &mut Vec<UiAction>) {
        // Discord's 14 px text (embeds, bios) sits on exact 18 px lines with
        // 18 px emoji: the rows get that height themselves, with no gaps
        // between them.
        if base < text_px() {
            let lh = (base * 9.0 / 7.0).round();
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                self.render_blocks(ui, m, text, base, Some(lh), None, color, forced, actions);
            });
        } else {
            self.render_blocks(ui, m, text, base, None, None, color, forced, actions);
        }
    }

    /// A profile bio as Discord sets it: 14 px text on 18 px lines, with its
    /// emoji at 1.375 em (19.25 px; a line holding one grows to fit it).
    pub(crate) fn render_bio(&self, ui: &mut Ui, m: &Message, text: &str, color: Color32, actions: &mut Vec<UiAction>) {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.render_blocks(ui, m, text, 14.0, Some(18.0), Some(19.25), color, false, actions);
        });
    }

    /// [`Self::render_markdown_with`]'s blocks; `lh` is the fixed line height
    /// of small text.
    #[allow(clippy::too_many_arguments)]
    fn render_blocks(&self, ui: &mut Ui, m: &Message, text: &str, base: f32, lh: Option<f32>, emoji: Option<f32>, color: Color32, forced: bool, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        // Streamer Mode → Hide invite links.
        let masked = super::HIDE_INVITES.load(std::sync::atomic::Ordering::Relaxed).then(|| mask_invites(text));
        let text = masked.as_deref().unwrap_or(text);
        let blocks = markdown::parse(text);
        // Emoji-only messages are shown "jumbo", like Discord.
        let emoji_size = match emoji {
            Some(px) => px,
            None if markdown::is_emoji_only(&blocks) => 48.0,
            None => lh.unwrap_or((base * 1.375).round()),
        };
        let is_quote = |b: Option<&Block>| matches!(b, Some(Block::Line { kind: LineKind::Quote, .. }));
        let quote_edges: Vec<(bool, bool)> = (0..blocks.len())
            .map(|i| (!is_quote(i.checked_sub(1).and_then(|j| blocks.get(j))), !is_quote(blocks.get(i + 1))))
            .collect();
        // "(edited)" asked for: passed on to the last line when that's text;
        // otherwise set again after the blocks (not before: an earlier line
        // would take it), for the caller to put it on its own line.
        let edited = self.edited_suffix.take();
        let last = blocks.len().saturating_sub(1);
        let edited_inline = edited && matches!(blocks.last(), Some(Block::Line { inlines, .. }) if !inlines.is_empty());
        for (block_index, block) in blocks.into_iter().enumerate() {
            let first_block = block_index == 0;
            let (quote_first, quote_last) = quote_edges[block_index];
            match block {
                Block::Code { code, lang } => {
                    // Discord: 6 px above the box (one is the row gap), 18 px
                    // lines, nothing below.
                    ui.add_space(5.0);
                    // The ShikiCodeblocks plugin: a VS Code theme's colours.
                    let shiki = self.plugins.enabled(plugins::plugins::shiki_codeblocks::ID).map(|p| {
                        use plugins::plugins::shiki_codeblocks::{background_alpha, palette};
                        (palette(&p.settings.text("theme")), background_alpha(p.settings.number("bgOpacity")))
                    });
                    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
                    let fill = shiki.map_or_else(code_fill, |(p, alpha)| {
                        let c = rgb(p.background);
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
                    });
                    Frame::none()
                        .fill(fill)
                        .stroke(Stroke::new(1.0_f32, crate::style::overlay(0.2)))
                        .rounding(4.0)
                        .inner_margin(7.0)
                        .show(ui, |ui| {
                            // Discord's box: 90 % of the text column, at most half
                            // the window (50vw), border and padding included.
                            ui.set_width(((ui.available_width() + 16.0) * 0.9).min(ui.ctx().screen_rect().width() * 0.5) - 16.0);
                            if shiki.is_some() && !lang.is_empty() {
                                ui.label(RichText::new(lang.as_str()).font(FontId::monospace(12.0)).color(t.text_muted));
                            }
                            // Discord's highlight.js colours for the block's language.
                            let mut s = t.syntax;
                            if let Some((p, _)) = shiki {
                                s.code = rgb(p.text);
                                s.keyword = rgb(p.keyword);
                                s.r#type = rgb(p.r#type);
                                s.title = rgb(p.function);
                                s.decorator = rgb(p.function);
                                s.attribute = rgb(p.attribute);
                                s.string = rgb(p.string);
                                s.number = rgb(p.number);
                                s.comment = rgb(p.comment);
                                s.addition = rgb(p.addition);
                                s.deletion = rgb(p.deletion);
                            }
                            let font = FontId::monospace(14.0);
                            let mut job = egui::text::LayoutJob::default();
                            job.wrap.max_width = ui.available_width();
                            let push = |job: &mut egui::text::LayoutJob, text: &str, color: Color32| {
                                if !text.is_empty() {
                                    job.append(text, 0.0, egui::TextFormat { font_id: font.clone(), color, line_height: Some(18.0), ..Default::default() });
                                }
                            };
                            let mut at = 0;
                            for (start, end, tok) in crate::highlight::highlight(&lang, &code) {
                                use crate::highlight::Tok;
                                push(&mut job, &code[at..start], s.code);
                                let color = match tok {
                                    Tok::Keyword | Tok::Section => s.keyword,
                                    Tok::Type | Tok::BuiltIn => s.r#type,
                                    Tok::Title => s.title,
                                    Tok::Attr => s.attribute,
                                    Tok::Meta => s.decorator,
                                    Tok::Number => s.number,
                                    Tok::Str => s.string,
                                    Tok::Comment => s.comment,
                                    Tok::Addition => s.addition,
                                    Tok::Deletion => s.deletion,
                                    Tok::Literal | Tok::Plain => s.code,
                                };
                                push(&mut job, &code[start..end], color);
                                at = end;
                            }
                            push(&mut job, &code[at..], s.code);
                            ui.add(Label::new(job).wrap());
                            if shiki.is_some() {
                                // "Copied!" for a second and a half after a click.
                                let key = egui::Id::new(("shiki_copied", m.id, code.len(), code.get(..32)));
                                let now = ui.input(|i| i.time);
                                let copied = ui.ctx().data(|d| d.get_temp::<f64>(key)).is_some_and(|at| now - at < 1.5);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                    let label = if copied { crate::i18n::tr("Copied!") } else { crate::i18n::tr("Copy") };
                                    if ui.small_button(label).clicked() {
                                        ui.ctx().copy_text(code.to_string());
                                        ui.ctx().data_mut(|d| d.insert_temp(key, now));
                                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(1600));
                                    }
                                });
                            }
                        });
                }
                Block::Line { kind, inlines } => {
                    if inlines.is_empty() {
                        // A blank line is a full (empty) line in Discord.
                        ui.add_space(lh.unwrap_or((base * 1.15).round()));
                        continue;
                    }
                    let heading = matches!(kind, LineKind::Heading(_));
                    // Discord: h1 8 px above, h2 / h3 16 px (8 when first), all
                    // 8 px below; here less the taller rows' own leading.
                    if let LineKind::Heading(level) = kind {
                        ui.add_space(match (first_block, level) {
                            (true, _) => 8.0,
                            (false, 1) => 8.0,
                            (false, 2) => 6.0,
                            (false, _) => 9.0,
                        });
                    }
                    // (Only body lines are tight; headings keep their own height.)
                    let lh = lh.filter(|_| matches!(kind, LineKind::Normal | LineKind::Quote | LineKind::Bullet(_) | LineKind::Numbered(..)));
                    let (size, color) = match kind {
                        LineKind::Heading(1) => (24.0, if forced { color } else { t.header_primary }),
                        LineKind::Heading(2) => (20.0, if forced { color } else { t.header_primary }),
                        LineKind::Heading(_) => (text_px(), if forced { color } else { t.header_primary }),
                        LineKind::Subtext => (14.0, if forced { color } else { t.text_muted }),
                        _ => (base, color),
                    };
                    if edited_inline && block_index == last {
                        self.edited_suffix.set(true);
                    }
                    match kind {
                        LineKind::Quote => {
                            // Discord's quote: one 4 px bar (rgb 108,108,118, round ends)
                            // down the whole quote, text 12 px after it, 22 px lines.
                            if !quote_first {
                                ui.add_space(-ui.spacing().item_spacing.y);
                            }
                            let row = ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let (r, _) = ui.allocate_exact_size(vec2(4.0, lh.unwrap_or((size * 1.375).round())), Sense::hover());
                                ui.add_space(12.0);
                                self.inline_row(ui, m, &inlines, size, emoji_size, lh, color, forced, heading, actions);
                                r
                            });
                            let bar = Rect::from_min_max(row.inner.min, pos2(row.inner.right(), row.response.rect.bottom()));
                            let rounding = Rounding { nw: if quote_first { 2.0 } else { 0.0 }, ne: if quote_first { 2.0 } else { 0.0 }, sw: if quote_last { 2.0 } else { 0.0 }, se: if quote_last { 2.0 } else { 0.0 } };
                            ui.painter().rect_filled(bar, rounding, Color32::from_rgb(108, 108, 118));
                        }
                        // Discord's lists: 16px in per level, the marker hanging left
                        // of the text, 4px between items.
                        LineKind::Bullet(depth) | LineKind::Numbered(_, depth) => {
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let indent = 16.0 * (depth as f32 + 1.0);
                                let (slot, _) = ui.allocate_exact_size(vec2(indent, lh.unwrap_or(size + 6.0)), Sense::hover());
                                // The browser's list markers, as Discord shows them:
                                // a disc, then a ring, then a square, 13 px left of the text.
                                let mc = pos2(slot.right() - 13.0, slot.center().y);
                                match kind {
                                    LineKind::Numbered(n, _) => {
                                        let g = ui.painter().layout_no_wrap(format!("{n}."), FontId::proportional(size), color);
                                        ui.painter().galley(pos2(slot.right() - g.size().x - 6.0, slot.top() + 1.0), g, color);
                                    }
                                    _ if depth == 0 => {
                                        ui.painter().circle_filled(mc, 2.6, color);
                                    }
                                    _ if depth == 1 => {
                                        ui.painter().circle_stroke(mc, 2.3, Stroke::new(1.0_f32, color));
                                    }
                                    _ => {
                                        ui.painter().rect_filled(Rect::from_center_size(mc, vec2(4.6, 4.6)), 0.0, color);
                                    }
                                }
                                self.inline_row(ui, m, &inlines, size, emoji_size, lh, color, forced, heading, actions);
                            });
                            // Discord: 22 px lines, 26 px apart.
                            ui.add_space(if lh.is_some() { 4.0 } else { 1.0 });
                        }
                        _ => self.inline_row(ui, m, &inlines, size, emoji_size, lh, color, forced, heading, actions),
                    }
                    if heading {
                        ui.add_space(6.0);
                    }
                }
            }
        }
        if edited && !edited_inline {
            self.edited_suffix.set(true);
        }
    }

    /// How wide `text` would be on unbroken lines (its widest line), as
    /// [`Self::render_markdown_with`] draws it: what CSS calls max-content.
    /// Embeds size their field columns with it.
    pub(super) fn markdown_width(&self, ui: &Ui, m: &Message, text: &str, base: f32, strong: bool) -> f32 {
        let emoji = if base < text_px() { (base * 9.0 / 7.0).round() } else { (base * 1.375).round() };
        let measure = |s: &str, font: FontId| ui.fonts(|f| f.layout_no_wrap(s.replace(['\u{FE0E}', '\u{FE0F}'], ""), font, Color32::WHITE).size().x);
        let chip = |s: String| measure(&s, crate::style::medium(base)) + 4.0;
        let mut widest: f32 = 0.0;
        for block in markdown::parse(text) {
            let Block::Line { kind, inlines } = block else { return f32::INFINITY };
            let mut w = match kind {
                LineKind::Quote => 16.0,
                LineKind::Bullet(d) | LineKind::Numbered(_, d) => 16.0 * (d as f32 + 1.0),
                _ => 0.0,
            };
            let size = match kind {
                LineKind::Heading(1) => 24.0,
                LineKind::Heading(2) => 20.0,
                LineKind::Heading(_) => text_px(),
                _ => base,
            };
            for inline in &inlines {
                w += match inline {
                    Inline::Text(s, st) if st.code => measure(s, FontId::monospace((size * 0.85).round())) + 6.0,
                    Inline::Text(s, st) => {
                        let bold = st.bold || strong || matches!(kind, LineKind::Heading(_));
                        let family = if bold && !st.italic && self.markup_semibold.get() { egui::FontFamily::Name(crate::style::BOLD.into()) } else { crate::style::markup_family(bold, st.italic) };
                        measure(s, FontId::new(size, family))
                    }
                    Inline::Link { text, style, .. } => measure(text, FontId::new(size, crate::style::markup_family(style.bold, style.italic))),
                    Inline::User(id) => chip(format!("@{}", self.user_name(m, *id))),
                    Inline::Channel(id) => chip(self.store.channel_name(*id)) + size + 2.0,
                    Inline::Role(id) => chip(format!("@{}", self.store.role_name(self.guild_of(m), *id).unwrap_or_else(|| "deleted-role".into()))),
                    Inline::Everyone(word) => chip(word.to_string()),
                    Inline::Command(name) => chip(format!("/{name}")),
                    Inline::Nav(label) => chip(crate::i18n::tr(label).to_string()),
                    Inline::Emoji { .. } | Inline::Unicode { .. } => emoji,
                    Inline::Timestamp { unix, style } => measure(&format_unix(*unix, *style), FontId::proportional(size)) + 4.0,
                };
            }
            widest = widest.max(w);
        }
        widest
    }

    /// A mentioned user as this channel names them.
    fn user_name(&self, m: &Message, id: Id) -> String {
        self.mentioned_user(m, id).map(|u| self.store.name_in(self.guild_of(m), Some(m.channel_id), u)).unwrap_or_else(|| "unknown-user".into())
    }

    /// The MessageLinkEmbeds plugin: the loaded messages `m` links, each in a
    /// quote box like a forward's (author, text, attachments, then where and
    /// when, which jumps to it).
    fn message_link_previews(&self, ui: &mut Ui, m: &Message, settings: &plugins::PluginSettings, actions: &mut Vec<UiAction>) {
        use plugins::plugins::message_link_embeds::{allowed, links};
        let t = &self.theme;
        for link in links(&m.content) {
            let Some(lm) = self.store.message(link.channel, link.message).filter(|lm| lm.id != m.id) else { continue };
            if !allowed(settings, [self.guild_of(lm), Some(lm.channel_id), Some(lm.author.id)]) {
                continue;
            }
            ui.add_space(4.0);
            let inner = ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width().min(520.0));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        let name = self.author_name(lm);
                        paint_avatar(ui, r, Some(lm.author.avatar_or_default(32)), &name);
                        ui.label(RichText::new(name).font(self.author_font(lm, crate::style::medium(14.0))).color(self.name_color(lm)));
                    });
                    if !lm.content.is_empty() {
                        self.render_markdown(ui, lm, &lm.content, t.text_normal, false, actions);
                    }
                    self.attachments_ui(ui, lm.channel_id, &lm.attachments, actions);
                    let place = self.store.channels.get(&lm.channel_id).map(|c| format!("#{} • ", Store::channel_label(c))).unwrap_or_default();
                    let when = crate::dates::cached_iso(&lm.timestamp, Shown::Relative(Relative::Recent));
                    let jump = ui.add(Label::new(RichText::new(format!("{place}{when}")).size(12.0).color(t.text_muted)).sense(Sense::click()));
                    if jump.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        actions.push(UiAction::JumpTo { channel: lm.channel_id, msg: lm.id });
                    }
                });
            });
            let r = inner.response.rect;
            ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 2.0, t.interactive_muted);
        }
    }

    /// Who a mention names: from the message, the store, or (the plugins'
    /// ValidUser) a profile Discord sent for an unknown one.
    fn mentioned_user<'a>(&'a self, m: &'a Message, id: Id) -> Option<&'a User> {
        m.mentions.iter().find(|u| u.id == id).or_else(|| self.store.users.get(&id)).or_else(|| {
            self.plugins.enabled(plugins::plugins::valid_user::ID)?;
            [self.guild_of(m), None].into_iter().find_map(|g| self.profiles.get(&(id, g))?.as_ref().ok()).map(|p| &p.user)
        })
    }

    /// Discord's "(edited)" mark; with MessageLogger's earlier versions on hover.
    fn edited_label(&self, ui: &mut Ui, m: &Message) {
        let r = ui.label(RichText::new("(edited)").size(10.5).color(self.theme.text_muted));
        if !m.meta.edits_inline && !m.meta.edit_history.is_empty() {
            r.on_hover_ui(|ui| {
                ui.label(RichText::new(crate::i18n::tr("Previous versions (MessageLogger)")).strong());
                for past in &m.meta.edit_history {
                    ui.label(&past.content);
                }
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn inline_row(
        &self,
        ui: &mut Ui,
        m: &Message,
        inlines: &[Inline],
        size: f32,
        emoji_size: f32,
        lh: Option<f32>,
        color: Color32,
        forced: bool,
        heading: bool,
        actions: &mut Vec<UiAction>,
    ) {
        let t = &self.theme;
        let row = ui.horizontal_wrapped(|ui| {
            // Lines 22 px apart at Discord's 16 px (its 1.375 line height).
            ui.spacing_mut().item_spacing = vec2(0.0, if lh.is_some() { 0.0 } else if size >= text_px() { 3.0 } else { 2.0 });
            for inline in inlines {
                match inline {
                    Inline::Text(text, st) => {
                        let strong = st.bold || heading;
                        let c = if strong && !forced { t.header_primary } else { color };
                        // Discord: bold and headings in gg sans 700, italics in the italic face.
                        let family = if strong && !st.italic && self.markup_semibold.get() {
                            egui::FontFamily::Name(crate::style::BOLD.into())
                        } else {
                            crate::style::markup_family(strong, st.italic)
                        };
                        // (A text-style selector left on its own has no glyph.)
                        let shown: std::borrow::Cow<str> = if text.contains(['\u{FE0E}', '\u{FE0F}']) { text.replace(['\u{FE0E}', '\u{FE0F}'], "").into() } else { text.as_str().into() };
                        let mut rt = RichText::new(shown).family(family).size(size).color(c).line_height(lh);
                        if st.underline {
                            rt = rt.underline();
                        }
                        if st.strike {
                            rt = rt.strikethrough();
                        }
                        if st.code && st.spoiler.is_none() {
                            // Discord's inline code: a rounded chip, 85% size,
                            // broken at spaces onto the next line like Discord's
                            // (each piece one measured widget, so rows wrap).
                            let mono = FontId::monospace((size * 0.85).round());
                            let width_of = |ui: &Ui, s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_string(), mono.clone(), c).size().x) + 6.0;
                            let mut rest = text.as_str();
                            let mut first = true;
                            while !rest.is_empty() {
                                if !first {
                                    rest = rest.trim_start();
                                    if rest.is_empty() {
                                        break;
                                    }
                                }
                                let (room, full) = (ui.available_size_before_wrap().x, ui.max_rect().width());
                                let fit_in = |limit: f32| -> Option<usize> {
                                    if width_of(ui, rest) <= limit {
                                        return Some(rest.len());
                                    }
                                    // The last space the row still reaches: widths only grow
                                    // with the cut, so it is searched for, not tried one by one
                                    // (a long span of short words is measured ~10 times, not ~1000).
                                    let spaces: Vec<usize> = rest.char_indices().filter(|&(i, ch)| ch == ' ' && i > 0).map(|(i, _)| i).collect();
                                    let fitting = spaces.partition_point(|&i| width_of(ui, &rest[..i]) <= limit);
                                    fitting.checked_sub(1).map(|k| spaces[k])
                                };
                                let cut = fit_in(room).or_else(|| fit_in(full)).unwrap_or_else(|| rest.find(' ').filter(|&i| i > 0).unwrap_or(rest.len()));
                                let galley = ui.fonts(|f| f.layout_no_wrap(rest[..cut].trim_end().to_string(), mono.clone(), c));
                                // (Discord's chip makes a small-text line 1 px taller.)
                                let chip_h = lh.map_or(galley.size().y + 2.0, |h| h + 1.0);
                                // Selectable like the text around it (a drag across both
                                // copies the code's text, without backticks, as Discord does).
                                let selectable = ui.style().interaction.selectable_labels;
                                let sense = if selectable { Sense::click_and_drag() } else { Sense::hover() };
                                let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 6.0, chip_h), sense);
                                let r = Rect::from_center_size(r.center(), vec2(r.width(), galley.size().y + 2.0));
                                ui.painter().rect(r, 4.0, code_fill(), Stroke::new(1.0_f32, crate::style::overlay(0.2)));
                                let at = pos2(r.left() + 3.0, r.center().y - galley.size().y / 2.0);
                                if selectable {
                                    let resp = resp.on_hover_cursor(CursorIcon::Text);
                                    egui::text_selection::LabelSelectionState::label_text_selection(ui, &resp, at, galley, c, Stroke::NONE);
                                } else {
                                    ui.painter().galley(at, galley, c);
                                }
                                rest = &rest[cut..];
                                first = false;
                            }
                            continue;
                        }
                        if let Some(k) = st.spoiler {
                            // Discord's spoiler: a 4 px rounded box per line
                            // (solid while hidden, a faint tint once revealed).
                            let hidden = !self.spoiler_shown((m.id, k));
                            let (bg_hidden, bg_hover, bg_shown) = spoiler_colors(t);
                            let (pos, galley, r) = Label::new(rt).sense(if hidden { Sense::click() } else { Sense::hover() }).layout_in_ui(ui);
                            let r = if hidden { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r };
                            let bg = if !hidden {
                                bg_shown
                            } else if r.hovered() {
                                bg_hover
                            } else {
                                bg_hidden
                            };
                            for row in &galley.rows {
                                let line = row.rect.translate(pos.to_vec2());
                                if line.width() > 0.5 {
                                    ui.painter().rect_filled(line.expand2(vec2(0.0, 1.0)), 4.0, bg);
                                }
                            }
                            if hidden {
                                if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    actions.push(UiAction::Reveal(m.id, k));
                                }
                            } else {
                                ui.painter().galley(pos, galley, c);
                            }
                            continue;
                        }
                        ui.label(rt);
                    }
                    Inline::Link { text, url, style } if style.spoiler.is_some_and(|k| !self.spoiler_shown((m.id, k))) => {
                        // A link inside a hidden spoiler is hidden with it.
                        let _ = url;
                        let rt = RichText::new(text).size(size).color(Color32::TRANSPARENT);
                        let (pos, galley, r) = Label::new(rt).sense(Sense::click()).layout_in_ui(ui);
                        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                        let (bg, bg_hover, _) = spoiler_colors(t);
                        for row in &galley.rows {
                            let line = row.rect.translate(pos.to_vec2());
                            if line.width() > 0.5 {
                                ui.painter().rect_filled(line.expand2(vec2(0.0, 1.0)), 4.0, if r.hovered() { bg_hover } else { bg });
                            }
                        }
                        if let (true, Some(k)) = (r.on_hover_cursor(CursorIcon::PointingHand).clicked(), style.spoiler) {
                            actions.push(UiAction::Reveal(m.id, k));
                        }
                    }
                    Inline::Link { text, url, style } => {
                        if let Some((guild, channel, msg)) = Self::channel_link_parts(url) {
                            // Discord renders a channel link as the server and
                            // the channel, with their icons, in one chip.
                            self.channel_link_chip(ui, guild, channel, msg, size, actions);
                        } else {
                            let mut rt = RichText::new(text).family(crate::style::markup_family(style.bold, style.italic)).size(size).color(t.text_link).line_height(lh);
                            if style.underline || super::UNDERLINE_LINKS.load(std::sync::atomic::Ordering::Relaxed) {
                                rt = rt.underline();
                            }
                            let r = ui.link(rt).on_hover_text(url);
                            if super::leaving::link_clicked(&r, url) {
                                super::leaving::open_link(ui.ctx(), url);
                            }
                        }
                    }
                    Inline::User(id) => {
                        use plugins::plugins::role_color_everywhere as rce;
                        let rc = self
                            .plugins
                            .enabled(rce::ID)
                            .filter(|e| rce::shows(&e.settings, rce::Place::ChatMentions))
                            .and_then(|_| {
                                let g = self.guild_of(m)?;
                                self.store.role_color(Some(g), &self.store.members.get(&(g, *id))?.roles)
                            })
                            .map(|c| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
                        let user = self.mentioned_user(m, *id);
                        let avatar = user.filter(|_| self.plugins.enabled(plugins::plugins::mention_avatars::ID).is_some()).map(|u| u.avatar_or_default(32));
                        let lead = avatar.as_deref().map(ChipLead::Avatar);
                        let chip = mention_chip_with(ui, t, lead, format!("@{}", self.user_name(m, *id)), size, rc, true);
                        if user.is_none() && chip.hovered() && self.plugins.enabled(plugins::plugins::valid_user::ID).is_some() {
                            self.profiles_wanted.borrow_mut().push((*id, self.guild_of(m)));
                        }
                        // Discord opens the profile beside the mention itself.
                        if let (true, Some(user)) = (chip.clicked(), user) {
                            actions.push(UiAction::OpenProfile { user: Box::new(user.clone()), guild: self.guild_of(m), pos: chip.rect.right_top() + vec2(8.0, 0.0) });
                        }
                    }
                    Inline::Channel(id) => {
                        // Discord: the channel's icon (# or a speaker) and its
                        // name; one you can't see is "# unknown" and inert.
                        let known = self.store.channels.get(id);
                        let voice = known.is_some_and(|c| matches!(c.kind, 2 | 13));
                        let glyph = if voice { icon::VOICE } else { icon::HASH };
                        let chip = mention_chip_with(ui, t, Some(ChipLead::Glyph(glyph)), self.store.channel_name(*id), size, None, known.is_some());
                        if chip.clicked() {
                            actions.push(UiAction::SelectChannel(*id));
                        }
                    }
                    Inline::Role(id) => {
                        let name = self.store.role_name(self.guild_of(m), *id).unwrap_or_else(|| "deleted-role".into());
                        // Coloured roles tint their mention.
                        let rc = self.store.role_color(self.guild_of(m), &[*id]).filter(|c| *c != 0).map(|c| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
                        mention_chip_with(ui, t, None, format!("@{name}"), size, rc, false);
                    }
                    Inline::Everyone(word) => {
                        mention_chip_with(ui, t, None, word.to_string(), size, None, false);
                    }
                    Inline::Command(name) => {
                        if mention_chip(ui, t, format!("/{name}"), size, None).clicked() {
                            actions.push(UiAction::UseCommand(name.clone()));
                        }
                    }
                    Inline::Nav(label) => {
                        mention_chip(ui, t, crate::i18n::tr(label).to_string(), size, None);
                    }
                    Inline::Emoji { name, id, animated } => {
                        let url = super::emoji_img(*id, *animated, 96);
                        let r = inline_emoji(ui, url, size, emoji_size).on_hover_text(format!(":{name}:"));
                        if self.plugins.enabled(plugins::plugins::copy_emoji_markdown::ID).is_some() {
                            super::note_menu_emoji(ui, &r, || plugins::plugins::copy_emoji_markdown::markdown(name, id.0, *animated));
                        }
                        if self.plugins.enabled(plugins::plugins::expression_manager::ID).is_some() {
                            super::expression_manager::note_menu_expression(ui, &r, || plugins::plugins::expression_manager::Expression::Emoji { id: *id, name: name.clone(), animated: *animated });
                        }
                    }
                    Inline::Unicode { seq, style } => {
                        let hidden = style.spoiler.is_some_and(|k| !self.spoiler_shown((m.id, k)));
                        if hidden {
                            let (rect, r) = ui.allocate_exact_size(vec2(emoji_size, emoji_size), Sense::click());
                            ui.painter().rect_filled(rect, 4.0, if r.hovered() { spoiler_colors(t).1 } else { spoiler_colors(t).0 });
                            if let (true, Some(k)) = (r.on_hover_cursor(CursorIcon::PointingHand).clicked(), style.spoiler) {
                                actions.push(UiAction::Reveal(m.id, k));
                            }
                        } else {
                            inline_emoji(ui, twemoji_url(seq), size, emoji_size);
                        }
                    }
                    Inline::Timestamp { unix, style } => {
                        // Discord: --background-mod-subtle, 3 px corners, 2 px padding.
                        let galley = ui.painter().layout_no_wrap(format_unix(*unix, *style).to_string(), FontId::proportional(size), color);
                        let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + 4.0, galley.size().y), Sense::hover());
                        ui.painter().rect_filled(rect, 3.0, crate::style::rgba(151, 151, 159, 31));
                        ui.painter().galley(pos2(rect.left() + 2.0, rect.top()), galley, color);
                        // Discord's tooltip: the full date ("Saturday, December 5, 2026 at 5:51 PM").
                        if crate::dates::local(*unix).is_some() {
                            r.on_hover_ui(|ui| {
                                ui.label(&*crate::dates::cached(*unix, Shown::Format(Format::FullDateTime)));
                            });
                        }
                    }
                }
            }
            // Discord's "(edited)": after the message's last line of text.
            if self.edited_suffix.take() {
                ui.add_space(4.0);
                self.edited_label(ui, m);
            }
        });
        // More than one row: the text wrapped (an embed then takes its full width).
        if row.response.rect.height() > lh.unwrap_or(size * 1.375) * 1.5 {
            self.markup_wrapped.set(true);
        }
    }

    // ---- composer -------------------------------------------------------

    /// The PreviewMessage plugin: `draft` and the pictures waiting to go with
    /// it, as the message only you can see under the chat. Sends nothing.
    fn preview_draft(&mut self, channel: Id, draft: &str) {
        let Some(me) = self.store.me.clone() else { return };
        let content = self.resolve_mentions(&self.expand_shortcodes(draft.trim(), channel), channel);
        let mut attachments = Vec::new();
        for (i, u) in self.uploads.get(&channel).into_iter().flatten().enumerate() {
            let discord::model::UploadData::Memory(bytes) = &u.data else { continue };
            let Some(reader) = image::ImageReader::new(std::io::Cursor::new(&bytes[..])).with_guessed_format().ok() else { continue };
            let mime = reader.format().map(|f| f.to_mime_type().to_string());
            let Ok((w, h)) = reader.into_dimensions() else { continue };
            // (The message box already shows it from these bytes.)
            self.ctx.include_bytes(u.uri.clone(), egui::load::Bytes::Shared(bytes.clone()));
            attachments.push(Attachment {
                id: Id(i as u64),
                filename: u.send_name(),
                description: Some(u.description.clone()).filter(|d| !d.trim().is_empty()),
                url: u.uri.clone(),
                proxy_url: u.uri.clone(),
                content_type: mime,
                width: Some(w),
                height: Some(h),
                size: u.size,
                ..Default::default()
            });
        }
        const EPHEMERAL: u64 = 1 << 6;
        self.message_preview = Some(Message {
            id: Id::from_timestamp_ms(crate::app::now_ms()),
            channel_id: channel,
            guild_id: self.store.channels.get(&channel).and_then(|c| c.guild_id),
            author: me,
            content,
            timestamp: chrono::Utc::now().to_rfc3339(),
            flags: EPHEMERAL,
            attachments,
            ..Default::default()
        });
        self.scroll_to_present(channel);
    }

    pub(super) fn composer(&mut self, ui: &mut Ui, ch: Id, channel: &Channel, name: &str) {
        let t = self.theme.clone();
        super::ui_theme::keep_as_is(ui);
        // Where the composer's stack starts (the reply / command / schedule
        // bars sit on top of the box): "… is typing…" goes above all of it.
        let stack_top = ui.cursor().top();

        // Discord's reply bar (measured in its web app, 2026-11-17): 32 px on
        // top of the box, "Replying to" in 14 px with the name in semibold and
        // its role colour, 16 px in; on the right "@ ON" / "@ OFF" (not for
        // your own messages) and a round ✕ in a 40 px button.
        let mut cancel_reply = false;
        let reply_info = self.reply.as_ref().filter(|r| r.channel == ch).map(|r| {
            let m = self.store.message(ch, r.msg);
            let mine = m.is_some_and(|m| Some(m.author.id) == self.store.me_id());
            (r.author.clone(), m.map_or(t.header_primary, |m| self.name_color(m)), r.mention, mine)
        });
        if let Some((author, name_color, mention, mine)) = reply_info {
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            let p = ui.painter().clone();
            p.rect_filled(bar, Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 }, t.bg_secondary);
            let mid = bar.center().y;
            let close = Rect::from_min_size(pos2(bar.right() - 44.0, bar.top()), vec2(40.0, 32.0));
            let close_resp = ui.interact(close, ui.id().with(("reply_close", ch.0)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let cc = if close_resp.hovered() { t.interactive_hover } else { t.header_secondary };
            p.circle_filled(close.center(), 8.0, cc);
            let x = Stroke::new(1.6_f32, t.bg_secondary);
            p.line_segment([close.center() + vec2(-3.0, -3.0), close.center() + vec2(3.0, 3.0)], x);
            p.line_segment([close.center() + vec2(-3.0, 3.0), close.center() + vec2(3.0, -3.0)], x);
            if close_resp.on_hover_text(crate::i18n::tr("Cancel reply")).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                cancel_reply = true;
            }
            let mut text_right = close.left();
            if !mine {
                let (label, color) = if mention { ("@ ON", t.text_link) } else { ("@ OFF", t.text_muted) };
                let font = FontId::new(14.0, egui::FontFamily::Name(crate::style::BOLD.into()));
                let w = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), color).size().x) + 24.0;
                let mr = Rect::from_min_size(pos2(close.left() - w, bar.top()), vec2(w, 32.0));
                let resp = ui.interact(mr, ui.id().with(("reply_mention", ch.0)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                p.text(mr.center(), Align2::CENTER_CENTER, label, font, color);
                // (The line between the two buttons.)
                p.vline(mr.right(), (bar.top() + 8.0)..=(bar.bottom() - 8.0), Stroke::new(1.0_f32, t.border_subtle));
                let tip = if mention { crate::i18n::tr("Click to disable pinging the original author.") } else { crate::i18n::tr("Click to enable pinging the original author.") };
                if resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    if let Some(r) = self.reply.as_mut() {
                        r.mention = !r.mention;
                    }
                }
                text_right = mr.left();
            }
            let tp = p.with_clip_rect(Rect::from_min_max(bar.min, pos2(text_right - 8.0, bar.bottom())));
            let lead = tp.text(pos2(bar.left() + 16.0, mid), Align2::LEFT_CENTER, crate::i18n::tr("Replying to "), FontId::proportional(14.0), t.text_normal);
            super::paint_text_emoji(ui, &tp, pos2(lead.right(), mid), &author, FontId::new(14.0, egui::FontFamily::Name(crate::style::BOLD.into())), name_color);
        }

        self.schedule_bar(ui, ch);

        let id = egui::Id::new(("composer", ch.0));
        if std::mem::take(&mut self.compose.focus_composer) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let focused = ui.memory(|m| m.has_focus(id));
        if self.plugins.enabled(plugins::plugins::quick_reply::ID).is_some() {
            let keys = ui.input_mut(|i| {
                let both = Modifiers::COMMAND | Modifiers::SHIFT;
                // (Ctrl + Shift first: egui's Ctrl alone would take those too.)
                [(both, Key::ArrowUp, true, true), (both, Key::ArrowDown, true, false), (Modifiers::COMMAND, Key::ArrowUp, false, true), (Modifiers::COMMAND, Key::ArrowDown, false, false)]
                    .into_iter()
                    .find(|&(m, k, ..)| i.consume_key(m, k))
            });
            if let Some((_, _, edit, older)) = keys {
                self.quick_reply(ch, edit, older);
            }
        }
        // While the command list is up, arrows move in it and Enter/Tab pick.
        let listing = {
            let d = self.drafts.get(&ch).map(String::as_str).unwrap_or("");
            d.starts_with('/') && self.slash_listing(d) && self.compose.command.is_none() && self.compose.apps_dismissed.as_ref().map_or(true, |(c, x)| *c != ch || x != d)
        };
        if focused && listing {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    self.compose.apps_nav += 1;
                    self.compose.apps_scroll = true;
                }
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    self.compose.apps_nav -= 1;
                    self.compose.apps_scroll = true;
                }
                if i.consume_key(Modifiers::NONE, Key::Tab) || i.consume_key(Modifiers::NONE, Key::Enter) {
                    self.compose.apps_pick = true;
                }
            });
        }
        // A picked command's list (its option's values, or the options left):
        // arrows and Tab, and Enter only while a value is being picked.
        let commanding = self.compose.command.as_ref().is_some_and(|d| d.channel == ch);
        if focused && commanding && self.compose.apps_rows > 0 {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    self.compose.apps_nav += 1;
                    self.compose.apps_scroll = true;
                }
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    self.compose.apps_nav -= 1;
                    self.compose.apps_scroll = true;
                }
                if i.consume_key(Modifiers::NONE, Key::Tab) || (self.compose.apps_enter && i.consume_key(Modifiers::NONE, Key::Enter)) {
                    self.compose.apps_pick = true;
                }
            });
        }
        // Likewise the "@" member list (it takes Escape too).
        if focused && !listing {
            self.mention_keys(ui, ch);
        }
        // Shift + Enter is a new line (egui's `consume_key` ignores an extra
        // Shift, so it has to be ruled out here).
        let send = focused && ui.input_mut(|i| !i.modifiers.shift && i.consume_key(Modifiers::NONE, Key::Enter));
        // Appearance → Chat Box → "Show send message button".
        let mut send_clicked = false;
        // (With the right-click menu open, Escape just closes the menu.)
        if focused && self.compose.text_menu.is_none() && ui.input(|i| i.key_pressed(Key::Escape)) {
            if self.reply.is_some() {
                cancel_reply = true;
            } else if self.new_since.is_some_and(|n| n.channel == ch) || self.unread_marker.contains_key(&ch) {
                // Discord: Escape marks the channel read (bar and NEW line go).
                self.mark_channel_read(ch);
            }
        }
        if cancel_reply {
            self.reply = None;
        }

        let mut draft = self.drafts.remove(&ch).unwrap_or_default();
        // Ctrl+V with files or a picture on the clipboard: they become uploads,
        // like Discord (and any text that came with them isn't pasted too).
        let pasting = focused && (self.compose.paste_key || ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))));
        if pasting {
            self.compose.paste_key = false;
            if let Some(clip) = crate::clipboard::read_attachments() {
                ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Paste(_))));
                self.add_clip(ch, clip);
            }
        }
        // An emoji is one thing to the keyboard, like Discord: Backspace / Delete
        // beside one removes all of it (it's `<:name:id>`, or several code
        // points, underneath), not one hidden character of it.
        let caret_before = TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range());
        if let Some(at) = caret_before.filter(|r| focused && r.primary.index == r.secondary.index).map(|r| r.primary.index) {
            let spans = composer_emoji_spans(&draft);
            for (key, back) in [(Key::Backspace, true), (Key::Delete, false)] {
                let hit = spans.iter().find(|(s, n, _)| *n > 1 && if back { *s < at && at <= s + n } else { *s <= at && at < s + n });
                let Some(&(s, n, _)) = hit else { continue };
                if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                    draft.replace_range(char_to_byte(&draft, s)..char_to_byte(&draft, s + n), "");
                    if let Some(mut st) = TextEdit::load_state(ui.ctx(), id) {
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(s))));
                        st.store(ui.ctx(), id);
                    }
                    break;
                }
            }
        }
        // egui moves the caret on a right-click; keep a selection for Cut / Copy.
        let kept_selection = ui
            .input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary))
            .then(|| TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range()))
            .flatten()
            .filter(|r| r.primary.index != r.secondary.index);
        let edit_last = focused && draft.is_empty() && ui.input(|i| i.key_pressed(Key::ArrowUp));
        let placeholder = if channel.guild_id.is_some() { crate::i18n::trf("Message #{name}", &[("name", &name)]) } else { crate::i18n::trf("Message @{name}", &[("name", &name)]) };

        let has_uploads = self.uploads.get(&ch).is_some_and(|u| !u.is_empty());
        // The StickerPaste plugin: stickers picked into the box (only while it's on).
        let stickers: Vec<(Id, u8)> =
            self.draft_stickers.get(&ch).filter(|_| self.plugins.enabled(plugins::plugins::sticker_paste::ID).is_some()).cloned().unwrap_or_default();
        let mut unstick = None;
        // The PreviewMessage plugin: its eye, while there's something to show.
        let previewable = self.plugins.enabled(preview_message::ID).is_some()
            && preview_message::offered(&draft, self.uploads.get(&ch).map_or(0, Vec::len))
            && !self.compose.command.as_ref().is_some_and(|d| d.channel == ch);
        let mut preview = false;
        let (mut plus, mut emoji_at, mut remove, mut gif_at) = (None, None, None, None);
        let mut tile_act: Option<(usize, TileAct)> = None;
        // The BetterUploadButton plugin: a click on "+" uploads, a right-click opens its menu.
        let direct_upload = self.plugins.enabled(plugins::plugins::better_upload_button::ID).is_some();
        let mut upload = None;
        let (mut gift, mut sticker_at) = (false, None);
        // The GIF / sticker / emoji buttons (clicks there toggle the picker).
        let mut expr_buttons = Rect::NOTHING;
        let mut typed_colon: Option<usize> = None;
        let replying = self.reply.as_ref().is_some_and(|r| r.channel == ch);
        let mut misspelled: Vec<std::ops::Range<usize>> = Vec::new();
        let mut clicked_word: Option<std::ops::Range<usize>> = None;
        let mut apps = false;
        // Discord: 56 px inside a 1 px border, 8 px corners; over a client theme
        // the gradient with its 50 % black overlay (like the user panel).
        let themed = t.layered();
        let bg_slot = ui.painter().add(egui::Shape::Noop);
        let resp = Frame::none()
            .fill(if themed { Color32::TRANSPARENT } else { t.input_bg })
            .stroke(Stroke::new(1.0_f32, t.border_subtle))
            .rounding(if replying { Rounding { nw: 0.0, ne: 0.0, sw: 8.0, se: 8.0 } } else { Rounding::same(8.0) })
            .inner_margin(Margin { left: 1.0, right: 1.0, top: 1.0, bottom: 1.0 })
            .show(ui, |ui| {
                // StickerPaste's stickers, waiting like Discord's own (a click takes one out).
                if !stickers.is_empty() {
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.add_space(12.0);
                        for (i, &(id, format)) in stickers.iter().enumerate() {
                            let (r, resp) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(r, 8.0, t.bg_hover);
                            }
                            super::expression::paint_sticker(ui, r.shrink(4.0), id, format, resp.hovered(), None);
                            if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Remove")).clicked() {
                                unstick = Some(i);
                            }
                        }
                    });
                    ui.add_space(8.0);
                    let y = ui.cursor().top();
                    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, t.bg_hover));
                }
                // Pending uploads tray.
                if let Some(list) = self.uploads.get(&ch).filter(|l| !l.is_empty()) {
                    ScrollArea::horizontal().id_salt(("uploads", ch.0)).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.add_space(20.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                ui.add_space(12.0);
                                for (i, u) in list.iter().enumerate() {
                                    match upload_tile(ui, &t, u) {
                                        Some(TileAct::Remove) => remove = Some(i),
                                        Some(act) => tile_act = Some((i, act)),
                                        None => {}
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        });
                    });
                    let y = ui.cursor().top();
                    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, t.bg_hover));
                }
                // Discord condenses the right-hand buttons when the box is 450 px
                // wide or less: GIF and sticker go (the emoji picker has their tabs).
                let condensed = ui.available_width() + 2.0 <= 450.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    // "+" upload button: a plain 20 px plus in a 32 px button, 12 px in.
                    ui.add_space(11.0);
                    let (row, b) = ui.allocate_exact_size(vec2(32.0, 56.0), Sense::click());
                    let r = Rect::from_center_size(row.center(), vec2(32.0, 32.0));
                    let open = self.compose.plus_menu.is_some_and(|(c, _, _)| c == ch);
                    let c = if b.hovered() || open { t.interactive_hover } else { t.interactive_normal };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::ADD, icon_font(16.0), c);
                    let b = b.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if b.clicked() && direct_upload {
                        upload = Some(r);
                    } else if b.clicked() || (direct_upload && b.secondary_clicked()) {
                        plus = Some(r);
                    }
                    ui.add_space(16.0);

                    // Gift, GIF, sticker, emoji and Apps sit on the right: 32 px
                    // buttons 8 px apart, 12 px from the edge.
                    let buttons = if condensed { 3.0 } else { 5.0 } + if self.prefs.send_button { 1.0 } else { 0.0 } + if previewable { 1.0 } else { 0.0 };
                    let w = (ui.available_width() - (buttons * 40.0 + 12.0)).max(60.0);
                    // Emoji show as pictures while you type, like Discord: the
                    // layouter leaves a gap for each and the images go on top.
                    // (With typing effects the letters are laid out invisible and
                    // painted below, moved and coloured.)
                    let mut fx_style = super::typing_fx::Style::from_prefs(&self.prefs);
                    if self.prefs.legacy_chat_input {
                        (fx_style.anim, fx_style.color) = (0, 0);
                    }
                    let text_color = if fx_style.active() { Color32::TRANSPARENT } else { t.text_normal };
                    // Names that will be sent as mentions, and links, look like
                    // them while you type (as in Discord).
                    let names = self.mention_names(ch, &draft);
                    let command = self.command_shape(ch);
                    let theme = t.clone();
                    let mut layouter = |ui: &Ui, text: &str, wrap: f32| {
                        // (A picked command's "/name" and option tags come first.)
                        let mut marks: Vec<(std::ops::Range<usize>, Mark)> = command
                            .as_ref()
                            .map(|(label, opts)| super::compose_tools::command_marks(text, label, opts))
                            .unwrap_or_default()
                            .into_iter()
                            .map(|(r, head)| (r, if head { Mark::Command } else { Mark::Option }))
                            .collect();
                        marks.extend(names.spans(text).into_iter().map(|r| (r, Mark::Mention)));
                        marks.extend(composer_link_spans(text).into_iter().map(|r| (r, Mark::Link)));
                        let job = composer_layout(ui, text, FontId::proportional(text_px()), text_color, wrap, &marks, &theme);
                        ui.fonts(|f| f.layout_job(job))
                    };
                    // Typing or pasting with nothing else focused goes back into
                    // the message box (even after clicking in the chat), as in
                    // Discord; focused before the box reads this frame's input.
                    if self.compose.blurred == Some(ch)
                        && self.editing.is_none()
                        && ui.memory(|m| m.focused().is_none())
                        && ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Paste(_))))
                    {
                        self.compose.blurred = None;
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    // Behind the text: the selection on right-to-left rows (below).
                    let rtl_selection = ui.painter().add(Shape::Noop);
                    let mut out = TextEdit::multiline(&mut draft)
                        .id(id)
                        .frame(false)
                        .desired_rows(1)
                        .desired_width(w)
                        .font(FontId::proportional(text_px()))
                        .text_color(t.text_normal)
                        .margin(vec2(4.0, 17.0))
                        .layouter(&mut layouter)
                        .show(ui);
                    if let Some(range) = kept_selection.filter(|_| out.response.hovered()) {
                        out.state.cursor.set_char_range(Some(range));
                        out.state.clone().store(ui.ctx(), id);
                    }
                    paint_rtl_selection(ui, rtl_selection, &out);
                    // The caret never rests inside an emoji: an arrow key steps
                    // over it, a click lands on its nearer side.
                    if let Some(r) = out.state.cursor.char_range() {
                        let p = r.primary.index;
                        if let Some(&(s, n, _)) = composer_emoji_spans(&draft).iter().find(|(s, n, _)| *s < p && p < s + n) {
                            let to = match caret_before.map(|c| c.primary.index) {
                                Some(o) if o >= s + n => s,
                                Some(o) if o <= s => s + n,
                                _ if p - s < s + n - p => s,
                                _ => s + n,
                            };
                            let primary = egui::text::CCursor::new(to);
                            let secondary = if r.secondary.index == p { primary } else { r.secondary };
                            out.state.cursor.set_char_range(Some(egui::text::CCursorRange { primary, secondary }));
                            out.state.clone().store(ui.ctx(), id);
                            ui.ctx().request_repaint();
                        }
                    }
                    let fx_state = fx_style.active().then(|| super::typing_fx::state(ui.ctx(), id));
                    let fx_guard = fx_state.as_ref().map(|s| {
                        let mut st = s.lock().unwrap_or_else(|e| e.into_inner());
                        st.update(&draft, ui.input(|i| i.time));
                        st
                    });
                    let fx = fx_guard.as_deref().map(|state| super::typing_fx::Fx { style: fx_style, state, now: ui.input(|i| i.time), motion: super::animating() });
                    if let Some(fx) = &fx {
                        let skip: Vec<(usize, usize)> = composer_emoji_spans(&draft).iter().map(|(s, n, _)| (*s, *n)).collect();
                        // (The whole box, margins included: letters hop above their line.)
                        let painter = ui.painter().with_clip_rect(out.response.rect.intersect(ui.clip_rect()));
                        fx.paint(&painter, &out.galley, out.galley_pos, &skip, t.text_normal);
                        if fx.moving() {
                            ui.ctx().request_repaint();
                        } else if fx.cycling() && !draft.is_empty() && out.response.has_focus() {
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
                        }
                    }
                    paint_composer_emoji(ui, &out, &draft, &|i| fx.as_ref().map_or(egui::Vec2::ZERO, |f| f.transform(i).0));
                    drop(fx);
                    drop(fx_guard);
                    // The placeholder, with any emoji in the channel's name drawn as
                    // pictures (a plain hint showed them as boxes).
                    if draft.is_empty() {
                        let hint = if t.light { t.text_muted } else { crate::style::rgba(240, 240, 245, 102) };
                        let clip = ui.painter().with_clip_rect(out.response.rect.intersect(ui.clip_rect()));
                        // Too long for the box: cut with "…" like Discord's placeholder.
                        let room = out.response.rect.right() - out.galley_pos.x - 4.0;
                        let width = |s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_string(), FontId::proportional(text_px()), hint).size().x);
                        let mut shown = placeholder.clone();
                        if width(&shown) > room {
                            let chars: Vec<char> = placeholder.chars().collect();
                            let (mut lo, mut hi) = (0usize, chars.len());
                            while lo < hi {
                                let mid = (lo + hi + 1) / 2;
                                let s: String = chars[..mid].iter().collect::<String>() + "…";
                                if width(&s) <= room { lo = mid } else { hi = mid - 1 }
                            }
                            shown = chars[..lo].iter().collect::<String>().trim_end().to_string() + "…";
                        }
                        super::paint_text_emoji(ui, &clip, pos2(out.galley_pos.x, out.response.rect.center().y), &shown, FontId::proportional(text_px()), hint);
                    }
                    // Spell checking: a red wavy line under each misspelled word
                    // (not the one still being typed).
                    let caret = out.cursor_range.filter(|_| out.response.has_focus()).map(|c| char_to_byte(&draft, c.primary.ccursor.index));
                    misspelled = crate::spellcheck::misspelled(&draft, caret);
                    paint_misspellings(ui, &out, &draft, &misspelled);
                    if out.response.secondary_clicked() {
                        // Which word the right-click landed on (for the menu's corrections).
                        clicked_word = out.response.interact_pointer_pos().and_then(|p| {
                            let at = char_to_byte(&draft, out.galley.cursor_from_pos(p - out.galley_pos).ccursor.index);
                            // (Checked without the "word being typed" exception: the
                            // right-click itself has just put the caret in this word,
                            // which used to hide it from the menu's corrections.)
                            crate::spellcheck::misspelled(&draft, None).into_iter().find(|r| at >= r.start && at <= r.end)
                        });
                    }
                    if out.response.changed() {
                        typed_colon = out.cursor_range.map(|c| c.primary.ccursor.index);
                    }
                    let edit = out.response;

                    // One of the right-hand buttons: 32 px wide, the full row tall.
                    let button = |ui: &mut Ui, first: bool| {
                        if !first {
                            ui.add_space(8.0);
                        }
                        let (r, b) = ui.allocate_exact_size(vec2(32.0, 56.0), Sense::click());
                        (r, b.on_hover_cursor(egui::CursorIcon::PointingHand))
                    };

                    if previewable {
                        let (r, b) = button(ui, true);
                        let c = if b.hovered() { t.interactive_hover } else { t.interactive_normal };
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "\u{E7B3}", icon_font(20.0), c);
                        preview = b.on_hover_text(crate::i18n::tr("Preview Message")).clicked();
                    }

                    // Gift button: a gift box (opens Nitro gifting).
                    let (r, b) = button(ui, !previewable);
                    let c = if b.hovered() { t.interactive_hover } else { t.interactive_normal };
                    super::compose_tools::paint_gift(ui.painter(), r.center(), c);
                    gift = b.on_hover_text(crate::i18n::tr("Send a gift")).clicked();

                    if !condensed {
                        // GIF button: Discord's outlined "GIF" glyph.
                        let (r, b) = button(ui, false);
                        expr_buttons = expr_buttons.union(r);
                        let open = self.expression_open(ch, crate::features::ExpressionTab::Gifs);
                        let c = if b.hovered() || open { t.interactive_hover } else { t.interactive_normal };
                        super::paint_icon(ui.painter(), Rect::from_center_size(r.center(), vec2(20.0, 20.0)), icon::GIF, c);
                        if b.on_hover_text(crate::i18n::tr("Open GIF picker")).clicked() {
                            gif_at = Some(r.right_top());
                        }

                        // Sticker button.
                        let (r, b) = button(ui, false);
                        expr_buttons = expr_buttons.union(r);
                        let open = self.expression_open(ch, crate::features::ExpressionTab::Stickers);
                        let c = if b.hovered() || open { t.interactive_hover } else { t.interactive_normal };
                        super::compose_tools::paint_sticker(ui.painter(), r.center(), c);
                        if b.on_hover_text(crate::i18n::tr("Open sticker picker")).clicked() {
                            sticker_at = Some(r.right_top());
                        }
                    }

                    // Emoji button.
                    let (r, b) = button(ui, false);
                    expr_buttons = expr_buttons.union(r);
                    let open = self.expression_open(ch, crate::features::ExpressionTab::Emoji);
                    let c = if b.hovered() || open { t.interactive_hover } else { t.interactive_normal };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon::EMOJI, icon_font(20.0), c);
                    if b.on_hover_text(crate::i18n::tr("Select emoji")).clicked() {
                        emoji_at = Some(r.right_top());
                    }

                    // Apps button (Discord's app launcher: the command list).
                    let (r, b) = button(ui, false);
                    let c = if b.hovered() { t.interactive_hover } else { t.interactive_normal };
                    super::compose_tools::paint_apps(ui.painter(), r.center(), c);
                    apps = b.on_hover_text(crate::i18n::tr("Apps")).clicked();
                    if self.prefs.send_button {
                        let (r, b) = button(ui, false);
                        let ready = !draft.trim().is_empty();
                        let sq = Rect::from_center_size(r.center(), vec2(32.0, 32.0));
                        ui.painter().rect_filled(sq, 8.0, if !ready { t.accent.gamma_multiply(0.4) } else if b.hovered() { t.accent_hover() } else { t.accent });
                        let c = r.center();
                        let plane = [c + vec2(-7.0, -7.0), c + vec2(8.0, 0.0), c + vec2(-7.0, 7.0), c + vec2(-4.0, 0.0)];
                        let ink = if ready { Color32::WHITE } else { crate::style::rgba(255, 255, 255, 120) };
                        ui.painter().add(Shape::convex_polygon(vec![plane[0], plane[1], plane[3]], ink, Stroke::NONE));
                        ui.painter().add(Shape::convex_polygon(vec![plane[3], plane[1], plane[2]], ink, Stroke::NONE));
                        send_clicked = b.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Send Message")).clicked() && ready;
                    }
                    ui.add_space(12.0);
                    edit
                })
                .inner
            });
        let composer_frame = resp.response.rect;
        let resp = resp.inner;
        // Right-click: Discord's Cut / Copy / Paste menu.
        if resp.secondary_clicked() {
            let at = resp.interact_pointer_pos().unwrap_or(resp.rect.center());
            self.compose.text_menu = Some((ch, at, ui.ctx().cumulative_pass_nr()));
            self.compose.text_menu_word = clicked_word.map(|r| {
                let word = draft[r.clone()].to_string();
                crate::spellcheck::request_suggestions(&word);
                (r, word)
            });
            ui.memory_mut(|m| m.request_focus(id));
        }
        self.composer_menu(ui.ctx(), ch, id, &mut draft);
        if let Some(shapes) = super::theme_surface_shapes(ui.ctx(), composer_frame, 8.0, super::surface::PANEL, &t) {
            ui.painter().set(bg_slot, egui::Shape::Vec(shapes));
        }
        if preview {
            self.preview_draft(ch, &draft);
        }
        if apps {
            draft = "/".into();
            self.compose.apps_dismissed = None;
            ui.memory_mut(|m| m.request_focus(id));
        }

        self.compose.composer_rect = Some((ch, composer_frame));
        // The CharacterCounter plugin: "123/2000" under the box's right edge.
        if !draft.is_empty() && self.plugins.enabled(plugins::plugins::character_counter::ID).is_some() {
            use plugins::plugins::character_counter::{Level, level};
            let limit = message_limit(self.store.me.as_ref().and_then(|u| u.premium_type));
            let len = draft.encode_utf16().count();
            let color = match level(len, limit) {
                Level::Fine => t.text_muted,
                Level::Near => Color32::from_rgb(0xf0, 0xb2, 0x32),
                Level::Close => t.danger,
            };
            let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new(("character_counter", ch.0))));
            p.text(composer_frame.right_bottom() + vec2(-4.0, 2.0), Align2::RIGHT_TOP, format!("{len}/{limit}"), crate::style::medium(12.0), color);
        }
        self.track_mention(ui.ctx(), ch, id, &draft);
        if resp.changed() && !draft.trim().is_empty() {
            self.maybe_send_typing(ch);
        }
        // Typing the closing ':' of :name: turns it into the emoji right away
        // (and a space after an emoticon like ":)").
        if let Some(cursor) = typed_colon {
            let count = draft.chars().count();
            if cursor > 0 && draft.chars().nth(cursor - 1).is_some_and(|c| c == ':' || c == ' ') {
                let expanded = self.expand_shortcodes(&draft, ch);
                if expanded != draft {
                    let new_cursor = (cursor + expanded.chars().count()).saturating_sub(count);
                    draft = expanded;
                    if let Some(mut state) = TextEdit::load_state(ui.ctx(), id) {
                        let cc = egui::text::CCursor::new(new_cursor);
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cc)));
                        state.store(ui.ctx(), id);
                    }
                }
            }
        }
        let send = send || send_clicked;
        if send && self.compose.command.as_ref().is_some_and(|d| d.channel == ch) {
            if self.submit_command(ch, &draft) {
                draft.clear();
            }
        } else if send {
            let text = draft.trim().to_string();
            // Over Discord's limit the message isn't sent and stays in the box.
            if let Some(over) = over_limit(&text, self.store.me.as_ref().and_then(|u| u.premium_type)) {
                self.compose.too_long = Some(over);
            } else if self.compose.schedule.is_some_and(|(c, _)| c == ch) {
                if !text.is_empty() {
                    draft.clear();
                    self.send_scheduled(ch, text);
                }
            } else if !text.is_empty() || has_uploads || !stickers.is_empty() {
                draft.clear();
                self.send_message(ch, text);
            }
        }
        self.drafts.insert(ch, draft);
        if let Some(i) = unstick {
            if let Some(list) = self.draft_stickers.get_mut(&ch) {
                list.remove(i);
            }
        }
        if let Some(i) = remove {
            self.remove_upload(ch, i);
        }
        match tile_act {
            Some((i, TileAct::Spoiler)) => {
                if let Some(u) = self.uploads.get_mut(&ch).and_then(|l| l.get_mut(i)) {
                    u.spoiler = !u.spoiler;
                }
            }
            Some((i, TileAct::Edit)) => super::upload_edit::open(&self.ctx, ch, i, self.uploads.get(&ch).and_then(|l| l.get(i))),
            _ => {}
        }
        self.upload_edit_ui(ch);
        if let Some(r) = plus {
            self.toggle_plus_menu(ch, r);
        }
        if let Some(r) = upload {
            // (Where you can't attach files, the menu's other entries.)
            let attach = self.store.channels.get(&ch).and_then(|c| self.store.channel_perms(c)).is_none_or(|p| p & discord::model::permissions::ATTACH_FILES != 0);
            if attach {
                self.compose.plus_menu = None;
                self.pick_files(ch);
            } else {
                self.toggle_plus_menu(ch, r);
            }
        }
        if gift {
            self.open_store_page(crate::features::StorePage::Nitro);
        }
        // GIF / sticker / emoji: one expression picker over the composer's
        // right edge, on that tab (again on the open tab closes it).
        self.compose.expression_buttons = Some(expr_buttons);
        let expr_anchor = composer_frame.right_top();
        for (wanted, tab) in [
            (gif_at, crate::features::ExpressionTab::Gifs),
            (sticker_at, crate::features::ExpressionTab::Stickers),
            (emoji_at, crate::features::ExpressionTab::Emoji),
        ] {
            if wanted.is_some() {
                self.toggle_expression(ch, tab, expr_anchor);
            }
        }

        if edit_last {
            let me = self.store.me_id();
            let last = self.store.messages.get(&ch).and_then(|cm| {
                cm.list
                    .iter()
                    .rev()
                    .find(|m| Some(m.author.id) == me && !m.meta.deleted && !m.meta.pending && editable(m))
                    .map(|m| m.id)
            });
            if let Some(msg) = last {
                self.start_edit(ch, msg);
            }
        }

        // Clicking anywhere off the message box lets go of it: it stops taking what
        // you type until you click it again or open another channel.
        let pressed_off = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !composer_frame.contains(p)));
        if pressed_off {
            self.compose.blurred = Some(ch);
            ui.memory_mut(|m| {
                if m.has_focus(id) {
                    m.surrender_focus(id);
                }
            });
        } else if ui.memory(|m| m.has_focus(id)) || self.compose.blurred.is_some_and(|c| c != ch) {
            self.compose.blurred = None;
        }
        // Otherwise keep the composer focused, like Discord, unless something else wants focus.
        let nothing_focused = ui.memory(|m| m.focused().is_none()) && self.compose.blurred != Some(ch);
        let overlay = self.settings_open
            || self.shortcuts_open
            || self.server_settings_is_open()
            || self.full_profile.is_some()
            || self.quest_video.is_some()
            || self.compose.poll.is_some()
            || self.compose.schedule_dialog.is_some()
            || self.compose.expression.is_some()
            || self.emoji_picker.is_some()
            || self.compose.new_thread.is_some()
            || self.compose.too_long.is_some();
        if nothing_focused && !overlay && self.editing.is_none() && self.context_menu.is_none() {
            ui.memory_mut(|m| m.request_focus(id));
        }

        // Discord: "… is typing…" in the 24 px just above the box (over the
        // chat's bottom edge), names in semibold, after three bouncing dots.
        // With a "Replying to" bar (or a command / schedule bar) on the box,
        // the line moves up above that bar instead of drawing through it.
        let names = self.store.typing_names(ch);
        if !names.is_empty() {
            let bold = FontId::new(12.0, egui::FontFamily::Name(crate::style::BOLD.into()));
            let plain = crate::style::medium(12.0);
            let mut job = egui::text::LayoutJob::default();
            let mut push = |s: &str, strong: bool| {
                let (font, color) = if strong { (bold.clone(), t.text_normal) } else { (plain.clone(), t.text_muted) };
                job.append(s, 0.0, egui::TextFormat { font_id: font, color, ..Default::default() });
            };
            match names.len() {
                1 => {
                    push(&names[0], true);
                    push(crate::i18n::tr(" is typing…"), false);
                }
                2 => {
                    push(&names[0], true);
                    push(crate::i18n::tr(" and "), false);
                    push(&names[1], true);
                    push(crate::i18n::tr(" are typing…"), false);
                }
                _ => push(crate::i18n::tr("Several people are typing…"), false),
            }
            let band_bottom = stack_top.min(composer_frame.top());
            let band = Rect::from_min_max(pos2(composer_frame.left(), band_bottom - 24.0), pos2(composer_frame.right(), band_bottom));
            let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new(("typing", ch.0)))).with_clip_rect(band);
            // The dots bounce only while the window animates (focused, and
            // without Reduced Motion): in the background they stand still and
            // the window stays idle. The NoTypingAnimation plugin stills them too.
            let animate = super::animating() && self.plugins.enabled(plugins::plugins::no_typing_animation::ID).is_none();
            let now = if animate { ui.input(|i| i.time) as f32 } else { 0.0 };
            for k in 0..3 {
                let phase = ((now * 2.4 - k as f32 * 0.35).rem_euclid(1.4) / 1.4 * std::f32::consts::TAU).sin().max(0.0);
                let c = pos2(band.left() + 16.0 + 4.0 + k as f32 * 6.0, band.center().y - phase * 2.0);
                p.circle_filled(c, 2.0, t.text_normal.gamma_multiply(0.5 + 0.5 * phase));
            }
            if let Some(tweaks) = self.plugins.enabled(plugins::plugins::typing_tweaks::ID) {
                self.typing_tweaks_line(ui.ctx(), &p, ch, band, &tweaks.settings);
            } else {
                let galley = p.layout_job(job);
                p.galley(pos2(band.left() + 16.0 + 24.0, band.center().y - galley.size().y / 2.0), galley, t.text_normal);
            }
            if animate {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
    }

    /// TypingTweaks' line: each typist's avatar before their name, names in
    /// their role colour, and the plugin's wording for crowds.
    fn typing_tweaks_line(&self, ctx: &egui::Context, p: &egui::Painter, ch: Id, band: Rect, settings: &plugins::PluginSettings) {
        use plugins::plugins::typing_tweaks::{typing_line, Part};
        let t = &self.theme;
        let typists = self.store.typists(ch);
        let guild = self.store.channels.get(&ch).and_then(|c| c.guild_id);
        let (avatars, colours) = (settings.bool("showAvatars"), settings.bool("showRoleColors"));
        let bold = FontId::new(12.0, egui::FontFamily::Name(crate::style::BOLD.into()));
        let plain = crate::style::medium(12.0);
        // Avatars are images, which need a Ui on the line's own layer.
        let mut lui = egui::Ui::new(ctx.clone(), p.layer_id(), egui::Id::new(("typing_tweaks", ch.0)), egui::UiBuilder::new().max_rect(band));
        lui.set_clip_rect(band);
        let mut x = band.left() + 16.0 + 24.0;
        for part in typing_line(typists.len(), settings.bool("alternativeFormatting")) {
            let (text, font, color) = match part {
                Part::Name(i) => {
                    let Some((user, name)) = typists.get(i) else { continue };
                    if avatars {
                        let url = self.store.users.get(user).map(|u| u.avatar_or_default(32));
                        super::paint_avatar(&lui, Rect::from_min_size(pos2(x, band.center().y - 8.0), vec2(16.0, 16.0)), url, name);
                        x += 20.0;
                    }
                    let roles = guild.and_then(|g| self.store.members.get(&(g, *user))).map(|m| m.roles.as_slice()).unwrap_or_default();
                    let color = if colours { self.store.role_color(guild, roles).map(|c| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)).unwrap_or(t.text_normal) } else { t.text_normal };
                    (name.clone(), bold.clone(), color)
                }
                Part::Strong(s) => (s, bold.clone(), t.text_normal),
                Part::Text(s) => (crate::i18n::tr(s).to_string(), plain.clone(), t.text_muted),
            };
            let galley = p.layout_no_wrap(text, font, color);
            let w = galley.size().x;
            p.galley(pos2(x, band.center().y - galley.size().y / 2.0), galley, color);
            x += w;
        }
    }

    // ---- context menu -------------------------------------------------------

    /// The message box's right-click menu: Cut and Copy (with a selection)
    /// and Paste (text at the caret; files or a picture become uploads).
    fn composer_menu(&mut self, ctx: &egui::Context, ch: Id, id: egui::Id, draft: &mut String) {
        let Some((menu_ch, pos, opened)) = self.compose.text_menu else { return };
        if menu_ch != ch {
            return;
        }
        let t = self.theme.clone();
        let state = TextEdit::load_state(ctx, id);
        let end = draft.chars().count();
        let (a, b) = state
            .as_ref()
            .and_then(|s| s.cursor.char_range())
            .map_or((end, end), |r| (r.primary.index.min(r.secondary.index).min(end), r.primary.index.max(r.secondary.index).min(end)));
        let selected = a != b;
        // ReplaceGoogleSearch: "Search with …" for a selection.
        let search_with = self
            .plugins
            .enabled(plugins::plugins::replace_google_search::ID)
            .filter(|_| selected)
            .and_then(|e| plugins::plugins::replace_google_search::search(&e.settings, ""))
            .map(|(engine, _)| crate::i18n::trf("Search with {engine}", &[("engine", &engine)]));
        let mut choice = None;
        // (The word must still be where it was when the menu opened.)
        let word = self.compose.text_menu_word.clone().filter(|(r, w)| draft.get(r.clone()) == Some(w.as_str()));
        let mut replacement: Option<String> = None;
        let area = egui::Area::new(egui::Id::new("composer_text_menu"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(188.0);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        // On a misspelled word: its corrections, then Add to Dictionary.
                        if let Some((_, word)) = &word {
                            match crate::spellcheck::suggestions(word) {
                                Some(list) if !list.is_empty() => {
                                    for (k, fix) in list.iter().enumerate() {
                                        if text_menu_row(ui, &t, fix, true).clicked() {
                                            choice = Some(10 + k);
                                            replacement = Some(fix.clone());
                                        }
                                    }
                                }
                                Some(_) => {
                                    text_menu_row(ui, &t, "No suggestions", false);
                                }
                                None => {
                                    text_menu_row(ui, &t, "Checking…", false);
                                }
                            }
                            menu_separator(ui, &t);
                            if text_menu_row(ui, &t, "Add to Dictionary", true).clicked() {
                                choice = Some(3);
                            }
                            menu_separator(ui, &t);
                        }
                        for (n, label, enabled) in [(0, "Cut", selected), (1, "Copy", selected), (2, "Paste", true)] {
                            if text_menu_row(ui, &t, label, enabled).clicked() {
                                choice = Some(n);
                            }
                        }
                        if let Some(label) = &search_with {
                            if text_menu_row(ui, &t, label, true).clicked() {
                                choice = Some(5);
                            }
                        }
                        menu_separator(ui, &t);
                        let on = self.prefs.spellcheck;
                        let row = text_menu_row(ui, &t, "Spellcheck", true);
                        // Discord's menu checkbox: filled blurple with a tick when on.
                        let boxr = Rect::from_center_size(pos2(row.rect.right() - 18.0, row.rect.center().y), vec2(18.0, 18.0));
                        if on {
                            ui.painter().rect_filled(boxr, 4.0, t.accent);
                            ui.painter().text(boxr.center(), Align2::CENTER_CENTER, icon::CHECK, icon_font(12.0), Color32::WHITE);
                        } else {
                            ui.painter().rect_stroke(boxr.shrink(0.5), 4.0, Stroke::new(1.0_f32, t.interactive_normal));
                        }
                        if row.clicked() {
                            choice = Some(4);
                        }
                    });
            });
        let byte = |s: &str, ci: usize| s.char_indices().nth(ci).map_or(s.len(), |(i, _)| i);
        let (ba, bb) = (byte(draft, a), byte(draft, b));
        let mut caret = None;
        match choice {
            Some(0) => {
                ctx.copy_text(draft[ba..bb].to_string());
                draft.replace_range(ba..bb, "");
                caret = Some(a);
            }
            Some(1) => ctx.copy_text(draft[ba..bb].to_string()),
            Some(3) => {
                if let Some((_, w)) = &word {
                    crate::spellcheck::add_to_dictionary(w);
                }
            }
            Some(4) => {
                self.prefs.spellcheck = !self.prefs.spellcheck;
                self.save_prefs();
            }
            Some(5) => {
                let found = self.plugins.enabled(plugins::plugins::replace_google_search::ID).and_then(|e| plugins::plugins::replace_google_search::search(&e.settings, &draft[ba..bb]));
                if let Some((_, url)) = found {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }
            }
            Some(n) if n >= 10 => {
                if let (Some((r, _)), Some(fix)) = (&word, replacement) {
                    let before = draft[..r.start].chars().count();
                    draft.replace_range(r.clone(), &fix);
                    caret = Some(before + fix.chars().count());
                }
            }
            Some(_) => match crate::clipboard::read() {
                Some(crate::clipboard::Clip::Text(text)) => {
                    draft.replace_range(ba..bb, &text);
                    caret = Some(a + text.chars().count());
                }
                Some(clip) => self.add_clip(ch, clip),
                None => {}
            },
            None => {}
        }
        if let Some(c) = caret {
            let mut st = state.unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
            st.store(ctx, id);
        }
        let dismissed = ctx.input(|i| i.key_pressed(Key::Escape)) || (area.response.clicked_elsewhere() && ctx.cumulative_pass_nr() > opened + 1);
        if choice.is_some() || dismissed {
            self.compose.text_menu = None;
            self.compose.text_menu_word = None;
            ctx.memory_mut(|m| m.request_focus(id));
            ctx.request_repaint();
        }
    }

    pub fn context_menu_ui(&mut self, ctx: &egui::Context) {
        // Copy Image / Save Image finishing in the background.
        for (text, error) in crate::media_copy::poll(ctx).into_iter().chain(crate::file_save::poll()) {
            self.toast(text, error);
        }
        self.publish_confirm_ui(ctx);
        let Some(cm) = self.context_menu else { return };
        let media = super::menu_media(ctx);
        // A right-clicked link (not the picture's own, which has its rows).
        let link = super::menu_link(ctx).filter(|l| media.as_ref().is_none_or(|(_, ml)| ml != l));
        let emoji_markdown = super::menu_emoji(ctx);
        let expression = super::expression_manager::menu_expression(ctx);
        let expression_rows = expression.as_ref().map(|e| self.expression_rows(e)).unwrap_or_default();
        // The FullSearchContext plugin opens it on search results too, whose
        // message may not be loaded: then only what works from the message
        // itself is offered.
        let loaded = self.store.message(cm.channel, cm.msg).cloned();
        let hit = || match &self.search {
            Some((_, Some(Ok((_, hits))))) => hits.iter().find(|h| h.id == cm.msg && h.channel_id == cm.channel).cloned(),
            _ => None,
        };
        let Some((m, loaded)) = loaded.map(|m| (m, true)).or_else(|| hit().map(|m| (m, false))) else {
            self.context_menu = None;
            return;
        };
        let t = self.theme.clone();
        let mine = Some(m.author.id) == self.store.me_id();
        let live = !m.meta.deleted && !m.meta.pending && !m.meta.failed;
        let can_pin = self.can_pin(cm.channel);
        let can_react = self.can_add_reactions(cm.channel);
        let moderates = self.moderates(cm.channel);
        // "Create Thread", as Discord web decides it: a user's message (not a
        // system one) without a thread yet, in a server text or announcement
        // channel where you may create public threads and read its history.
        const THREAD_PERMS: u64 = 1 << 35 | 1 << 16;
        const HAS_THREAD: u64 = 1 << 5;
        let can_thread = matches!(m.kind, 0 | 19 | 20 | 23 | 26 | 41 | 45 | 47 | 68)
            && m.flags & HAS_THREAD == 0
            && self
                .store
                .channels
                .get(&cm.channel)
                .filter(|c| matches!(c.kind, channel_kind::GUILD_TEXT | channel_kind::GUILD_ANNOUNCEMENT))
                .and_then(|c| Some((c.guild_id?, self.store.channel_perms(c))))
                .is_some_and(|(g, p)| p.unwrap_or_else(|| self.store.guild_perms(g)) & THREAD_PERMS == THREAD_PERMS);
        let plugin_actions = if loaded { self.plugins.message_actions(&m) } else { Vec::new() };
        // The UnsuppressEmbeds plugin: on messages whose embeds you may remove
        // (as Vencord, not your own where you can't embed links).
        let embeds_row = {
            use plugins::plugins::unsuppress_embeds as ue;
            const EMBED_LINKS: u64 = 1 << 14;
            let embeds_allowed = || self.store.channels.get(&cm.channel).is_none_or(|c| c.guild_id.is_none() || self.store.channel_perms(c).is_none_or(|p| p & EMBED_LINKS != 0));
            self.plugins
                .enabled(ue::ID)
                .filter(|_| loaded && live && (moderates || (mine && embeds_allowed())))
                .and_then(|_| ue::menu_row(m.flags, !m.embeds.is_empty()))
        };
        let quick: Vec<String> = self.quick_reactions(4);
        // Discord's bookmark and reminder state lives in the saved-messages
        // list, which its client fetches once at startup; here it is fetched
        // the first time a menu opens and kept for the session.
        let may_ask = self.saved_messages_retry_at.is_none_or(|at| std::time::Instant::now() >= at);
        if loaded && may_ask && !self.api_results.contains_key("saved-messages") && !self.api_pending.contains("saved-messages") {
            self.api("saved-messages", reqwest::Method::GET, "/users/@me/saved-messages?bookmark_ids=true", None);
        }
        let (bookmarked, reminder_due) = self.saved_state(cm.channel, cm.msg);

        enum Choice {
            React(String),
            AddReaction(Pos2),
            Edit,
            Reply,
            Forward,
            CreateThread,
            CopyText,
            Reactions,
            Publish,
            Pin,
            MarkUnread,
            CopyLink,
            Speak,
            Delete,
            /// UnsuppressEmbeds' row.
            ToggleEmbeds,
            CopyId,
            /// Bookmark Message / Remove Bookmark.
            Bookmark(bool),
            /// Remove Reactions' submenu, opened at this point.
            RemoveReactionsMenu(Pos2),
            RemoveAllReactions,
            /// CopyEmojiMarkdown's row.
            CopyEmojiMarkdown,
            Plugin(usize, &'static str),
            CopyImage,
            SaveImage,
            CopyMediaLink,
            OpenMediaLink,
            CopyLinkUrl,
            OpenLinkUrl,
            /// ExpressionManager's rows.
            Expression(plugins::plugins::expression_manager::Act),
        }
        let mut choice = None;
        // Create Reminder / Apps: Discord's submenus, open while their row is
        // hovered (and after, while the pointer is on its way to them).
        enum Sub {
            Reminder(Pos2),
            Apps(Pos2),
        }
        let mut sub = None;

        let area = egui::Area::new(egui::Id::new("message_context_menu"))
            .order(Order::Foreground)
            .fixed_pos(cm.pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(204.0);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        if live && loaded {
                            // Frequently used reactions and "Add Reaction", where you
                            // may add new ones (Discord leaves both out elsewhere).
                            if can_react {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for e in &quick {
                                        let (r, b) = ui.allocate_exact_size(vec2(46.5, 44.0), Sense::click());
                                        let b = b.on_hover_cursor(egui::CursorIcon::PointingHand);
                                        ui.painter().rect_filled(r, 8.0, if b.hovered() { t.bg_hover } else { t.bg_secondary });
                                        let s = if b.hovered() { 26.0 } else { 24.0 };
                                        egui::Image::new(twemoji_url(e)).paint_at(ui, Rect::from_center_size(r.center(), vec2(s, s)));
                                        if b.clicked() {
                                            choice = Some(Choice::React(e.clone()));
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                                let r = menu_row(ui, &t, icon::EMOJI, "Add Reaction", false, true);
                                if r.clicked() {
                                    choice = Some(Choice::AddReaction(r.rect.right_top()));
                                }
                            }
                            // Discord keeps the reactions' rows together, then
                            // the separator, then what the message can do.
                            if !m.reactions.is_empty() && menu_row(ui, &t, icon::EMOJI, "View Reactions", false, false).clicked() {
                                choice = Some(Choice::Reactions);
                            }
                            menu_separator(ui, &t);
                            if mine && editable(&m) && menu_row(ui, &t, icon::EDIT, "Edit Message", false, false).clicked() {
                                choice = Some(Choice::Edit);
                            }
                            if menu_row(ui, &t, icon::REPLY, "Reply", false, false).clicked() {
                                choice = Some(Choice::Reply);
                            }
                            if menu_row(ui, &t, icon::FORWARD, "Forward", false, false).clicked() {
                                choice = Some(Choice::Forward);
                            }
                            if can_thread && menu_row(ui, &t, icon::THREAD, "Create Thread", false, false).clicked() {
                                choice = Some(Choice::CreateThread);
                            }
                            menu_separator(ui, &t);
                        }
                        if menu_row(ui, &t, icon::COPY, "Copy Text", false, false).clicked() {
                            choice = Some(Choice::CopyText);
                        }
                        if loaded && self.can_publish(&m) && menu_row(ui, &t, icon::ANNOUNCEMENT, "Publish", false, false).clicked() {
                            choice = Some(Choice::Publish);
                        }
                        if live {
                            let (glyph, label) = if m.pinned { (icon::UNPIN, "Unpin Message") } else { (icon::PIN, "Pin Message") };
                            if can_pin && menu_row(ui, &t, glyph, label, false, false).clicked() {
                                choice = Some(Choice::Pin);
                            }
                            let bm = menu_row(ui, &t, icon::BOOKMARK, if bookmarked.unwrap_or(false) { "Remove Bookmark" } else { "Bookmark Message" }, false, false);
                            if bm.clicked() {
                                choice = Some(Choice::Bookmark(!bookmarked.unwrap_or(false)));
                            }
                            let rem = menu_row(ui, &t, icon::CLOCK, if reminder_due.is_some() { "Edit Reminder" } else { "Create Reminder" }, false, true);
                            if rem.hovered() || rem.clicked() {
                                sub = Some(Sub::Reminder(rem.rect.right_top() + vec2(12.0, -8.0)));
                            }
                            let apps = menu_row(ui, &t, icon::APPS, "Apps", false, true);
                            if apps.hovered() || apps.clicked() {
                                sub = Some(Sub::Apps(apps.rect.right_top() + vec2(12.0, -8.0)));
                            }
                            if loaded && menu_row(ui, &t, icon::UNREAD, "Mark Unread", false, false).clicked() {
                                choice = Some(Choice::MarkUnread);
                            }
                            if menu_row(ui, &t, icon::LINK, "Copy Message Link", false, false).clicked() {
                                choice = Some(Choice::CopyLink);
                            }
                            if loaded && menu_row(ui, &t, icon::SPEAK, "Speak Message", false, false).clicked() {
                                choice = Some(Choice::Speak);
                            }
                        }
                        // The red rows, as Discord groups them: the reactions'
                        // removals, then the embeds and the deletion.
                        let can_delete = (mine || m.meta.failed || (moderates && live)) && !m.meta.deleted;
                        let can_report = !mine && live && loaded;
                        if (!m.reactions.is_empty() && (mine || moderates)) || can_delete || can_report {
                            menu_separator(ui, &t);
                            // Discord's "Remove Reactions" is a submenu: one
                            // row per emoji reaction.
                            if loaded && !m.reactions.is_empty() && (mine || moderates) {
                                let rr = menu_row(ui, &t, icon::EMOJI, "Remove Reactions", true, true);
                                if rr.clicked() {
                                    choice = Some(Choice::RemoveReactionsMenu(rr.rect.right_top()));
                                }
                            }
                            if loaded && !m.reactions.is_empty() && (mine || moderates) && menu_row(ui, &t, icon::DELETE, "Remove All Reactions", true, false).clicked() {
                                choice = Some(Choice::RemoveAllReactions);
                            }
                            if can_delete {
                                if let Some((label, danger)) = embeds_row {
                                    if menu_row(ui, &t, "\u{E8B9}", label, danger, false).clicked() {
                                        choice = Some(Choice::ToggleEmbeds);
                                    }
                                }
                                if menu_row(ui, &t, icon::DELETE, "Delete Message", true, false).clicked() {
                                    choice = Some(Choice::Delete);
                                }
                            }
                            // (Discord offers no report of your own messages.)
                            if can_report && menu_row(ui, &t, icon::HELP, "Report Message", true, false).clicked() {
                                ui.ctx().data_mut(|d| d.insert_temp(Self::report_msg_id(), (m.channel_id, m.id)));
                            }
                        }
                        menu_separator(ui, &t);
                        if menu_row(ui, &t, icon::ID, "Copy Message ID", false, false).clicked() {
                            choice = Some(Choice::CopyId);
                        }
                        // Discord's "Stats for Nerds" toggle, as a checkbox row.
                        {
                            let on = ui.ctx().data(|d| d.get_temp::<bool>(super::stats_id())).unwrap_or(false);
                            let (rect, resp) = ui.allocate_exact_size(vec2(188.0, 28.0), Sense::click());
                            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 6.0, t.bg_hover);
                            }
                            let bx = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(16.0, 16.0));
                            ui.painter().rect(bx, 3.0, if on { t.accent } else { Color32::TRANSPARENT }, Stroke::new(1.5_f32, t.text_muted));
                            if on {
                                ui.painter().text(bx.center(), Align2::CENTER_CENTER, icon::CHECK, icon_font(12.0), Color32::WHITE);
                            }
                            let label = crate::i18n::tr("Stats for Nerds").to_string();
                            let g = ui.painter().layout_no_wrap(label, FontId::proportional(14.0), Color32::PLACEHOLDER);
                            ui.painter().galley(pos2(rect.left() + 30.0, rect.center().y - g.size().y / 2.0), g, t.text_normal);
                            if resp.clicked() {
                                let on = !ui.ctx().data(|d| d.get_temp::<bool>(super::stats_id())).unwrap_or(false);
                                ui.ctx().data_mut(|d| d.insert_temp(super::stats_id(), on));
                            }
                        }
                        // A right-clicked link, as Discord ends its menu with it.
                        if link.is_some() {
                            menu_separator(ui, &t);
                            if menu_row(ui, &t, icon::LINK, "Copy Link", false, false).clicked() {
                                choice = Some(Choice::CopyLinkUrl);
                            }
                            if menu_row(ui, &t, icon::OPEN_EXTERNAL, "Open Link", false, false).clicked() {
                                choice = Some(Choice::OpenLinkUrl);
                            }
                        }
                        // On a picture, like Discord: the image itself, then its link.
                        // (A video: no Copy Image, and Save Video.)
                        if let Some((_, link)) = &media {
                            let video = super::is_video_link(link);
                            menu_separator(ui, &t);
                            if !video && menu_row(ui, &t, icon::COPY, "Copy Image", false, false).clicked() {
                                choice = Some(Choice::CopyImage);
                            }
                            if menu_row(ui, &t, icon::DOWNLOAD, if video { "Save Video" } else { "Save Image" }, false, false).clicked() {
                                choice = Some(Choice::SaveImage);
                            }
                            menu_separator(ui, &t);
                            if menu_row(ui, &t, icon::LINK, "Copy Media Link", false, false).clicked() {
                                choice = Some(Choice::CopyMediaLink);
                            }
                            if menu_row(ui, &t, icon::OPEN_EXTERNAL, "Open Media Link", false, false).clicked() {
                                choice = Some(Choice::OpenMediaLink);
                            }
                        }
                        if emoji_markdown.is_some() {
                            menu_separator(ui, &t);
                            if menu_row(ui, &t, icon::COPY, "Copy Emoji Markdown", false, false).clicked() {
                                choice = Some(Choice::CopyEmojiMarkdown);
                            }
                        }
                        if !expression_rows.is_empty() {
                            use plugins::plugins::expression_manager::Act;
                            menu_separator(ui, &t);
                            for (act, label) in &expression_rows {
                                let glyph = match act {
                                    Act::Save => icon::DOWNLOAD,
                                    Act::CopyLink => icon::LINK,
                                    Act::OpenLink => icon::OPEN_EXTERNAL,
                                    _ => icon::COPY,
                                };
                                if menu_row(ui, &t, glyph, label, false, false).clicked() {
                                    choice = Some(Choice::Expression(*act));
                                }
                            }
                        }
                        if !plugin_actions.is_empty() {
                            menu_separator(ui, &t);
                            ui.label(bold("  PLUGINS").size(10.5).color(t.text_muted));
                            for (plugin, action) in &plugin_actions {
                                if menu_row(ui, &t, icon::PLUGIN, &action.label, action.danger, false).clicked() {
                                    choice = Some(Choice::Plugin(*plugin, action.id));
                                }
                            }
                        }
                    });
            });

        let clicked_away = area.response.clicked_elsewhere() && ctx.cumulative_pass_nr() > cm.opened_frame + 1;
        let (c, id) = (cm.channel, cm.msg);
        let in_menu = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| area.response.rect.contains(p));
        let close_apps = |ctx: &egui::Context| ctx.data_mut(|d| d.remove::<(Id, Id, Pos2)>(Self::apps_menu_id()));
        match sub {
            Some(Sub::Reminder(at)) => {
                close_apps(ctx);
                if self.reminder_menu.is_none_or(|r| r.msg != id) {
                    self.reminder_menu = Some(ReminderMenu { channel: c, msg: id, pos: at, opened_frame: ctx.cumulative_pass_nr() });
                }
            }
            Some(Sub::Apps(at)) => {
                self.reminder_menu = None;
                if ctx.data(|d| d.get_temp::<(Id, Id, Pos2)>(Self::apps_menu_id())).is_none() {
                    ctx.data_mut(|d| d.insert_temp(Self::apps_menu_id(), (c, id, at)));
                }
            }
            // Another row: the submenu goes.
            None if in_menu => {
                self.reminder_menu = None;
                close_apps(ctx);
            }
            None => {}
        }
        if let Some(choice) = choice {
            self.context_menu = None;
            self.reminder_menu = None;
            close_apps(ctx);
            match choice {
                Choice::React(e) => {
                    self.use_emoji(&e);
                    self.add_reaction(c, id, ReactionEmoji::unicode(&e), false);
                }
                Choice::AddReaction(at) => self.open_emoji_picker(PickerTarget::React { channel: c, msg: id }, at + vec2(8.0, 0.0)),
                Choice::Edit => self.start_edit(c, id),
                Choice::Reply => self.start_reply(c, id),
                Choice::Forward => self.start_forward(c, id),
                Choice::CreateThread => {
                    let default_name = self.default_thread_name(&m);
                    // The panel shows beside its channel, in search's place.
                    self.search = None;
                    if self.current_channel != Some(c) {
                        self.select_channel(Some(c));
                    }
                    self.compose.new_thread = Some(crate::features::ThreadDraft {
                        channel: c,
                        name: String::new(),
                        message: String::new(),
                        private: false,
                        from: Some((id, default_name)),
                        location: "Message",
                    });
                }
                Choice::CopyText => ctx.copy_text(m.content.clone()),
                Choice::Reactions => self.open_reactions(c, id, None),
                Choice::Pin => self.ask_pin(m.clone(), !m.pinned),
                Choice::Publish => self.ask_publish(c, id),
                Choice::MarkUnread => self.mark_unread(c, id),
                Choice::CopyLink if !loaded => {
                    ctx.copy_text(m.link());
                    self.toast(crate::i18n::tr("Message link copied."), false);
                }
                Choice::CopyLink => self.copy_link(c, id),
                Choice::Speak => self.speak(c, id),
                Choice::Delete => self.ask_delete(m.clone()),
                Choice::ToggleEmbeds => {
                    let flags = plugins::plugins::unsuppress_embeds::toggled(m.flags);
                    self.api("suppress_embeds", reqwest::Method::PATCH, format!("/channels/{c}/messages/{id}"), Some(serde_json::json!({ "flags": flags })));
                }
                Choice::CopyId => ctx.copy_text(m.id.to_string()),
                Choice::Bookmark(on) => self.set_bookmark(c, id, on),
                Choice::RemoveReactionsMenu(at) => {
                    self.reactions_menu = Some(ReminderMenu { channel: c, msg: id, pos: at, opened_frame: self.ctx.cumulative_pass_nr() });
                }
                Choice::RemoveAllReactions => self.ask_remove_all_reactions(m.clone()),
                Choice::CopyEmojiMarkdown => {
                    if let Some(md) = emoji_markdown {
                        ctx.copy_text(md);
                    }
                }
                Choice::Plugin(p, a) => self.run_plugin_action(c, id, p, a),
                Choice::Expression(act) => {
                    if let Some(e) = expression.clone() {
                        self.expression_act(e, act);
                    }
                }
                Choice::CopyImage => {
                    if let Some((image, _)) = &media {
                        crate::media_copy::request(image, crate::media_copy::Kind::Copy);
                    }
                }
                Choice::SaveImage => {
                    if let Some((image, _)) = &media {
                        crate::media_copy::request(image, crate::media_copy::Kind::Save);
                    }
                }
                Choice::CopyMediaLink => {
                    if let Some((_, link)) = &media {
                        ctx.copy_text(link.clone());
                    }
                }
                Choice::OpenMediaLink => {
                    if let Some((_, link)) = &media {
                        ctx.open_url(egui::OpenUrl::new_tab(link));
                    }
                }
                Choice::CopyLinkUrl => {
                    if let Some(l) = &link {
                        ctx.copy_text(l.clone());
                    }
                }
                Choice::OpenLinkUrl => {
                    if let Some(l) = &link {
                        super::leaving::open_link(ctx, l);
                    }
                }
            }
        } else if clicked_away || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.context_menu = None;
        }
    }

    /// Discord's "Remove Reactions" submenu: one row per emoji reaction, each
    /// asking its question before Discord's DELETE takes them all.
    pub fn reactions_menu_ui(&mut self, ctx: &egui::Context) {
        let Some(rm) = self.reactions_menu else { return };
        let t = self.theme.clone();
        let Some(m) = self.store.message(rm.channel, rm.msg).cloned() else {
            self.reactions_menu = None;
            return;
        };
        let mut choice = None;
        let area = egui::Area::new(egui::Id::new("reactions_menu"))
            .order(Order::Foreground)
            .fixed_pos(rm.pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(204.0);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        for (i, r) in m.reactions.iter().enumerate() {
                            let (rect, resp) = ui.allocate_exact_size(vec2(188.0, 32.0), Sense::click());
                            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 6.0, t.bg_hover);
                            }
                            let at = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(20.0, 20.0));
                            match (r.emoji.id, r.emoji.name.as_deref()) {
                                (Some(id), _) => egui::Image::new(super::emoji_img(id, r.emoji.animated, 48)).paint_at(ui, at),
                                (None, Some(name)) => egui::Image::new(twemoji_url(name)).paint_at(ui, at),
                                _ => {}
                            }
                            let label = match r.emoji.id {
                                Some(_) => format!(":{}:", r.emoji.name.as_deref().unwrap_or_default()),
                                None => crate::emoji::shortcode_of(r.emoji.name.as_deref().unwrap_or_default()).map(|n| format!(":{n}:")).unwrap_or_else(|| r.emoji.name.clone().unwrap_or_default()),
                            };
                            ui.painter().galley(pos2(rect.left() + 36.0, rect.center().y - 9.0), ui.painter().layout_no_wrap(label, FontId::proportional(14.0), Color32::PLACEHOLDER), t.text_normal);
                            if resp.clicked() {
                                choice = Some(i);
                            }
                        }
                    });
            });
        let clicked_away = area.response.clicked_elsewhere() && ctx.cumulative_pass_nr() > rm.opened_frame + 1;
        if let Some(i) = choice {
            self.reactions_menu = None;
            if let Some(r) = m.reactions.get(i) {
                self.ask_remove_emoji_reactions(m.clone(), r.emoji.clone());
            }
        } else if clicked_away || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.reactions_menu = None;
        }
    }

    /// Discord's "Apps" submenu on a message: the message commands of the
    /// apps here, each run on the message ("No Commands Available" if none).
    pub fn apps_menu_ui(&mut self, ctx: &egui::Context) {
        let Some((ch, msg, pos)) = ctx.data(|d| d.get_temp::<(Id, Id, egui::Pos2)>(Self::apps_menu_id())) else { return };
        let t = self.theme.clone();
        let commands = self.message_commands(ch);
        let mut chosen = None;
        let area = egui::Area::new(egui::Id::new("apps_menu"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(204.0);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let list = match &commands {
                            None => return super::ctx_row(ui, &t, None, crate::i18n::tr("Loading…"), None, false, false).on_hover_cursor(CursorIcon::Default),
                            Some(l) if l.is_empty() => return super::ctx_row(ui, &t, None, crate::i18n::tr("No Commands Available"), None, false, false).on_hover_cursor(CursorIcon::Default),
                            Some(l) => l,
                        };
                        for (i, (name, icon_url, _)) in list.iter().enumerate() {
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 4.0, t.bg_hover);
                            }
                            let av = Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 10.0), vec2(20.0, 20.0));
                            match icon_url {
                                Some(u) => egui::Image::new(u.as_str()).rounding(10.0).paint_at(ui, av),
                                None => {
                                    ui.painter().circle_filled(av.center(), 10.0, t.accent);
                                }
                            }
                            let g = ui.painter().layout_no_wrap(name.clone(), crate::style::medium(14.0), Color32::PLACEHOLDER);
                            ui.painter().galley(pos2(av.right() + 8.0, rect.center().y - g.size().y / 2.0), g, t.interactive_normal);
                            if resp.clicked() {
                                chosen = Some(i);
                            }
                        }
                        ui.allocate_response(vec2(0.0, 0.0), Sense::hover())
                    });
            });
        let clicked_away = area.response.clicked_elsewhere();
        if let Some(cmd) = chosen.and_then(|i| commands.as_ref()?.get(i)).map(|c| c.2.clone()) {
            ctx.data_mut(|d| d.remove::<(Id, Id, egui::Pos2)>(Self::apps_menu_id()));
            self.context_menu = None;
            if let Err(e) = self.run_message_command(ch, msg, &cmd) {
                self.toast(e, true);
            }
        } else if (clicked_away && self.context_menu.is_none()) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.data_mut(|d| d.remove::<(Id, Id, egui::Pos2)>(Self::apps_menu_id()));
        }
        if commands.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// Discord's "Report Message": the reasons its menu endpoint lists and
    /// its submit. The menu's own shape is not in the bundle Discord served,
    /// so the reasons are read off whatever objects name and point at.
    pub fn report_modal_ui(&mut self, ctx: &egui::Context) {
        let Some((channel, msg)) = ctx.data(|d| d.get_temp::<(Id, Id)>(Self::report_msg_id())) else { return };
        let t = self.theme.clone();
        let tag = format!("report-menu:{channel}:{msg}");
        if !self.api_results.contains_key(&tag) && !self.api_pending.contains(&tag) {
            self.api(&tag, reqwest::Method::GET, "/reporting/menu/MESSAGE", None);
        }
        let menu = self.api_results.get(&tag).and_then(|r| r.as_ref().ok()).cloned();
        let reasons = menu.as_ref().map_or_default(Self::report_reasons);
        let mut picked: Option<usize> = None;
        let mut submit = false;
        let closed = super::guild_menu::dialog(ctx, &t, crate::i18n::tr("Report Message"), None, 480.0, |ui| {
            match &menu {
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.add_space(8.0);
                        ui.label(RichText::new(crate::i18n::tr("Loading…")).size(13.0).color(t.text_muted));
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Some(_) if reasons.is_empty() => {
                    ui.label(RichText::new(crate::i18n::tr("Couldn't load the report menu.")).size(13.0).color(t.danger));
                }
                Some(_) => {
                    for (i, (label, _)) in reasons.iter().enumerate() {
                        ui.radio_value(&mut picked, Some(i), label);
                    }
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::tr("Report to Discord")).clicked() && picked.is_some() {
                        submit = true;
                    }
                }
            }
        });
        if closed {
            ctx.data_mut(|d| d.remove::<(Id, Id)>(Self::report_msg_id()));
            self.api_results.remove(&tag);
        }
        if submit {
            if let (Some(i), Some(menu)) = (picked, &menu) {
                let (_, node) = &reasons[i];
                let mut body = serde_json::json!({});
                if let Some(v) = menu.get("version") {
                    body["version"] = v.clone();
                }
                if let Some(v) = menu.get("variant") {
                    body["variant"] = v.clone();
                }
                // Discord's submit body: the path taken and the record, as its
                // own client sends them.
                body["language"] = serde_json::json!(crate::i18n::locale());
                body["breadcrumbs"] = serde_json::json!([node]);
                body["elements"] = serde_json::json!({});
                body["name"] = serde_json::json!("MESSAGE");
                body["channel_id"] = serde_json::json!(channel.to_string());
                body["message_id"] = serde_json::json!(msg.to_string());
                self.api("report-submit", reqwest::Method::POST, "/reporting/MESSAGE", Some(body));
            }
        }
    }

    /// The reasons Discord's report menu lists: its objects that name an
    /// option and point at it.
    fn report_reasons(v: &serde_json::Value) -> Vec<(String, String)> {
        fn walk(v: &serde_json::Value, out: &mut Vec<(String, String)>) {
            match v {
                serde_json::Value::Object(map) => {
                    let label = ["title", "label", "name"].iter().find_map(|k| map.get(*k).and_then(|x| x.as_str()));
                    let node = ["node_ref", "nodeRef", "id", "value"].iter().find_map(|k| map.get(*k).and_then(|x| x.as_str()));
                    if let (Some(label), Some(node)) = (label, node) {
                        out.push((label.to_string(), node.to_string()));
                    }
                    for x in map.values() {
                        walk(x, out);
                    }
                }
                serde_json::Value::Array(a) => {
                    for x in a {
                        walk(x, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        walk(v, &mut out);
        out.dedup();
        out
    }

    /// Discord's card beside a role badge: the role's icon and name, and for
    /// a custom icon what it is, with Discord's sentence and its button.
    pub fn role_popover_ui(&mut self, ctx: &egui::Context) {
        // The header's closure asks for the card through the context's memory
        // (it holds no mutable self); it is taken up here.
        if let Some((guild, role_id, pos)) = ctx.data(|d| d.get_temp::<(Id, Id, Pos2)>(Self::role_open_id())) {
            ctx.data_mut(|d| d.remove::<(Id, Id, Pos2)>(Self::role_open_id()));
            self.role_popover = Some((guild, role_id, pos, ctx.cumulative_pass_nr()));
        }
        let Some((guild, role_id, pos, opened)) = self.role_popover else { return };
        let t = self.theme.clone();
        let Some(gs) = self.store.guilds.get(&guild) else {
            self.role_popover = None;
            return;
        };
        let Some(role) = gs.guild.roles.iter().find(|r| r.id == role_id).cloned() else {
            self.role_popover = None;
            return;
        };
        let color = Color32::from_rgb((role.color >> 16) as u8, (role.color >> 8) as u8, role.color as u8);
        let mut learn = false;
        let area = egui::Area::new(egui::Id::new("role_popover"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(264.0);
                        ui.horizontal(|ui| {
                            match self.store.role_icon(Some(guild), std::slice::from_ref(&role.id)) {
                                Some(url) => {
                                    ui.add(egui::Image::new(url).fit_to_exact_size(vec2(40.0, 40.0)).rounding(8.0));
                                }
                                None => {
                                    let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                                    ui.painter().circle_filled(r.center(), 20.0, color);
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(bold(&role.name).size(16.0).color(t.header_primary));
                        });
                        ui.add_space(6.0);
                        if role.icon.is_some() {
                            ui.label(RichText::new(crate::i18n::trf("Custom Role Icon for {name}. This feature is a part of Server Boosting.", &[("name", &role.name)])).size(13.0).color(t.text_normal));
                            ui.add_space(8.0);
                            if ui.button(crate::i18n::tr("Learn more")).clicked() {
                                learn = true;
                            }
                        }
                    });
            });
        let clicked_away = area.response.clicked_elsewhere() && ctx.cumulative_pass_nr() > opened + 1;
        if learn {
            self.role_popover = None;
            self.boosts_open(guild);
        } else if clicked_away || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.role_popover = None;
        }
    }

    /// Discord's "Create Reminder" popover: the times a message can be set to
    /// come back, beside the menu row that asked for it.
    pub fn reminder_menu_ui(&mut self, ctx: &egui::Context) {
        let Some(rm) = self.reminder_menu else { return };
        let t = self.theme.clone();
        let (_, due) = self.saved_state(rm.channel, rm.msg);
        let mut choice = None;
        let presets = reminder_presets(chrono::Local::now());
        let area = egui::Area::new(egui::Id::new("reminder_menu"))
            .order(Order::Foreground)
            .fixed_pos(rm.pos)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(t.bg_floating)
                    .rounding(8.0)
                    .stroke(Stroke::new(1.0_f32, t.bg_hover))
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(188.0);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        // Discord's "Remind Me" heading.
                        let (r, _) = ui.allocate_exact_size(vec2(188.0, 30.0), Sense::hover());
                        ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, crate::i18n::tr("Remind Me"), FontId::proportional(14.0), t.text_muted);
                        if due.is_some() && super::ctx_row(ui, &t, None, crate::i18n::tr("Remove Reminder"), None, false, true).clicked() {
                            choice = Some(0usize);
                        }
                        if due.is_some() {
                            menu_separator(ui, &t);
                        }
                        for (i, (label, _)) in presets.iter().enumerate() {
                            if super::ctx_row(ui, &t, None, label, None, false, true).clicked() {
                                choice = Some(i + 1);
                            }
                        }
                    });
            });
        let clicked_away = area.response.clicked_elsewhere() && ctx.cumulative_pass_nr() > rm.opened_frame + 1;
        if let Some(choice) = choice {
            self.reminder_menu = None;
            if choice == 0 {
                self.remove_reminder(rm.channel, rm.msg);
            } else {
                // As Discord sends it: an ISO 8601 instant, UTC.
                let when = presets[choice - 1].1.with_timezone(&chrono::Utc);
                self.set_reminder(rm.channel, rm.msg, &when.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string());
            }
        } else if clicked_away || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.reminder_menu = None;
        }
    }
}

/// Discord's reminder times, from `now`: in 30 minutes, 1 hour and 4 hours,
/// tomorrow at 9 AM and next Monday at 9 AM, with their labels.
fn reminder_presets(now: chrono::DateTime<chrono::Local>) -> Vec<(String, chrono::DateTime<chrono::Local>)> {
    use chrono::{Datelike, TimeZone};
    let mut out = vec![
        (crate::i18n::tr("in 30m").to_string(), now + chrono::Duration::minutes(30)),
        (crate::i18n::tr("in 1h").to_string(), now + chrono::Duration::hours(1)),
        (crate::i18n::tr("in 4h").to_string(), now + chrono::Duration::hours(4)),
    ];
    let nine = |d: chrono::NaiveDate| d.and_hms_opt(9, 0, 0).and_then(|n| chrono::Local.from_local_datetime(&n).earliest());
    let today = now.date_naive();
    if let Some(t) = nine(today + chrono::Duration::days(1)) {
        out.push((crate::i18n::trf("Tomorrow at {time}", &[("time", &crate::dates::format(&t, crate::dates::Format::Time))]), t));
    }
    let to_monday = (7 - today.weekday().num_days_from_monday() as i64) % 7;
    if let Some(t) = nine(today + chrono::Duration::days(if to_monday == 0 { 7 } else { to_monday })) {
        out.push((crate::i18n::trf("Monday at {time}", &[("time", &crate::dates::format(&t, crate::dates::Format::Time))]), t));
    }
    out
}

/// Move the cursor down to the next whole point below `origin` (the list's top).
fn pad_to_whole(ui: &mut Ui, origin: f32) {
    let used = ui.cursor().top() - origin;
    let gap = used.ceil() - used;
    if gap > 0.0 {
        ui.add_space(gap);
    }
}

impl Patina {
    /// Discord's richer system messages: "X started a thread: **name**" with the
    /// thread's card, and a closed poll's result ("X's poll **question** has
    /// closed.", the winning answer and "View Poll").
    fn rich_system_message(&self, ui: &mut Ui, m: &Message, actions: &mut Vec<UiAction>) {
        let t = &self.theme;
        let bold = |s: f32| egui::FontId::new(s, egui::FontFamily::Name(crate::style::BOLD.into()));
        match m.kind {
            // "You accepted KEUPL’s friend request. They said: note" (or "KEUPL
            // accepted your friend request. You said: note"), as Discord words
            // it: the name is the other person in the DM and opens their
            // profile; name and note are medium text-strong, the rest muted.
            FRIEND_REQUEST_ACCEPTED => {
                let mine = Some(m.author.id) == self.store.me_id();
                let dm = self.store.channels.get(&m.channel_id).filter(|c| c.kind == channel_kind::DM);
                let other = dm.and_then(|c| c.recipients.first()).cloned().or_else(|| (!mine).then(|| m.author.clone()));
                let name = match (dm, &other) {
                    (Some(c), _) => self.store.label(c),
                    (None, Some(u)) => u.display_name().to_string(),
                    (None, None) => crate::i18n::tr("Someone").to_string(),
                };
                let note = m.content.trim();
                let muted = |ui: &mut Ui, s: &str| {
                    ui.label(RichText::new(s).size(text_px()).color(t.text_muted));
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if mine {
                        muted(ui, crate::i18n::tr("You accepted "));
                    }
                    let r = ui
                        .add(Label::new(RichText::new(&name).font(crate::style::medium(text_px())).color(t.header_primary)).selectable(false).sense(Sense::click()))
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if r.hovered() {
                        ui.painter().hline(r.rect.x_range(), r.rect.bottom() - 2.0, Stroke::new(1.0_f32, t.header_primary));
                        if let Some(u) = &other {
                            self.profiles_wanted.borrow_mut().push((u.id, None));
                        }
                    }
                    if r.clicked() {
                        if let Some(u) = &other {
                            let at = r.interact_pointer_pos().unwrap_or(r.rect.left_bottom());
                            actions.push(UiAction::OpenProfile { user: Box::new(u.clone()), guild: None, pos: at + vec2(12.0, -40.0) });
                        }
                    }
                    match (mine, note.is_empty()) {
                        (true, true) => muted(ui, crate::i18n::tr("’s friend request.")),
                        (true, false) => muted(ui, crate::i18n::tr("’s friend request. They said: ")),
                        (false, true) => muted(ui, crate::i18n::tr(" accepted your friend request.")),
                        (false, false) => muted(ui, crate::i18n::tr(" accepted your friend request. You said: ")),
                    }
                    if !note.is_empty() {
                        ui.label(RichText::new(note).font(crate::style::medium(text_px())).color(t.header_primary));
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(&*format_timestamp(&m.timestamp)).font(crate::style::medium(12.0)).color(t.text_muted));
                });
            }
            18 => {
                let thread = m.message_reference.as_ref().and_then(|r| r.channel_id);
                let name = if m.content.is_empty() { crate::i18n::tr("a thread").to_string() } else { m.content.clone() };
                // "VR started a thread: Name. See all threads." + the time.
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new(self.author_name(m)).font(self.author_font(m, crate::style::medium(text_px()))).color(self.name_color(m)));
                    ui.label(RichText::new(crate::i18n::tr(" started a thread: ")).size(text_px()).color(t.text_muted));
                    let r = ui.add(Label::new(RichText::new(&name).font(crate::style::medium(text_px())).color(t.header_primary)).selectable(false).sense(Sense::click()));
                    if r.hovered() {
                        ui.painter().hline(r.rect.x_range(), r.rect.bottom() - 2.0, Stroke::new(1.0_f32, t.header_primary));
                    }
                    if let Some(id) = thread {
                        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            actions.push(UiAction::OpenThread(id));
                        }
                    }
                    ui.label(RichText::new(crate::i18n::tr(". See all ")).size(text_px()).color(t.text_muted));
                    ui.label(RichText::new(crate::i18n::tr("threads")).font(crate::style::medium(text_px())).color(t.header_primary));
                    ui.label(RichText::new(".").size(text_px()).color(t.text_muted));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&*format_timestamp(&m.timestamp)).font(crate::style::medium(12.0)).color(t.text_muted));
                });
                ui.add_space(-1.0);
                self.thread_card(ui, thread, &name, actions);
            }
            46 => {
                let e = m.embeds.iter().find(|e| e.kind.as_deref() == Some("poll_result"));
                let field = |k: &str| e.and_then(|e| e.fields.iter().find(|f| f.name == k)).map(|f| f.value.clone());
                let question = field("poll_question_text").unwrap_or_else(|| crate::i18n::tr("A poll").into());
                let total: u32 = field("total_votes").and_then(|v| v.parse().ok()).unwrap_or(0);
                let votes: u32 = field("victor_answer_votes").and_then(|v| v.parse().ok()).unwrap_or(0);
                let winner = field("victor_answer_text");
                let emoji = field("victor_answer_emoji_name");
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new(self.author_name(m)).font(self.author_font(m, crate::style::medium(text_px()))).color(self.name_color(m)));
                    ui.label(RichText::new(crate::i18n::tr("’s poll ")).size(text_px()).color(t.text_muted));
                    ui.label(RichText::new(&question).font(crate::style::medium(text_px())).color(t.header_primary));
                    ui.label(RichText::new(crate::i18n::tr(" has closed.")).size(text_px()).color(t.text_muted));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&*format_timestamp(&m.timestamp)).font(crate::style::medium(12.0)).color(t.text_muted));
                });
                ui.add_space(1.0);
                let (card, _) = ui.allocate_exact_size(vec2(ui.available_width().min(380.0), 56.0), Sense::hover());
                ui.painter().rect_filled(card, 8.0, t.bg_secondary);
                ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0_f32, t.border_subtle));
                let p = ui.painter_at(card.shrink2(vec2(12.0, 0.0)));
                let won = winner.is_some() && votes > 0;
                let (line1, line2) = match &winner {
                    Some(w) if votes > 0 => {
                        let pct = if total > 0 { (votes as f32 / total as f32 * 100.0).round() as u32 } else { 0 };
                        let text = match &emoji {
                            Some(e) => format!("{e} {w}"),
                            None => w.clone(),
                        };
                        (text, crate::i18n::trf("Winning answer • {pct}%", &[("pct", &pct)]))
                    }
                    _ => (crate::i18n::tr("There was no winner").to_string(), if total == 1 { crate::i18n::tr("1 vote").to_string() } else { crate::i18n::trf("{total} votes", &[("total", &total)]) }),
                };
                let r = super::paint_text_emoji(ui, &p, pos2(card.left() + 14.0, card.top() + 19.0), &line1, bold(14.0), t.header_primary);
                if won {
                    let c = pos2(r.right() + 10.0, card.top() + 19.0);
                    p.circle_filled(c, 7.0, Color32::from_rgb(0x23, 0xa5, 0x5a));
                    p.text(c, Align2::CENTER_CENTER, icon::CHECK, icon_font(8.0), Color32::WHITE);
                }
                p.text(pos2(card.left() + 14.0, card.top() + 38.0), Align2::LEFT_CENTER, line2, egui::FontId::proportional(12.5), t.text_muted);
                if let Some(poll_msg) = m.message_reference.as_ref().and_then(|r| r.message_id) {
                    let b = Rect::from_min_size(pos2(card.right() - 98.0, card.center().y - 16.0), vec2(86.0, 32.0));
                    let br = ui.interact(b, egui::Id::new(("view_poll", m.id.0)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    ui.painter().rect_filled(b, 8.0, if br.hovered() { crate::style::overlay(0.24) } else { crate::style::overlay(0.14) });
                    ui.painter().text(b.center(), Align2::CENTER_CENTER, crate::i18n::tr("View Poll"), bold(14.0), t.header_primary);
                    if br.clicked() {
                        actions.push(UiAction::JumpTo { channel: m.channel_id, msg: poll_msg });
                    }
                }
            }
            _ => {}
        }
    }
}

/// Discord's chat blocker (web module 786051), in place of the message box:
/// a bordered bar with an icon, a title (and a line under it) and a button
/// on the right. True when the button is clicked.
fn chat_blocker(ui: &mut Ui, t: &crate::style::Theme, id: &'static str, glyph: Option<&str>, title: &str, subtitle: Option<&str>, button: &str) -> bool {
    let mut clicked = false;
    TopBottomPanel::bottom(id)
        .show_separator_line(false)
        .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 16.0, right: 16.0, top: 4.0, bottom: 12.0 }))
        .show_inside(ui, |ui| {
            Frame::none()
                .fill(t.input_bg)
                .stroke(Stroke::new(1.0_f32, t.border_subtle))
                .rounding(8.0)
                .inner_margin(Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(glyph) = glyph {
                            ui.label(RichText::new(glyph).font(icon_font(24.0)).color(t.interactive_normal));
                        }
                        ui.vertical(|ui| {
                            ui.label(bold(title).size(14.0).color(t.header_primary));
                            if let Some(subtitle) = subtitle {
                                ui.label(RichText::new(subtitle).size(12.0).color(t.text_muted));
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            clicked = ui.add(Button::new(bold(button).size(13.0).color(t.header_primary)).fill(t.surface_high)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                        });
                    });
                });
        });
    clicked
}

fn message_limit(premium_type: Option<u8>) -> usize {
    if premium_type == Some(2) { 4000 } else { 2000 }
}

/// (length, limit) when `text` is over Discord's message limit. Discord web
/// allows 4,000 with Nitro (premium type 2; Classic and Basic don't get it)
/// and 2,000 otherwise, and counts as JavaScript does: UTF-16 units, so an
/// emoji outside the basic plane counts as 2.
fn over_limit(text: &str, premium_type: Option<u8>) -> Option<(usize, usize)> {
    let limit = message_limit(premium_type);
    let len = text.encode_utf16().count();
    (len > limit).then_some((len, limit))
}

impl Patina {
    /// Discord's "Your message is too long." alert (its en-US strings), shown
    /// instead of sending. The same modal as "Accept friend request?" (398 px,
    /// 20 px title 24 px in, 16/20 text under it, a 40 px close button), with
    /// one "Okay" button across. Enter, Esc, ✕ or a click on the dim closes it.
    /// (Discord web without Nitro offers Nitro here instead; Patina shows
    /// the same alert to everyone.)
    pub fn message_too_long_ui(&mut self, ctx: &egui::Context) {
        let Some((len, limit)) = self.compose.too_long else { return };
        let t = self.theme.clone();
        const W: f32 = 398.0;
        let ok_id = egui::Id::new("too_long_ok");
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape)) || (ctx.memory(|m| m.has_focus(ok_id)) && ctx.input(|i| i.key_pressed(Key::Enter)));
        close |= super::guild_pages::modal_frame(ctx, &t, "too_long", W, |ui| {
            let text = crate::i18n::trf("Please make your message of {len} characters shorter. We\u{2019}ve set the limit at {limit} characters to be courteous to others.", &[("len", &len), ("limit", &limit)]);
            let mut job = egui::text::LayoutJob::single_section(
                text,
                egui::TextFormat { font_id: FontId::proportional(16.0), color: t.header_secondary, line_height: Some(20.0), ..Default::default() },
            );
            job.wrap.max_width = W - 48.0;
            let body = ui.fonts(|f| f.layout_job(job));
            let h = 24.0 + 24.0 + 8.0 + body.size().y + 8.0 + 16.0 + 40.0 + 8.0 + 16.0;
            let (r, _) = ui.allocate_exact_size(vec2(W, h), Sense::hover());
            ui.painter().text(pos2(r.left() + 24.0, r.top() + 36.0), Align2::LEFT_CENTER, "Your message is too long.", FontId::new(20.0, egui::FontFamily::Name(crate::style::BOLD.into())), t.header_primary);
            let x = Rect::from_min_size(pos2(r.right() - 8.0 - 40.0, r.top() + 8.0), vec2(40.0, 40.0));
            let xr = ui.interact(x, egui::Id::new("too_long_close"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if xr.hovered() {
                ui.painter().rect_filled(x, 8.0, t.bg_hover);
            }
            ui.painter().text(x.center(), Align2::CENTER_CENTER, icon::CLOSE, icon_font(14.0), if xr.hovered() { t.header_primary } else { t.interactive_normal });
            ui.painter().galley(pos2(r.left() + 24.0, r.top() + 56.0), body, t.header_secondary);
            let ok = Rect::from_min_size(pos2(r.left() + 24.0, r.bottom() - 24.0 - 40.0), vec2(W - 48.0, 40.0));
            let okr = ui.interact(ok, ok_id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let fill = if okr.hovered() { t.accent_hover() } else { t.accent };
            ui.painter().rect(ok, 8.0, fill, Stroke::new(1.0_f32, crate::style::rgba(255, 255, 255, 20)));
            ui.painter().text(ok.center(), Align2::CENTER_CENTER, crate::i18n::tr("Okay"), crate::style::medium(16.0), Color32::WHITE);
            close |= xr.clicked() || okr.clicked();
        });
        if close {
            ctx.memory_mut(|m| m.surrender_focus(ok_id));
            self.compose.too_long = None;
            // Back to the message box, which still holds the message.
            self.compose.blurred = None;
        } else {
            ctx.memory_mut(|m| m.request_focus(ok_id));
        }
    }
}

/// The channel and message a forward's footer opens: the original, when its
/// channel is `known` (an inaccessible source leaves the footer inert).
fn forward_source(r: Option<&IncomingReference>, known: impl Fn(Id) -> bool) -> Option<(Id, Id)> {
    let r = r.filter(|r| r.kind == 1)?;
    let channel = r.channel_id.filter(|&c| known(c))?;
    Some((channel, r.message_id?))
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_in_the_box_are_found() {
        let text = "see https://x.com/a, and http://b.org. not ftp://c or https://";
        let found: Vec<&str> = super::composer_link_spans(text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, vec!["https://x.com/a", "http://b.org"]);
    }

    use super::*;

    #[test]
    fn pictures_are_named_like_discords() {
        assert_eq!(media_alt(None, true), "GIF");
        assert_eq!(media_alt(Some("  "), true), "GIF", "an empty description counts as none");
        assert_eq!(media_alt(Some("a cat dancing"), true), "a cat dancing");
        assert_eq!(media_alt(None, false), "Image");
    }

    #[test]
    fn forward_footer_opens_the_original_in_a_known_channel() {
        let fwd = IncomingReference { kind: 1, message_id: Some(Id(7)), channel_id: Some(Id(3)), guild_id: Some(Id(1)) };
        assert_eq!(forward_source(Some(&fwd), |c| c == Id(3)), Some((Id(3), Id(7))));
        // A channel Patina can't see, a reply, or no message: nothing to open.
        assert_eq!(forward_source(Some(&fwd), |_| false), None);
        assert_eq!(forward_source(Some(&IncomingReference { kind: 0, ..fwd.clone() }), |_| true), None);
        assert_eq!(forward_source(Some(&IncomingReference { message_id: None, ..fwd }), |_| true), None);
        assert_eq!(forward_source(None, |_| true), None);
    }

    #[test]
    fn messages_over_discords_limit_are_held_back() {
        assert_eq!(over_limit(&"a".repeat(2000), None), None);
        assert_eq!(over_limit(&"a".repeat(2001), None), Some((2001, 2000)));
        // Only Nitro raises it; Classic (1) and Basic (3) keep 2,000.
        assert_eq!(over_limit(&"a".repeat(4000), Some(2)), None);
        assert_eq!(over_limit(&"a".repeat(2001), Some(1)), Some((2001, 2000)));
        assert_eq!(over_limit(&"a".repeat(2001), Some(3)), Some((2001, 2000)));
        // Counted as JavaScript counts: 1,001 emoji are 2,002 units.
        assert_eq!(over_limit(&"😀".repeat(1001), None), Some((2002, 2000)));
    }

    #[test]
    fn a_jump_from_the_bottom_keeps_the_target_in_view() {
        let ctx = egui::Context::default();
        let mut offset = 0.0;
        for frame in 0..6 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500.0, 300.0))),
                time: Some(frame as f64 / 60.0),
                ..Default::default()
            };
            let jump = frame == 3;
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let list = message_scroll_area(Id(1), !jump).show(ui, |ui| {
                        ui.add_space(300.0);
                        if jump {
                            let row = Rect::from_min_size(ui.cursor().min, vec2(1.0, 30.0));
                            ui.scroll_to_rect(row, Some(Align::Center));
                        }
                        ui.add_space(2100.0);
                    });
                    offset = list.state.offset.y;
                });
            });
            if frame == 2 {
                assert!(offset > 2000.0);
            }
        }
        assert!((60.0..300.0).contains(&offset), "offset after jumping: {offset}");
    }
}
