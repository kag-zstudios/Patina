//! "Publish" in announcement channels: a message is sent on to every server
//! following the channel (`POST /channels/{ch}/messages/{id}/crosspost`),
//! after Discord's "Publish Message" question.

use crate::app::Patina;
use discord::model::{channel_kind, Id, Message};
use eframe::egui::{self, vec2, Align2, Color32, CursorIcon, Sense};

/// Message flags: already published, and a copy published from elsewhere.
const CROSSPOSTED: u64 = 1 << 0;
const IS_CROSSPOST: u64 = 1 << 1;
const MANAGE_MESSAGES: u64 = 1 << 13;
const SEND_MESSAGES: u64 = 1 << 11;

/// `api_results` tag of the publish request.
const TAG: &str = "crosspost";

/// Whether Discord offers "Publish": a user's message (or reply) in an
/// announcement channel, not published yet nor a copy itself, and yours
/// (where you may send) or one you may manage.
pub fn publishable(channel_kind: u8, m: &Message, mine_and_sends: bool, manages: bool) -> bool {
    channel_kind == channel_kind::GUILD_ANNOUNCEMENT
        && matches!(m.kind, 0 | 19)
        && m.flags & (CROSSPOSTED | IS_CROSSPOST) == 0
        && !m.meta.deleted
        && !m.meta.pending
        && !m.meta.failed
        && (mine_and_sends || manages)
}

/// The message whose "Publish Message" question is open (context memory).
fn confirm_id() -> egui::Id {
    egui::Id::new("publish_confirm")
}

impl Patina {
    pub(super) fn can_publish(&self, m: &Message) -> bool {
        let Some(c) = self.store.channels.get(&m.channel_id) else { return false };
        let Some(guild) = c.guild_id else { return false };
        let has = |bit: u64| match self.store.channel_perms(c) {
            Some(p) => p & bit != 0,
            None => self.store.has_perm(guild, bit),
        };
        let mine = Some(m.author.id) == self.store.me_id();
        publishable(c.kind, m, mine && has(SEND_MESSAGES), has(MANAGE_MESSAGES))
    }

    /// Ask "Publish Message" about `msg`.
    pub(super) fn ask_publish(&self, channel: Id, msg: Id) {
        self.ctx.data_mut(|d| d.insert_temp(confirm_id(), (channel, msg)));
    }

    /// The question, while open, and the request's failure, if it fails.
    pub(super) fn publish_confirm_ui(&mut self, ctx: &egui::Context) {
        if let Some(Err(e)) = self.api_take(TAG) {
            self.toast(crate::i18n::trf("Couldn't publish the message: {e}", &[("e", &e)]), true);
        }
        let Some((channel, msg)) = ctx.data(|d| d.get_temp::<(Id, Id)>(confirm_id())) else { return };
        let t = self.theme.clone();
        let (mut publish, mut cancel) = (false, false);
        let open = super::compose_tools::modal(ctx, &t, "publish_confirm_modal", "Publish", 408.0, true, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("This message will be sent to all servers following this channel. You can edit or delete this message later, and it will update correspondingly in each following server.")).size(16.0).color(t.header_secondary));
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (label, primary) in [("Publish", true), ("Cancel", false)] {
                        let text = crate::i18n::tr(label);
                        let w = ui.painter().layout_no_wrap(text.to_string(), crate::style::medium(14.0), Color32::WHITE).size().x + 32.0;
                        let (r, resp) = ui.allocate_exact_size(vec2(w.max(96.0), 38.0), Sense::click());
                        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        let fill = match (primary, resp.hovered()) {
                            (true, false) => t.accent,
                            (true, true) => t.accent_hover(),
                            (false, false) => crate::style::overlay(0.12),
                            (false, true) => t.controls.hover,
                        };
                        ui.painter().rect_filled(r, 8.0, fill);
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, crate::style::medium(14.0), if primary { Color32::WHITE } else { t.header_primary });
                        if resp.clicked() {
                            if primary {
                                publish = true;
                            } else {
                                cancel = true;
                            }
                        }
                    }
                });
            });
        });
        publish |= open && ctx.input(|i| i.key_pressed(egui::Key::Enter));
        if publish {
            self.api(TAG, reqwest::Method::POST, format!("/channels/{channel}/messages/{msg}/crosspost"), None);
        }
        if publish || cancel || !open {
            ctx.data_mut(|d| d.remove::<(Id, Id)>(confirm_id()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::publishable;
    use discord::model::{channel_kind, Message};

    #[test]
    fn only_unpublished_announcements_can_be_published() {
        let m = Message::default();
        assert!(publishable(channel_kind::GUILD_ANNOUNCEMENT, &m, true, false));
        assert!(publishable(channel_kind::GUILD_ANNOUNCEMENT, &m, false, true));
        assert!(!publishable(channel_kind::GUILD_ANNOUNCEMENT, &m, false, false));
        assert!(!publishable(channel_kind::GUILD_TEXT, &m, true, true));
        let published = Message { flags: 1, ..Default::default() };
        assert!(!publishable(channel_kind::GUILD_ANNOUNCEMENT, &published, true, true));
        let copy = Message { flags: 2, ..Default::default() };
        assert!(!publishable(channel_kind::GUILD_ANNOUNCEMENT, &copy, true, true));
        let system = Message { kind: 7, ..Default::default() };
        assert!(!publishable(channel_kind::GUILD_ANNOUNCEMENT, &system, true, true));
    }
}
