//! Discord's invite embed: a message with a server invite link gets the
//! server's card under it (icon, name, online and member counts, and
//! "Join", or "Joined" when you're in it). The invite is looked up once per
//! code (`GET /invites/{code}?with_counts=true`); joining goes the way "Join
//! a Server" does (`AddServerRequest::Join`).

use super::chat::UiAction;
use crate::app::Patina;
use crate::style::{Theme, BOLD};
use discord::model::{Id, Message};
use eframe::egui::{self, vec2, Align2, Color32, CursorIcon, FontFamily, FontId, Rect, Sense, Ui};

/// `api_results` tag of an invite's lookup.
pub fn tag(code: &str) -> String {
    format!("invite:{code}")
}

/// What the lookup asks Discord for.
pub fn path(code: &str) -> String {
    format!("/invites/{code}?with_counts=true&with_expiration=true")
}

/// The invite codes linked in `text`, first seen first, each once (Discord
/// shows one card per invite).
pub fn invite_codes(text: &str) -> Vec<String> {
    const HOSTS: [&str; 3] = ["discord.gg/", "discord.com/invite/", "discordapp.com/invite/"];
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    loop {
        let hit = HOSTS.iter().filter_map(|p| rest.find(p).map(|i| (i, i + p.len()))).min();
        let Some((start, i)) = hit else { break };
        // A host inside another name ("notdiscord.gg/") isn't Discord's.
        let before = rest[..start].chars().next_back();
        let own_host = before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '.'));
        let len = rest[i..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(rest.len() - i);
        let code = &rest[i..i + len];
        if own_host && !code.is_empty() && code.len() <= 64 && !out.iter().any(|c| c == code) {
            out.push(code.to_string());
        }
        rest = &rest[i + len..];
    }
    out
}

/// Discord's green button (`--button-positive-background`), rest / hovered / pressed.
const GREEN: [Color32; 3] = [Color32::from_rgb(0x24, 0x80, 0x46), Color32::from_rgb(0x1a, 0x63, 0x34), Color32::from_rgb(0x15, 0x56, 0x2b)];
/// The status dots: online green and offline grey.
const ONLINE: Color32 = Color32::from_rgb(0x23, 0xa5, 0x5a);
const OFFLINE: Color32 = Color32::from_rgb(0x80, 0x84, 0x8e);

const WIDTH: f32 = 432.0;
const PAD: f32 = 16.0;
const ICON: f32 = 50.0;

fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// A server invite, as the card shows it.
struct Card {
    guild: Id,
    name: String,
    icon: Option<String>,
    online: Option<u64>,
    members: Option<u64>,
}

fn card(v: &serde_json::Value) -> Option<Card> {
    let g = &v["guild"];
    let guild = Id::from_value(&g["id"])?;
    let icon = g["icon"].as_str().map(|h| {
        let ext = if h.starts_with("a_") { "gif" } else { "png" };
        format!("https://cdn.discordapp.com/icons/{guild}/{h}.{ext}?size=128")
    });
    Some(Card {
        guild,
        name: g["name"].as_str().unwrap_or_default().to_string(),
        icon,
        online: v["approximate_presence_count"].as_u64(),
        members: v["approximate_member_count"].as_u64(),
    })
}

impl Patina {
    /// The invite cards for the links in `m`'s text.
    pub(super) fn invite_cards(&self, ui: &mut Ui, m: &Message, actions: &mut Vec<UiAction>) {
        if m.content.is_empty() || super::HIDE_INVITES.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let mine = self.store.me_id() == Some(m.author.id);
        for code in invite_codes(&m.content) {
            let tag = tag(&code);
            let found = self.api_result(&tag);
            if found.is_none() && !self.api_busy(&tag) {
                actions.push(UiAction::FetchInvite(code.clone()));
            }
            ui.add_space(4.0);
            match found {
                Some(Ok(v)) => match card(v) {
                    Some(c) => self.invite_card(ui, &code, &c, mine, actions),
                    // An invite to a group DM or to be friends: no server card.
                    None => continue,
                },
                Some(Err(_)) => {
                    let sub = if mine { crate::i18n::tr("Try sending a new invite!").to_string() } else { crate::i18n::trf("Ask {username} for a new invite!", &[("username", &self.author_name(m))]) };
                    let header = crate::i18n::tr(if mine { "You sent an invite, but…" } else { "You received an invite, but…" });
                    self.invite_frame(ui, header, |ui, t, rect| {
                        let icon = Rect::from_min_size(rect.min, vec2(ICON, ICON));
                        ui.painter().rect_filled(icon, 16.0, t.bg_tertiary);
                        ui.painter().text(icon.center(), Align2::CENTER_CENTER, "?", strong(24.0), t.text_muted);
                        let x = icon.right() + 16.0;
                        ui.painter().text(egui::pos2(x, icon.top() + 4.0), Align2::LEFT_TOP, crate::i18n::tr("Invalid Invite"), strong(16.0), t.danger);
                        ui.painter().text(egui::pos2(x, icon.top() + 26.0), Align2::LEFT_TOP, sub, FontId::proportional(14.0), t.header_secondary);
                    });
                }
                None => {
                    self.invite_frame(ui, crate::i18n::tr("Resolving Invite"), |ui, t, rect| {
                        let icon = Rect::from_min_size(rect.min, vec2(ICON, ICON));
                        ui.painter().rect_filled(icon, 16.0, t.bg_tertiary);
                        let bar = Rect::from_min_size(icon.right_top() + vec2(16.0, 6.0), vec2(160.0, 14.0));
                        ui.painter().rect_filled(bar, 7.0, t.bg_tertiary);
                        ui.painter().rect_filled(bar.translate(vec2(0.0, 22.0)).with_max_x(bar.left() + 110.0), 7.0, t.bg_tertiary);
                    });
                }
            }
        }
    }

