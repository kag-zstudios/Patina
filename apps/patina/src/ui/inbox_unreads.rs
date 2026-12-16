//! The Inbox's "Unreads" tab: the channels with messages you haven't read,
//! newest first, each as a card with what of them Patina has loaded and
//! Discord's "Mark As Read" check at its corner.

use super::chat::UiAction;
use crate::app::Patina;
use crate::store::Store;
use crate::style::{icon, icon_font, Theme};
use discord::model::{Id, Message};
use eframe::egui::{self, pos2, vec2, Align2, CursorIcon, FontId, Frame, Rect, RichText, Sense, Stroke, Ui};

/// At most this many channels, and messages per channel.
const MAX_CHANNELS: usize = 25;
const MAX_MESSAGES: usize = 5;

/// Where the open tab is remembered (true: Unreads).
pub fn tab_id() -> egui::Id {
    egui::Id::new("inbox_unreads_tab")
}

/// The newest `max` of `list`'s messages after `last_read`.
pub fn unread_tail(list: &[Message], last_read: Option<Id>, max: usize) -> &[Message] {
    let start = list.iter().position(|m| last_read.is_none_or(|r| m.id > r)).unwrap_or(list.len());
    let unread = &list[start..];
    &unread[unread.len().saturating_sub(max)..]
}

impl Patina {
    /// Unread channels, the one with the newest message first.
    fn unread_channels(&self) -> Vec<Id> {
        let mut ids: Vec<(Id, Id)> = self.store.channels.values().filter(|c| self.store.is_unread(c.id)).map(|c| (c.id, c.last_message_id.unwrap_or(c.id))).collect();
        ids.sort_by(|a, b| b.1.cmp(&a.1));
        ids.into_iter().take(MAX_CHANNELS).map(|(id, _)| id).collect()
    }

    /// The tab's cards. True when one was clicked (the inbox closes).
    pub(super) fn inbox_unreads_ui(&self, ui: &mut Ui, t: &Theme, actions: &mut Vec<UiAction>) -> bool {
        let ids = self.unread_channels();
        if ids.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(crate::style::bold(crate::i18n::tr("You're all caught up!")).size(16.0).color(t.header_primary));
                ui.add_space(4.0);
                ui.label(RichText::new(crate::i18n::tr("New messages in your channels and DMs will show up here.")).size(14.0).color(t.text_muted));
            });
            ui.add_space(40.0);
            return false;
        }
        let mut clicked = false;
        for id in ids {
            let Some(c) = self.store.channels.get(&id) else { continue };
            let last_read = self.store.read_states.get(&id).and_then(|r| r.last_read);
            let msgs = self.store.messages.get(&id).map_or(&[][..], |cm| unread_tail(&cm.list, last_read, MAX_MESSAGES));
            let guild = c.guild_id.and_then(|g| self.store.guilds.get(&g));
            let (title, sub) = match guild {
                Some(g) => (Store::channel_label(c), Some(g.guild.name.clone())),
                None => (self.store.label(c), None),
            };
            let icon_url = guild.and_then(|g| g.guild.icon_url(64)).or_else(|| c.recipients.first().map(|u| u.avatar_or_default(64)));
            let mut check = Rect::NOTHING;
            let card = Frame::none().fill(t.bg_floating).rounding(12.0).stroke(Stroke::new(1.0_f32, t.border_subtle)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let (h, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
                let pic = Rect::from_min_size(pos2(h.left() + 12.0, h.top() + 14.0), vec2(32.0, 32.0));
                match &icon_url {
                    Some(u) => egui::Image::new(u.as_str()).rounding(if guild.is_some() { 8.0 } else { 16.0 }).paint_at(ui, pic),
                    None => {
                        ui.painter().rect_filled(pic, 8.0, t.bg_primary);
                        ui.painter().text(pic.center(), Align2::CENTER_CENTER, icon::HASH, icon_font(16.0), t.header_primary);
                    }
                }
                // Discord's "Mark As Read": a round check at the card's corner.
                // (The card takes the clicks; one on the check marks it read.)
                check = Rect::from_center_size(pos2(h.right() - 28.0, h.center().y), vec2(32.0, 32.0));
                let over = ui.rect_contains_pointer(check);
                ui.painter().circle_filled(check.center(), 16.0, if over { t.bg_hover } else { t.bg_secondary });
                ui.painter().text(check.center(), Align2::CENTER_CENTER, icon::CHECK, icon_font(16.0), if over { t.interactive_hover } else { t.interactive_normal });
                let x = pic.right() + 12.0;
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(pos2(x, h.top()), pos2(check.left() - 8.0, h.bottom())));
                let name_y = if sub.is_some() { h.top() + 22.0 } else { h.center().y };
                let name_font = FontId::new(16.0, egui::FontFamily::Name(crate::style::BOLD.into()));
                if guild.is_some() {
                    clip.text(pos2(x + 8.0, name_y), Align2::CENTER_CENTER, icon::HASH, icon_font(16.0), t.channel_default);
                    clip.text(pos2(x + 18.0, name_y), Align2::LEFT_CENTER, &title, name_font, t.header_primary);
                } else {
                    clip.text(pos2(x, name_y), Align2::LEFT_CENTER, &title, name_font, t.header_primary);
                }
                if let Some(g) = &sub {
                    clip.text(pos2(x, h.top() + 40.0), Align2::LEFT_CENTER, g, crate::style::medium(12.0), t.text_muted);
                }
                for m in msgs {
                    self.inbox_message(ui, t, m, actions);
                }
                ui.add_space(12.0);
            });
            let hit = ui.interact(card.response.rect, egui::Id::new(("inbox_unread_hit", id.0)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let on_check = ui.rect_contains_pointer(check);
            let hit = hit.on_hover_text(crate::i18n::tr(if on_check { "Mark As Read" } else { "Jump" }));
            if hit.clicked() && on_check {
                actions.push(UiAction::MarkRead(id));
            } else if hit.clicked() {
                clicked = true;
                actions.push(match msgs.first() {
                    Some(m) => UiAction::OpenMessage { channel: id, msg: m.id },
                    None => UiAction::SelectChannel(id),
                });
            }
            ui.add_space(16.0);
        }
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::unread_tail;
    use discord::model::{Id, Message};

    #[test]
    fn the_newest_unread_messages_are_shown() {
        let list: Vec<Message> = (1..=8).map(|i| Message { id: Id(i), ..Default::default() }).collect();
        let ids = |s: &[Message]| s.iter().map(|m| m.id.0).collect::<Vec<_>>();
        assert_eq!(ids(unread_tail(&list, Some(Id(5)), 5)), vec![6, 7, 8]);
        assert_eq!(ids(unread_tail(&list, Some(Id(1)), 3)), vec![6, 7, 8]);
        assert_eq!(ids(unread_tail(&list, None, 2)), vec![7, 8]);
        assert!(unread_tail(&list, Some(Id(8)), 5).is_empty());
    }
}
