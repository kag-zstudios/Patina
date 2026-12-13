//! Rencord's ReviewDB on profiles: "User Reviews", with a box to write one,
//! Delete on your own and Report on the rest (each a second click to confirm).

use crate::app::RustCord;
use discord::model::User;
use eframe::egui::{self, RichText, TextEdit, Ui};
use rencord::plugins::review_db as rdb;

impl RustCord {
    pub(super) fn review_db_section(&self, ui: &mut Ui, t: &crate::style::Theme, user: &User) {
        let Some(p) = self.rencord.enabled(rdb::ID) else { return };
        ui.add_space(16.0);
        ui.label(RichText::new(crate::i18n::tr("User Reviews")).size(12.0).strong().color(t.header_primary));
        ui.add_space(6.0);
        let me = self.store.me_id();
        let blocked = self.plugin_net.rdb_me.as_ref().and_then(|m| m.blocked_users.clone()).unwrap_or_default();
        match self.rdb_reviews(user.id) {
            None => {
                ui.label(RichText::new(crate::i18n::tr("Loading…")).size(13.0).color(t.text_muted));
            }
            Some(Err(why)) => {
                ui.label(RichText::new(why).size(13.0).color(t.text_muted));
            }
            Some(Ok(r)) if r.has_opted_out => {
                ui.label(RichText::new(crate::i18n::tr("User opted out")).size(13.0).color(t.text_muted));
                return;
            }
            Some(Ok(r)) => {
                let shown = rdb::shown(&p.settings, r, &blocked);
                if !shown.iter().any(|r| !r.is_system()) {
                    ui.label(RichText::new(crate::i18n::tr("No reviews yet")).size(13.0).color(t.text_muted));
                }
                for review in shown {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&review.sender.username).size(13.0).strong().color(t.header_primary));
                        if !p.settings.bool("hideTimestamps") && review.timestamp > 0 {
                            if let Some(d) = chrono::DateTime::from_timestamp(review.timestamp, 0) {
                                ui.label(RichText::new(d.format("%d/%m/%Y").to_string()).size(11.0).color(t.text_muted));
                            }
                        }
                        if review.is_system() {
                            return;
                        }
                        let own = me.is_some_and(|m| m.to_string() == review.sender.discord_id);
                        let (verb, call) = if own { ("Delete", rdb::delete(review.id)) } else { ("Report", rdb::report(review.id)) };
                        let armed = *self.plugin_net.rdb_armed.borrow() == Some((review.id, verb));
                        let label = if armed { format!("{verb}? Click again") } else { verb.to_string() };
                        let colour = if armed || own { t.danger } else { t.text_muted };
                        let r = ui.add(egui::Label::new(RichText::new(label).size(11.0).color(colour)).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                        if r.clicked() {
                            if armed {
                                *self.plugin_net.rdb_armed.borrow_mut() = None;
                                self.plugin_net.rdb_actions.borrow_mut().push((user.id, call));
                            } else {
                                *self.plugin_net.rdb_armed.borrow_mut() = Some((review.id, verb));
                            }
                        }
                    });
                    ui.add(egui::Label::new(RichText::new(&review.comment).size(14.0).color(t.text_normal)).wrap());
                    ui.add_space(6.0);
                }
            }
        }
        if Some(user.id) == me {
            return;
        }
        if rdb::token(&p.settings).is_none() {
            let r = ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Authorise with ReviewDB to write a review")).size(12.0).color(t.text_link)).sense(egui::Sense::click()));
            if r.on_hover_text(crate::i18n::tr("Opens Discord's authorisation page in your browser; paste ReviewDB's token into the plugin's settings afterwards.")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(rdb::AUTHORIZE_URL));
            }
            return;
        }
        let mut drafts = self.plugin_net.rdb_drafts.borrow_mut();
        let draft = drafts.entry(user.id).or_default();
        let hint = crate::i18n::trf("Review @{name}", &[("name", &user.username)]);
        let id = egui::Id::new(("reviewdb_draft", user.id.0));
        let r = ui.add(TextEdit::multiline(draft).id(id).hint_text(hint).desired_rows(1).desired_width(f32::INFINITY).char_limit(1000));
        let enter = r.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        let submit = ui.add_enabled(!draft.trim().is_empty(), egui::Button::new(crate::i18n::tr("Submit Review"))).clicked();
        if (enter || submit) && !draft.trim().is_empty() {
            let call = rdb::add(user.id, draft.trim());
            self.plugin_net.rdb_actions.borrow_mut().push((user.id, call));
        }
    }
}