    /// The card's box and header; `body` paints the 50 px row under it.
    fn invite_frame(&self, ui: &mut Ui, header: &str, body: impl FnOnce(&mut Ui, &Theme, Rect)) {
        let t = &self.theme;
        let w = ui.available_width().min(WIDTH);
        let (rect, _) = ui.allocate_exact_size(vec2(w, PAD + 16.0 + 12.0 + ICON + PAD), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        ui.painter().rect_filled(rect, 8.0, t.bg_secondary);
        let inner = rect.shrink(PAD);
        let galley = ui.painter().layout(header.to_uppercase(), strong(12.0), t.header_secondary, inner.width());
        ui.painter().galley(inner.min, galley, t.header_secondary);
        let row = Rect::from_min_max(inner.min + vec2(0.0, 28.0), inner.max);
        body(ui, t, row);
    }

    fn invite_card(&self, ui: &mut Ui, code: &str, c: &Card, mine: bool, actions: &mut Vec<UiAction>) {
        let joined = self.store.guilds.contains_key(&c.guild);
        let joining = self.open_when_joined == Some(c.guild);
        let header = crate::i18n::tr(if mine { "You sent an invite to join a server" } else { "You've been invited to join a server" });
        self.invite_frame(ui, header, |ui, t, row| {
            let p = ui.painter().clone();
            let icon = Rect::from_min_size(row.min, vec2(ICON, ICON));
            match &c.icon {
                Some(url) => egui::Image::new(url.as_str()).rounding(16.0).paint_at(ui, icon),
                None => {
                    p.rect_filled(icon, 16.0, t.bg_primary);
                    p.text(icon.center(), Align2::CENTER_CENTER, super::acronym(&c.name), FontId::proportional(18.0), t.header_primary);
                }
            }
            // The button, at the right; the name and counts fill what's left.
            let label = crate::i18n::tr(if joined { "Joined" } else { "Join" });
            let lw = p.layout_no_wrap(label.to_string(), crate::style::medium(14.0), Color32::WHITE).size().x;
            let bw = (lw + 32.0).max(60.0);
            let button = Rect::from_center_size(egui::pos2(row.right() - bw / 2.0, icon.center().y), vec2(bw, 40.0));
            let resp = ui.interact(button, egui::Id::new(("invite_join", code)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let state = if resp.is_pointer_button_down_on() { 2 } else { usize::from(resp.hovered()) };
            // "Joined" is the same button faded: it opens the server.
            let fill = if joined || joining { GREEN[0].gamma_multiply(0.5) } else { GREEN[state] };
            p.rect_filled(button, 8.0, fill);
            p.text(button.center(), Align2::CENTER_CENTER, label, crate::style::medium(14.0), Color32::WHITE);
            if resp.clicked() && !joining {
                actions.push(UiAction::JoinInvite { code: code.to_string(), guild: c.guild });
            }
            let x = icon.right() + 16.0;
            let text_w = (button.left() - 16.0 - x).max(20.0);
            let mut job = egui::text::LayoutJob::simple_singleline(c.name.clone(), strong(16.0), t.header_primary);
            job.wrap = egui::text::TextWrapping { max_width: text_w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
            let name = p.layout_job(job);
            p.galley(egui::pos2(x, icon.top() + 4.0), name, t.header_primary);
            // "● 1,234 Online  ● 5,678 Members"
            let mut cx = x;
            let y = icon.top() + 34.0;
            for (dot, n, text) in [(ONLINE, c.online, "{count} Online"), (OFFLINE, c.members, "{count} Members")] {
                let Some(n) = n else { continue };
                p.circle_filled(egui::pos2(cx + 4.0, y), 4.0, dot);
                cx += 12.0;
                let s = crate::i18n::trf(text, &[("count", &super::popups::group_digits(n))]);
                let r = p.text(egui::pos2(cx, y), Align2::LEFT_CENTER, s, FontId::proportional(14.0), t.header_secondary);
                cx = r.right() + 8.0;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::invite_codes;

    #[test]
    fn invite_links_are_found_once_each() {
        assert_eq!(invite_codes("join https://discord.gg/abc-123 now"), vec!["abc-123"]);
        assert_eq!(invite_codes("discord.com/invite/Xyz?event=1 and discordapp.com/invite/q"), vec!["Xyz", "q"]);
        assert_eq!(invite_codes("discord.gg/abc discord.gg/abc"), vec!["abc"]);
        assert!(invite_codes("no links, notdiscord.gg/abc, discord.gg/ alone").is_empty());
        assert!(invite_codes("").is_empty());
    }
}
