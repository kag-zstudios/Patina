//! Rencord's Decor on your own profile: pick one of your Decor decorations
//! or a preset (or none). Making new ones isn't supported here.

use crate::app::RustCord;
use eframe::egui::{self, vec2, RichText, Ui};
use rencord::plugins::decor;

impl RustCord {
    pub(super) fn decor_picker(&self, ui: &mut Ui, t: &crate::style::Theme) {
        let Some(p) = self.rencord.enabled(decor::ID) else { return };
        ui.add_space(16.0);
        ui.label(RichText::new(crate::i18n::tr("Decor")).size(12.0).strong().color(t.header_primary));
        ui.add_space(6.0);
        if decor::token(&p.settings).is_none() {
            let r = ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Authorise with Decor to pick a decoration")).size(12.0).color(t.text_link)).sense(egui::Sense::click()));
            if r.on_hover_text(crate::i18n::tr("Opens Discord's authorisation page in your browser; paste Decor's token into the plugin's settings afterwards.")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(decor::AUTHORIZE_URL));
            }
            return;
        }
        self.plugin_net.decor_picker_drawn.set(true);
        let mut groups: Vec<(String, &[decor::Decoration])> = Vec::new();
        if let Some(mine) = self.plugin_net.decor_mine.as_deref().filter(|m| !m.is_empty()) {
            groups.push((crate::i18n::tr("Your decorations").to_string(), mine));
        }
        for preset in self.plugin_net.decor_presets.iter().flatten().filter(|p| !p.decorations.is_empty()) {
            groups.push((preset.name.clone(), &preset.decorations));
        }
        if ui.small_button(crate::i18n::tr("No decoration")).clicked() {
            *self.plugin_net.decor_pick.borrow_mut() = Some(None);
        }
        if groups.is_empty() {
            ui.label(RichText::new(crate::i18n::tr("Loading…")).size(13.0).color(t.text_muted));
            return;
        }
        for (name, decorations) in groups {
            ui.label(RichText::new(name).size(12.0).color(t.text_muted));
            ui.horizontal_wrapped(|ui| {
                for d in decorations {
                    let url = decor::asset_url(&d.asset(), false);
                    let r = ui.add(egui::Image::new(url).fit_to_exact_size(vec2(48.0, 48.0)).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let r = match &d.alt {
                        Some(alt) => r.on_hover_text(alt),
                        None => r,
                    };
                    if r.clicked() {
                        *self.plugin_net.decor_pick.borrow_mut() = Some(Some(d.hash.clone()));
                    }
                }
            });
        }
    }
}
