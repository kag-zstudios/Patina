//! Discord's "Modify Attachment" for a file waiting in the message box (the
//! pencil on its tile): its name, its description (alt text) and "Mark as
//! spoiler", saved back onto the upload.

use crate::app::Patina;
use crate::features::PendingUpload;
use discord::model::Id;
use eframe::egui::{self, vec2, Align2, Color32, CursorIcon, FontFamily, FontId, Sense, Stroke, TextEdit, Ui};

/// Where the dialog's state lives (the context's memory).
fn state_id() -> egui::Id {
    egui::Id::new("upload_edit")
}

/// The dialog's fields while it's open.
#[derive(Clone)]
struct Edit {
    channel: Id,
    index: usize,
    /// The upload it was opened for (so a removed one doesn't get the edit).
    uri: String,
    name: String,
    description: String,
    spoiler: bool,
}

/// Open it for `channel`'s upload `index`.
pub fn open(ctx: &egui::Context, channel: Id, index: usize, upload: Option<&PendingUpload>) {
    let Some(u) = upload else { return };
    let e = Edit { channel, index, uri: u.uri.clone(), name: u.name.clone(), description: u.description.clone(), spoiler: u.spoiler };
    ctx.data_mut(|d| d.insert_temp(state_id(), e));
}

fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(crate::style::BOLD.into()))
}

/// A field's caption, as Discord's form titles.
fn caption(ui: &mut Ui, t: &crate::style::Theme, text: &str) {
    ui.label(egui::RichText::new(crate::i18n::tr(text)).font(strong(14.0)).color(t.header_primary));
    ui.add_space(8.0);
}

fn field(ui: &mut Ui, t: &crate::style::Theme, text: &mut String, hint: &str, limit: usize) {
    egui::Frame::none().fill(t.input_bg).rounding(8.0).stroke(Stroke::new(1.0_f32, t.border_subtle)).inner_margin(egui::Margin::symmetric(10.0, 10.0)).show(ui, |ui| {
        ui.add(TextEdit::singleline(text).frame(false).desired_width(f32::INFINITY).font(FontId::proportional(16.0)).hint_text(crate::i18n::tr(hint)).char_limit(limit));
    });
    ui.add_space(16.0);
}

impl Patina {
    /// The dialog, while open for one of `channel`'s uploads.
    pub(super) fn upload_edit_ui(&mut self, channel: Id) {
        let ctx = self.ctx.clone();
        let Some(mut e) = ctx.data(|d| d.get_temp::<Edit>(state_id())) else { return };
        let still = self.uploads.get(&e.channel).and_then(|l| l.get(e.index)).is_some_and(|u| u.uri == e.uri);
        if e.channel != channel || !still {
            ctx.data_mut(|d| d.remove::<Edit>(state_id()));
            return;
        }
        let t = self.theme.clone();
        let mut save = false;
        let mut cancel = false;
        let title = e.name.clone();
        let open = super::compose_tools::modal(&ctx, &t, "upload_edit_modal", &title, 440.0, true, |ui| {
            caption(ui, &t, "Filename");
            field(ui, &t, &mut e.name, "", 1024);
            caption(ui, &t, "Description (alt text)");
            field(ui, &t, &mut e.description, "Add a description", 1024);
            ui.checkbox(&mut e.spoiler, egui::RichText::new(crate::i18n::tr("Mark as spoiler")).size(16.0).color(t.header_primary));
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (label, primary) in [("Save", true), ("Cancel", false)] {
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
                                save = true;
                            } else {
                                cancel = true;
                            }
                        }
                    }
                });
            });
        });
        save |= open && ctx.input(|i| i.key_pressed(egui::Key::Enter));
        if save {
            if let Some(u) = self.uploads.get_mut(&e.channel).and_then(|l| l.get_mut(e.index)) {
                // (An emptied name keeps the old one; Discord's SPOILER_ comes from the box.)
                let name = e.name.trim();
                if !name.is_empty() {
                    u.name = crate::features::spoiler_name(name, false);
                }
                u.description = e.description.trim().to_string();
                u.spoiler = e.spoiler;
            }
        }
        if save || cancel || !open {
            ctx.data_mut(|d| d.remove::<Edit>(state_id()));
        } else {
            ctx.data_mut(|d| d.insert_temp(state_id(), e));
        }
    }
}
