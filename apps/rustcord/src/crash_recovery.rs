//! Rencord's CrashHandler: a panic while the window is drawn is survived.
//!
//! The catch sits around RustCord's own drawing in `update`, inside egui's
//! pass, so egui still ends the pass normally. That is safe to carry on from:
//! egui's locks are parking_lot ones (they don't poison, and unwinding releases
//! them), the per-frame state RustCord and egui keep is rebuilt every pass, and
//! a half-drawn frame only means some shapes are missing from it. What a click
//! handler had half done when it panicked is why the menus, popouts and
//! dialogs it may have come from are closed afterwards. Gateway events and the
//! call's ticks run outside the catch: a panic there still ends RustCord.

use crate::app::{RustCord, Screen};
use eframe::egui;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::Instant;

impl RustCord {
    /// Draw with `draw`. With CrashHandler on, a panic in it (already logged by
    /// the panic hook) is recovered from, unless one was just before.
    pub fn draw_guarded(&mut self, ctx: &egui::Context, draw: impl FnOnce(&mut Self, &egui::Context)) {
        let Some(home) = self.rencord.enabled(rencord::plugins::crash_handler::ID).map(|e| e.settings.bool("attemptToNavigateToHome")) else {
            return draw(self, ctx);
        };
        let Err(panic) = catch_unwind(AssertUnwindSafe(|| draw(self, ctx))) else { return };
        if !self.crash_recoveries.allow(Instant::now()) {
            log::error!("CrashHandler: crashed again too soon after recovering; closing as usual");
            resume_unwind(panic);
        }
        log::warn!("CrashHandler: recovered from the crash above");
        self.close_after_crash(ctx);
        if home && self.screen == Screen::Main {
            // Friends, not a remembered DM: that may be what crashed.
            self.discover = None;
            self.search = None;
            self.current_guild = None;
            self.select_channel(None);
            self.friends_open = true;
        }
        self.toast(crate::i18n::tr("RustCord recovered from a crash."), true);
        ctx.request_repaint();
    }

    /// Everything that floats over the window: menus, popouts, pickers and
    /// dialogs, and drags under way. (Not calls, streams or players, nor the
    /// captcha, whose message would be lost.)
    fn close_after_crash(&mut self, ctx: &egui::Context) {
        if self.settings_open {
            self.close_settings(ctx);
        }
        self.close_server_settings();
        self.shortcuts_open = false;
        self.context_menu = None;
        self.reminder_menu = None;
        self.reactions_menu = None;
        self.role_popover = None;
        self.member_popover = None;
        self.emoji_picker = None;
        self.gif_picker = None;
        self.forward = None;
        self.profile = None;
        self.full_profile = None;
        self.profile_more = None;
        self.remove_friend = None;
        self.friend_menu = None;
        self.dm_menu = None;
        self.account_menu = None;
        self.manage_accounts = None;
        self.switcher = None;
        self.pins = None;
        self.pin_confirm = None;
        self.stranger_confirm = None;
        self.view_raw = None;
        self.friend_nickname = None;
        self.voice_status = None;
        self.threads_popout = None;
        self.inbox = None;
        self.bot_modal = None;
        self.open_select = None;
        self.custom_status_dialog = None;
        self.reactions_dialog = None;
        self.viewer = None;
        self.tag_popout = None;
        self.tag_adopt = None;
        self.tag_picker = None;
        self.sticker_popout = None;
        self.server_menu = None;
        self.guild_menu = None;
        self.folder_menu = None;
        self.channel_menu = None;
        self.guild_dialog = None;
        self.folder_dialog = None;
        self.server_dialog = None;
        self.add_server = None;
        self.invite = None;
        self.group_invite = None;
        self.group_leave = None;
        self.badge_window = None;
        self.badges_view = None;
        self.follow = None;
        self.leaving = None;
        self.share_picker = None;
        self.voice_ui.menu = None;
        self.voice_ui.hide_own_video_alert = None;
        self.moderation.close();
        self.golive_ui.card = None;
        self.channel_drag = None;
        self.member_drag = None;
        self.rail_drag = None;
        ctx.memory_mut(|m| m.close_popup());
        ctx.stop_dragging();
    }
}
