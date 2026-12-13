//! ExpressionManager (Rencord): Clone, Copy and Save on a custom emoji or a
//! sticker's right-click menu (in messages and the picker), and the window
//! that picks the server to clone it into (or renames or deletes it).

use crate::app::RustCord;
use base64::Engine;
use discord::model::Id;
use eframe::egui::{self, vec2, CursorIcon, FontId, RichText, Sense, TextEdit, Ui};
use rencord::plugins::expression_manager::{self as em, Act, Expression};
use serde_json::json;

const CLICK: &str = "em_menu_click";
const MENU: &str = "em_menu";
const TAG: &str = "em:request";
/// A row picked in a picker's menu, for `expression_manager_ui`.
const PICK: &str = "em_picker_pick";

/// The window: what it's for, the name being given, and the request under way.
pub struct EmWindow {
    expr: Expression,
    name: String,
    /// Clone (pick a server) or edit (rename or delete in its own server).
    edit: Option<Id>,
    busy: Option<Busy>,
    confirm_delete: bool,
}

enum Busy {
    /// The file is downloading, to go to this server.
    Fetching { guild: Id, url: String },
    Sending(&'static str),
}

/// Right-clicked in a message: the message menu that opens next gets it.
pub fn note_menu_expression(ui: &Ui, resp: &egui::Response, expr: impl FnOnce() -> Expression) {
    if ui.input(|i| i.pointer.secondary_clicked()) && ui.rect_contains_pointer(resp.rect) {
        let frame = ui.ctx().cumulative_pass_nr();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(CLICK), (expr(), frame)));
    }
}

/// The message menu is opening (see `claim_menu_media`).
pub fn claim(d: &mut egui::util::IdTypeMap, frame: u64) {
    let click = d.get_temp::<(Expression, u64)>(egui::Id::new(CLICK));
    d.remove::<(Expression, u64)>(egui::Id::new(CLICK));
    match click.filter(|c| c.1 + 1 >= frame) {
        Some((e, _)) => d.insert_temp(egui::Id::new(MENU), e),
        None => d.remove::<Expression>(egui::Id::new(MENU)),
    }
}

/// The open message menu's right-clicked emoji or sticker.
pub fn menu_expression(ctx: &egui::Context) -> Option<Expression> {
    ctx.data(|d| d.get_temp(egui::Id::new(MENU)))
}

/// A picker's right-click menu: the rows as buttons; the one clicked.
pub fn picker_menu(ui: &mut Ui, rows: &[(Act, &'static str)]) -> Option<Act> {
    let mut picked = None;
    for (act, label) in rows {
        if ui.button(crate::i18n::tr(label)).clicked() {
            picked = Some(*act);
            ui.close_menu();
        }
    }
    picked
}

/// A picker cell's right-click menu (while the plugin is on: `settings`).
/// `editable`: it belongs to a server where you may manage expressions.
pub fn picker_context(resp: &egui::Response, settings: Option<&rencord::PluginSettings>, editable: bool, expr: impl FnOnce() -> Expression) {
    let Some(settings) = settings else { return };
    resp.context_menu(|ui| {
        let e = expr();
        if let Some(act) = picker_menu(ui, &e.menu(settings, editable)) {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(PICK), (e, act)));
        }
    });
}

impl RustCord {
    /// The server an emoji or sticker belongs to, if RustCord has it.
    fn expression_home(&self, e: &Expression) -> Option<Id> {
        let id = e.id();
        self.store.guilds.iter().find_map(|(g, s)| {
            let found = match e {
                Expression::Emoji { .. } => s.guild.emojis.iter().any(|x| x.id == Some(id)),
                Expression::Sticker { .. } => s.guild.stickers.iter().any(|x| x.id == id),
            };
            found.then_some(*g)
        })
    }

    /// The menu rows for `e`, when ExpressionManager is on.
    pub(crate) fn expression_rows(&self, e: &Expression) -> Vec<(Act, &'static str)> {
        let Some(p) = self.rencord.enabled(em::ID) else { return Vec::new() };
        let editable = self.expression_home(e).is_some_and(|g| self.store.guild_perms(g) & em::MANAGE_GUILD_EXPRESSIONS != 0);
        e.menu(&p.settings, editable)
    }

