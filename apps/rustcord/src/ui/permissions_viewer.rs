//! Rencord's PermissionsViewer (Vencord's): what someone may do in a server,
//! or in one of its channels, and which roles or overwrites let them. Read
//! only, from what RustCord already knows.

use super::guild_menu::{dialog, GuildDialog};
use super::server_settings::{BOTH, PERM_GROUPS, TEXT, VOICE};
use crate::app::RustCord;
use crate::store::{permission_grants, Grant, Grants};
use crate::style::{bold, icon, icon_font, Theme};
use discord::model::{channel_kind, Id, Role};
use eframe::egui::{self, vec2, Align, Layout, RichText, ScrollArea, Ui};
use rencord::plugins::permissions_viewer as pv;

impl RustCord {
    /// "View Permissions": `user`'s in `guild`, with the tab of `channel`
    /// (opened on it when `on_channel`).
    pub(super) fn open_permissions(&mut self, guild: Id, user: Id, channel: Option<Id>, on_channel: bool) {
        self.guild_dialog = Some(GuildDialog::Permissions { guild, user, channel, on_channel: on_channel && channel.is_some() });
    }

    /// The open channel, if it's one of `guild`'s (where a member's
    /// permissions can be shown too).
    pub(super) fn permissions_channel(&self, guild: Id) -> Option<Id> {
        self.current_channel.filter(|c| self.store.channels.get(c).is_some_and(|c| c.guild_id == Some(guild) && !self.store.is_hidden(c)))
    }

    pub(super) fn permissions_dialog(&mut self, ctx: &egui::Context, g: Id, user: Id, channel: Option<Id>, on_channel: &mut bool) -> bool {
        let t = self.theme.clone();
        let Some(gs) = self.store.guilds.get(&g) else { return true };
        let lowest_first = self.rencord.enabled(pv::ID).is_some_and(|e| pv::lowest_first(&e.settings));
        let me = self.store.me_id() == Some(user);
        // (Someone's profile in the server knows their roles too.)
        let roles = if me {
            self.store.my_roles.get(&g)
        } else {
            self.store.members.get(&(g, user)).map(|m| &m.roles).or_else(|| self.profile_for(user, Some(g))?.guild_member.as_ref().map(|m| &m.roles))
        };
        let name = match self.store.users.get(&user) {
            Some(u) => self.store.name_in(Some(g), None, u),
            None => user.to_string(),
        };
        // A thread's permissions are its channel's.
        let channel = channel.and_then(|c| self.store.channels.get(&c));
        let source = channel.map(|c| match c.parent_id.filter(|_| channel_kind::is_thread(c.kind)).and_then(|p| self.store.channels.get(&p)) {
            Some(parent) => parent,
            None => c,
        });
        let on = *on_channel && source.is_some();
        let grants = permission_grants(&gs.guild, user, roles.map_or(&[][..], Vec::as_slice), source.filter(|_| on).map(|c| c.permission_overwrites.as_slice()));
        let subtitle = crate::i18n::trf("{name} in {server}", &[("name", &name), ("server", &gs.guild.name)]);
        let channel_tab = channel.map(|c| format!("#{}", crate::store::Store::list_label(c)));
        // A channel's page lists its kind's permissions (a category's, both).
        let scope = match source {
            Some(c) if c.kind == channel_kind::GUILD_CATEGORY => BOTH,
            Some(c) if channel_kind::is_voice(c.kind) => VOICE,
            _ => TEXT,
        };
        let role = |id: Id| gs.guild.roles.iter().find(|r| r.id == id);
        let mut switch_to = None;
        let close = dialog(ctx, &t, "Permissions", Some(&subtitle), 560.0, |ui| {
            if let Some(tab) = &channel_tab {
                ui.horizontal(|ui| {
                    if ui.selectable_label(!on, crate::i18n::tr("Server")).clicked() {
                        switch_to = Some(false);
                    }
                    if ui.selectable_label(on, tab.as_str()).clicked() {
                        switch_to = Some(true);
                    }
                });
                ui.add_space(12.0);
            }
            if roles.is_none() {
                let note = "RustCord doesn't know their roles yet, so this is only what @everyone may do.";
                ui.add(egui::Label::new(RichText::new(crate::i18n::tr(note)).size(14.0).color(t.text_muted)).wrap());
                ui.add_space(12.0);
            }
            match &grants {
                Grants::Owner => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(icon::CROWN).font(icon_font(18.0)).color(t.header_primary));
                        ui.label(bold(crate::i18n::tr("Server Owner")).size(16.0).color(t.header_primary));
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(crate::i18n::tr("The owner has every permission, in every channel.")).size(14.0).color(t.text_normal));
                }
                Grants::Administrator(from) => {
                    ui.label(bold(crate::i18n::tr("Administrator")).size(16.0).color(t.header_primary));
                    ui.add_space(4.0);
                    ui.label(RichText::new(crate::i18n::tr("Administrator gives every permission, in every channel. From:")).size(14.0).color(t.text_normal));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for r in from.iter().filter_map(|id| role(*id)) {
                            super::profile::role_chip(ui, &t, r, false, g, t.border_subtle);
                        }
                    });
                }
                Grants::Each(each) => {
                    ScrollArea::vertical().max_height(ui.ctx().screen_rect().height() * 0.6).auto_shrink([false, true]).show(ui, |ui| {
                        let mut any = false;
                        for (group, defs) in PERM_GROUPS {
                            let rows: Vec<_> = defs
                                .iter()
                                .filter(|d| !on || d.scope & scope != 0)
                                .filter_map(|d| each.iter().find(|(bit, _)| *bit == d.bit).map(|(_, from)| (if on { d.channel_name } else { d.name }, from)))
                                .collect();
                            if rows.is_empty() {
                                continue;
                            }
                            any = true;
                            ui.add_space(12.0);
                            ui.label(bold(crate::i18n::tr(group).to_uppercase()).size(12.0).color(t.header_secondary));
                            for (perm, from) in rows {
                                grant_row(ui, &t, g, perm, from, lowest_first, &role);
                            }
                        }
                        if !any {
                            ui.label(RichText::new(crate::i18n::tr("No permissions here.")).size(14.0).color(t.text_muted));
                        }
                    });
                }
            }
        });
        if let Some(on) = switch_to {
            *on_channel = on;
        }
        close
    }
}

/// One permission and what grants it: role pills, or the overwrite's.
fn grant_row<'a>(ui: &mut Ui, t: &Theme, g: Id, perm: &str, from: &[Grant], lowest_first: bool, role: &impl Fn(Id) -> Option<&'a Role>) {
    ui.add_space(6.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(220.0, 24.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_width(220.0);
            ui.add(egui::Label::new(RichText::new(crate::i18n::tr(perm)).size(14.0).color(t.text_normal)).wrap());
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            let mut chip = |grant: &Grant| match *grant {
                Grant::Role(id) => {
                    if let Some(r) = role(id) {
                        super::profile::role_chip(ui, t, r, false, g, t.border_subtle);
                    }
                }
                Grant::Overwrite(id) => {
                    let label = match role(id) {
                        Some(r) => crate::i18n::trf("{role} (channel override)", &[("role", &r.name)]),
                        None => crate::i18n::tr("Their own channel override").to_string(),
                    };
                    ui.label(RichText::new(label).size(12.0).color(t.text_muted));
                }
            };
            if lowest_first {
                from.iter().rev().for_each(&mut chip);
            } else {
                from.iter().for_each(&mut chip);
            }
        });
    });
}
