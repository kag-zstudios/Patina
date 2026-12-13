//! Rencord's ShowHiddenChannels (Vencord's): what a channel you can't see
//! shows in place of its messages. Everything comes from what Discord
//! already sent; nothing is asked of it (its messages would only be refused).

use crate::app::RustCord;
use crate::dates::{Format, Shown};
use crate::store::Store;
use crate::style::{bold, icon, icon_font, Theme};
use discord::model::{channel_kind, Channel, Id};
use eframe::egui::{self, vec2, Align, CentralPanel, Frame, Layout, Margin, RichText, ScrollArea, TopBottomPanel, Ui};

/// Discord's name for a kind of channel, for "This is a hidden … channel".
fn kind_name(kind: u8) -> &'static str {
    match kind {
        channel_kind::GUILD_VOICE => "voice",
        channel_kind::GUILD_STAGE_VOICE => "stage",
        channel_kind::GUILD_ANNOUNCEMENT => "announcement",
        channel_kind::GUILD_FORUM => "forum",
        channel_kind::GUILD_MEDIA => "media",
        channel_kind::GUILD_CATEGORY => "category",
        _ => "text",
    }
}

impl RustCord {
    /// The open channel is one you can't see: its header, then what's known
    /// of it (Vencord's lock screen).
    pub(super) fn hidden_channel_ui(&mut self, ui: &mut Ui, channel: &Channel) {
        let t = self.theme.clone();
        let name = Store::list_label(channel);
        TopBottomPanel::top("chat_header")
            .exact_height(super::HEADER)
            .frame(Frame::none().fill(t.page(t.bg_primary)).inner_margin(Margin { left: 15.0, right: 8.0, top: 0.0, bottom: 0.0 }))
            .show_inside(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(super::locked_icon(super::channel_icon(channel.kind))).font(icon_font(20.0)).color(t.channel_default));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&name).font(crate::style::medium(16.0)).color(t.header_primary));
                });
            });
        CentralPanel::default().frame(Frame::none().fill(t.page(t.bg_primary))).show_inside(ui, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.set_max_width(520.0_f32.min(ui.available_width() - 32.0));
                    ui.add_space(64.0);
                    ui.label(RichText::new(icon::LOCK).font(icon_font(64.0)).color(t.interactive_normal));
                    ui.add_space(16.0);
                    let title = crate::i18n::trf("This is a hidden {kind} channel.", &[("kind", &crate::i18n::tr(kind_name(channel.kind)))]);
                    ui.label(bold(title).size(24.0).color(t.header_primary));
                    ui.add_space(8.0);
                    ui.label(RichText::new(crate::i18n::tr("You can't see its messages.")).size(16.0).color(t.text_muted));
                    ui.add_space(24.0);
                    self.hidden_channel_details(ui, &t, channel);
                });
            });
        });
    }

    fn hidden_channel_details(&self, ui: &mut Ui, t: &Theme, channel: &Channel) {
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            let heading = |ui: &mut Ui, text: &str| {
                ui.add_space(12.0);
                ui.label(bold(crate::i18n::tr(text)).size(12.0).color(t.text_muted));
                ui.add_space(4.0);
            };
            if let Some(topic) = channel.topic.as_deref().filter(|s| !s.is_empty()) {
                heading(ui, "Topic");
                ui.add(egui::Label::new(RichText::new(topic).size(15.0).color(t.text_normal)).wrap());
            }
            heading(ui, "Created");
            ui.label(RichText::new(&*crate::dates::cached((channel.id.timestamp_ms() / 1000) as i64, Shown::Format(Format::LongDateTime))).size(15.0).color(t.text_normal));
            if let Some(last) = channel.last_message_id {
                heading(ui, "Last message");
                ui.label(RichText::new(&*crate::dates::cached((last.timestamp_ms() / 1000) as i64, Shown::Format(Format::LongDateTime))).size(15.0).color(t.text_normal));
            }
            // Who's connected to a voice channel is still sent.
            if channel_kind::is_voice(channel.kind) {
                let users = self.store.voice.get(&channel.id).map(Vec::as_slice).unwrap_or_default();
                heading(ui, "In the channel");
                if users.is_empty() {
                    ui.label(RichText::new(crate::i18n::tr("Nobody")).size(15.0).color(t.text_muted));
                } else {
                    let names: Vec<String> = users.iter().map(|u| self.hidden_member_name(channel.guild_id, *u)).collect();
                    ui.add(egui::Label::new(RichText::new(names.join(", ")).size(15.0).color(t.text_normal)).wrap());
                }
            }
            heading(ui, "Who can see it");
            match self.store.channel_viewers(channel) {
                None => {
                    let note = "Discord hides the name, topic and permissions of channels you can't see, so RustCord can't tell who can.";
                    ui.add(egui::Label::new(RichText::new(crate::i18n::tr(note)).size(14.0).color(t.text_muted)).wrap());
                }
                Some(v) => {
                    let roles = channel.guild_id.and_then(|g| self.store.guilds.get(&g)).map(|g| &g.guild.roles);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for r in v.roles.iter().filter_map(|id| roles.and_then(|rs| rs.iter().find(|r| r.id == *id))) {
                            super::profile::role_chip(ui, t, r, false, channel.id, t.border_subtle);
                        }
                    });
                    let people: Vec<String> = v.owner.into_iter().chain(v.members.iter().copied()).map(|u| self.hidden_member_name(channel.guild_id, u)).collect();
                    if !people.is_empty() {
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(people.join(", ")).size(15.0).color(t.text_normal)).wrap());
                    }
                }
            }
            ui.add_space(32.0);
        });
    }

    /// Someone's name in the server, or their ID while RustCord doesn't know them.
    fn hidden_member_name(&self, guild: Option<Id>, user: Id) -> String {
        match self.store.users.get(&user) {
            Some(u) => self.store.name_in(guild, None, u),
            None => user.to_string(),
        }
    }
}