    pub(crate) fn expression_act(&mut self, e: Expression, act: Act) {
        match act {
            Act::Copy | Act::Save => {
                let url = e.file().map_or_else(|| e.link(), |f| f.0);
                let kind = if act == Act::Copy { crate::media_copy::Kind::Copy } else { crate::media_copy::Kind::Save };
                crate::media_copy::request(&url, kind);
            }
            Act::CopyLink => {
                self.ctx.copy_text(e.link());
                self.toast(crate::i18n::tr("Link copied!"), false);
            }
            Act::OpenLink => self.ctx.open_url(egui::OpenUrl::new_tab(e.link())),
            Act::Clone | Act::Edit => {
                let edit = if act == Act::Edit { self.expression_home(&e) } else { None };
                let name = em::clean_name(e.name(), e.is_sticker());
                self.expression_window = Some(EmWindow { expr: e, name, edit, busy: None, confirm_delete: false });
            }
        }
    }

    /// Servers you may add expressions to, by name.
    fn clone_targets(&self) -> Vec<(Id, String)> {
        let me = self.store.me_id();
        let mut list: Vec<(Id, String)> = self
            .store
            .guilds
            .iter()
            .filter(|(g, s)| em::can_create(self.store.guild_perms(**g), me.is_some() && s.guild.owner_id == me))
            .map(|(g, s)| (*g, s.guild.name.clone()))
            .collect();
        list.sort_by_key(|(_, n)| n.to_lowercase());
        list
    }

