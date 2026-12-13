//! Rencord's ServerInfo (Vencord's): what RustCord knows of a server, from
//! what Discord already sent, and which of your friends, blocked and ignored
//! users are in it.

use super::guild_menu::dialog;
use crate::app::RustCord;
use crate::dates::{Format, Shown};
use crate::store::Relation;
use crate::style::{bold, Theme};
use discord::model::{channel_kind, Id, User};
use eframe::egui::{self, vec2, Grid, RichText, ScrollArea, Sense, Ui};
use rencord::plugins::server_info as si;

impl RustCord {
    pub(super) fn server_info_dialog(&mut self, ctx: &egui::Context, g: Id, tab: &mut Option<Relation>) -> bool {
        // Like Vencord: the people Discord hasn't said are in the server
        // yet are asked about once, by ID, as Discord's client asks for
        // members it hasn't cached.
        let people = tab.map(|rel| {
            let found = self.store.relation_members(g, rel);
            for chunk in found.unasked.chunks(100) {
                self.store.members_requested.extend(chunk.iter().map(|u| (g, *u)));
                self.backend.send(crate::backend::Command::RequestMembers { guild: g, users: chunk.to_vec() });
            }
            let mut people: Vec<(String, User)> = found.members.iter().filter_map(|u| self.relation_user(*u)).map(|u| (self.store.name_in(Some(g), None, &u), u)).collect();
            people.sort_by_cached_key(|(name, _)| name.to_lowercase());
            people
        });
        let t = self.theme.clone();
        let Some(gs) = self.store.guilds.get(&g) else { return true };
        let guild = &gs.guild;
        let dash = || "-".to_string();
        let when = |unix: i64| crate::dates::cached(unix, Shown::Format(Format::LongDateTime)).to_string();
        let owner = guild.owner_id.map_or_else(dash, |o| match self.store.users.get(&o) {
            Some(u) => self.store.name_in(Some(g), None, u),
            None => o.to_string(),
        });
        let joined = guild.joined_at.as_deref().map(|iso| crate::dates::cached_iso(iso, Shown::Format(Format::LongDateTime)).to_string()).filter(|s| !s.is_empty());
        let (level, boosts) = super::guild_pages::boost_level(guild);
        let members = match super::sidebar::guild_counts_for_tip(&self.store, g) {
            Some((0, n)) => super::guild_pages::group_digits(n),
            Some((online, n)) => crate::i18n::trf("{online} online, {total} members", &[("online", &super::guild_pages::group_digits(online)), ("total", &super::guild_pages::group_digits(n))]),
            None => "?".into(),
        };
        let channels = gs.channels.iter().filter_map(|c| self.store.channels.get(c)).filter(|c| channel_kind::is_listed(c.kind) && c.kind != channel_kind::GUILD_CATEGORY).count();
        let rows: [(&str, String); 11] = [
            ("Server Owner", owner),
            ("Created At", when((g.timestamp_ms() / 1000) as i64)),
            ("Joined At", joined.unwrap_or_else(dash)),
            ("Vanity Link", guild.vanity_url_code.as_ref().map_or_else(dash, |c| format!("discord.gg/{c}"))),
            ("Preferred Locale", guild.preferred_locale.clone().unwrap_or_else(dash)),
            ("Verification Level", guild.verification_level.map_or("?", si::verification_level).to_string()),
            ("Server Boosts", crate::i18n::trf("{count} (Level {level})", &[("count", &boosts), ("level", &level)])),
            ("Members", members),
            ("Channels", channels.to_string()),
            ("Roles", guild.roles.len().saturating_sub(1).to_string()),
            ("Emoji and Stickers", format!("{} / {}", guild.emojis.len(), guild.stickers.len())),
        ];
        let features: Vec<String> = guild.features.iter().flatten().map(|f| si::feature_name(f)).collect();
        // ShowHiddenThings: what Discord's client shows only to moderators.
        let hidden: Vec<(&str, bool)> = self.rencord.enabled(rencord::plugins::show_hidden_things::ID).map(|e| rencord::plugins::show_hidden_things::server_flags(&e.settings, guild.features.as_deref().unwrap_or_default())).unwrap_or_default();
        let icon = guild.icon_url(128);
        let name = guild.name.clone();
        let mut opened: Option<User> = None;
        let close = dialog(ctx, &t, "Server Info", None, 520.0, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                super::paint_avatar(ui, r, icon, &name);
                ui.add_space(12.0);
                ui.label(bold(&name).size(20.0).color(t.header_primary));
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                for (to, label) in [(None, "Server Info"), (Some(Relation::Friends), "Friends"), (Some(Relation::Blocked), "Blocked Users"), (Some(Relation::Ignored), "Ignored Users")] {
                    if ui.selectable_label(*tab == to, crate::i18n::tr(label)).clicked() {
                        *tab = to;
                    }
                }
            });
            ui.add_space(16.0);
            if let Some(people) = &people {
                opened = people_list(ui, &t, people);
                return;
            }
            Grid::new("server_info_rows").num_columns(2).spacing(vec2(24.0, 10.0)).show(ui, |ui| {
                for (label, value) in &rows {
                    ui.label(bold(crate::i18n::tr(label)).size(14.0).color(t.header_secondary));
                    ui.label(RichText::new(value).size(14.0).color(t.text_normal));
                    ui.end_row();
                }
                for (label, on) in &hidden {
                    ui.label(bold(crate::i18n::tr(label)).size(14.0).color(t.header_secondary));
                    ui.label(RichText::new(crate::i18n::tr(if *on { "Yes" } else { "No" })).size(14.0).color(t.text_normal));
                    ui.end_row();
                }
            });
            if !features.is_empty() {
                features_list(ui, &t, &features);
            }
        });
        // (Vencord opens the full profile; the dialog would cover it.)
        if let Some(user) = opened {
            self.open_full_profile(user, Some(g));
            return true;
        }
        close
    }

    /// A user you have a relationship with, from what RustCord keeps of them.
    fn relation_user(&self, id: Id) -> Option<User> {
        self.store.users.get(&id).or_else(|| self.store.relationships.get(&id)?.user.as_ref()).cloned()
    }
}

/// Avatar and name of each; the one clicked.
fn people_list(ui: &mut Ui, t: &Theme, people: &[(String, User)]) -> Option<User> {
    if people.is_empty() {
        ui.label(RichText::new(crate::i18n::tr("No one RustCord knows of.")).size(14.0).color(t.text_muted));
        return None;
    }
    let mut clicked = None;
    ScrollArea::vertical().max_height(ui.ctx().screen_rect().height() * 0.5).auto_shrink([false, true]).show(ui, |ui| {
        for (name, user) in people {
            let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(row, 6.0, crate::style::overlay(0.08));
            }
            let avatar = egui::Rect::from_min_size(row.left_top() + vec2(8.0, 6.0), vec2(32.0, 32.0));
            super::paint_avatar(ui, avatar, Some(user.avatar_or_default(64)), name);
            let text = egui::pos2(avatar.right() + 12.0, row.center().y);
            ui.painter().text(text, egui::Align2::LEFT_CENTER, name, crate::style::medium(15.0), t.header_primary);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                clicked = Some(user.clone());
            }
        }
    });
    clicked
}

fn features_list(ui: &mut Ui, t: &Theme, features: &[String]) {
    ui.add_space(16.0);
    ui.label(bold(crate::i18n::tr("Features")).size(14.0).color(t.header_secondary));
    ui.add_space(6.0);
    egui::ScrollArea::vertical().max_height(160.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(features.join(", ")).size(13.0).color(t.text_muted)).wrap());
    });
}