    pub(crate) fn expression_manager_ui(&mut self, ctx: &egui::Context) {
        if self.expression_window.is_some() && self.rencord.enabled(em::ID).is_none() {
            self.expression_window = None;
        }
        let pick = ctx.data_mut(|d| {
            let pick = d.get_temp::<(Expression, Act)>(egui::Id::new(PICK));
            d.remove::<(Expression, Act)>(egui::Id::new(PICK));
            pick
        });
        if let Some((e, act)) = pick {
            self.expression_act(e, act);
        }
        let Some(mut w) = self.expression_window.take() else { return };
        if self.expression_progress(&mut w) {
            return;
        }
        let t = self.theme.clone();
        let targets = if w.edit.is_none() { self.clone_targets() } else { Vec::new() };
        let mut close = false;
        let mut chosen: Option<Id> = None;
        let mut rename = false;
        let mut delete = false;
        let dim = super::guild_pages::modal_frame(ctx, &t, "em_window", 420.0, |ui| {
            egui::Frame::none().inner_margin(16.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                let kind = if w.expr.is_sticker() { "Sticker" } else { "Emoji" };
                let title = if w.edit.is_some() { format!("Edit {kind}") } else { format!("Clone {kind}") };
                let top = ui.max_rect().right_top();
                ui.label(RichText::new(crate::i18n::tr(&title)).size(18.0).strong().color(t.header_primary));
                if super::guild_pages::close_button(ui, &t, top + vec2(-14.0, 14.0), "em_window") {
                    close = true;
                }
                ui.horizontal(|ui| {
                    let (url, _, _) = w.expr.file().unwrap_or_else(|| (w.expr.link(), "", String::new()));
                    ui.add(egui::Image::new(url).fit_to_exact_size(vec2(48.0, 48.0)).show_loading_spinner(false));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(crate::i18n::tr("Name")).size(12.0).color(t.text_muted));
                        ui.add(TextEdit::singleline(&mut w.name).desired_width(300.0).font(FontId::proportional(14.0)));
                    });
                });
                if let Some(b) = &w.busy {
                    let what = match b {
                        Busy::Fetching { .. } => "Downloading…",
                        Busy::Sending(s) => s,
                    };
                    ui.label(RichText::new(crate::i18n::tr(what)).color(t.text_muted));
                    return;
                }
                if w.edit.is_some() {
                    ui.horizontal(|ui| {
                        rename = ui.button(crate::i18n::tr("Rename")).clicked();
                        let label = if w.confirm_delete { "Click again to delete" } else { "Delete" };
                        delete = ui.button(RichText::new(crate::i18n::tr(label)).color(t.danger)).clicked();
                    });
                    return;
                }
                ui.label(RichText::new(crate::i18n::tr("Clone to a server")).size(12.0).color(t.text_muted));
                if targets.is_empty() {
                    ui.label(crate::i18n::tr("You can't add emoji or stickers to any of your servers."));
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for (g, name) in &targets {
                        let r = ui.add(egui::Label::new(RichText::new(name).size(15.0).color(t.header_primary)).sense(Sense::click()));
                        if r.hovered() {
                            ui.painter().rect_filled(r.rect.expand(2.0), 4.0, t.bg_hover);
                        }
                        if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            chosen = Some(*g);
                        }
                    }
                });
            });
        });
        if close || (dim && w.busy.is_none()) {
            return;
        }
        let name = em::clean_name(&w.name, w.expr.is_sticker());
        if let Some(g) = chosen {
            match w.expr.file() {
                Some((url, _, _)) => {
                    self.plugin_assets.fetch(&self.backend, &url);
                    w.busy = Some(Busy::Fetching { guild: g, url });
                }
                None => self.toast(crate::i18n::tr("Discord's own animated stickers can't be cloned."), true),
            }
        }
        if let (true, Some(g)) = (rename, w.edit) {
            let kind = if w.expr.is_sticker() { "stickers" } else { "emojis" };
            self.api(TAG, reqwest::Method::PATCH, format!("/guilds/{g}/{kind}/{}", w.expr.id()), Some(json!({ "name": name })));
            w.busy = Some(Busy::Sending("Renaming…"));
        }
        if let (true, Some(g)) = (delete, w.edit) {
            if w.confirm_delete {
                let kind = if w.expr.is_sticker() { "stickers" } else { "emojis" };
                self.api(TAG, reqwest::Method::DELETE, format!("/guilds/{g}/{kind}/{}", w.expr.id()), None);
                w.busy = Some(Busy::Sending("Deleting…"));
            } else {
                w.confirm_delete = true;
            }
        }
        if w.busy.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        self.expression_window = Some(w);
    }

    /// Move a clone along: the download arrived (send it to Discord), or
    /// Discord answered (say so; true: the window closes).
    fn expression_progress(&mut self, w: &mut EmWindow) -> bool {
        match &w.busy {
            Some(Busy::Fetching { guild, url }) => {
                let guild = *guild;
                let Some(result) = self.plugin_assets.take(url) else { return false };
                let bytes = match result {
                    Ok(b) => b,
                    Err(e) => {
                        w.busy = None;
                        self.toast(crate::i18n::trf("Couldn't download it: {e}", &[("e", &e)]), true);
                        return false;
                    }
                };
                let Some((_, mime, file)) = w.expr.file() else { return true };
                let name = em::clean_name(&w.name, w.expr.is_sticker());
                if w.expr.is_sticker() {
                    if bytes.len() > em::STICKER_MAX {
                        w.busy = None;
                        self.toast(crate::i18n::tr("That sticker is bigger than the 512 KB Discord takes."), true);
                        return false;
                    }
                    let tags = self
                        .store
                        .guilds
                        .values()
                        .flat_map(|g| g.guild.stickers.iter())
                        .find(|s| s.id == w.expr.id())
                        .map(|s| (s.tags.clone(), s.description.clone().unwrap_or_default()));
                    // (Tags can't be empty: Vencord's ghost when there are none.)
                    let (tags, description) = tags.filter(|(t, _)| !t.trim().is_empty()).unwrap_or_else(|| ("👻".into(), String::new()));
                    let fields = vec![("name".to_string(), name), ("tags".to_string(), tags), ("description".to_string(), description)];
                    self.api_upload(TAG, format!("/guilds/{guild}/stickers"), fields, (file, bytes.to_vec(), mime.to_string()));
                } else {
                    if bytes.len() > em::EMOJI_MAX {
                        w.busy = None;
                        self.toast(crate::i18n::tr("That emoji is bigger than the 256 KB Discord takes."), true);
                        return false;
                    }
                    let image = format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes));
                    self.api(TAG, reqwest::Method::POST, format!("/guilds/{guild}/emojis"), Some(json!({ "name": name, "image": image, "roles": [] })));
                }
                w.busy = Some(Busy::Sending("Cloning…"));
                false
            }
            Some(Busy::Sending(what)) => {
                let what = *what;
                let Some(result) = self.api_take(TAG) else { return false };
                w.busy = None;
                match result {
                    Ok(_) => {
                        let done = match what {
                            "Renaming…" => "Renamed.",
                            "Deleting…" => "Deleted.",
                            _ => "Cloned!",
                        };
                        self.toast(crate::i18n::tr(done), false);
                        true
                    }
                    Err(e) => {
                        self.toast(crate::i18n::trf("Discord refused: {e}", &[("e", &e)]), true);
                        false
                    }
                }
            }
            None => false,
        }
    }
}
