//! oneko (Rencord): the cat that chases the pointer, drawn above everything.

use crate::app::RustCord;
use eframe::egui::{self, pos2, vec2, Color32, LayerId, Order, Rect};
use rencord::plugins::oneko::{self, Neko, CELL, SPRITE_URL, STEP_MS};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct OnekoState {
    neko: Neko,
    sheet: Option<egui::TextureHandle>,
    last_step: Option<Instant>,
    mouse: Option<[f32; 2]>,
}

impl RustCord {
    pub(crate) fn oneko_ui(&mut self, ctx: &egui::Context) {
        if self.rencord.enabled(oneko::ID).is_none() {
            self.oneko = None;
            return;
        }
        let state = self.oneko.get_or_insert_with(OnekoState::default);
        if state.sheet.is_none() {
            match self.plugin_assets.get(&self.backend, SPRITE_URL, "oneko.gif") {
                Some(Ok(bytes)) => match image::load_from_memory(&bytes) {
                    Ok(img) => {
                        let img = img.to_rgba8();
                        let size = [img.width() as usize, img.height() as usize];
                        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
                        state.sheet = Some(ctx.load_texture("rencord-oneko", color, egui::TextureOptions::NEAREST));
                    }
                    Err(e) => {
                        log::warn!("oneko: the sprite sheet doesn't decode: {e}");
                        return;
                    }
                },
                Some(Err(_)) => return,
                None => {
                    ctx.request_repaint_after(Duration::from_millis(500));
                    return;
                }
            }
        }
        let Some(sheet) = &state.sheet else { return };
        if let Some(p) = ctx.input(|i| i.pointer.latest_pos()) {
            state.mouse = Some([p.x, p.y]);
        }
        let screen = ctx.screen_rect();
        let now = Instant::now();
        let due = state.last_step.is_none_or(|t| now.duration_since(t) >= Duration::from_millis(STEP_MS));
        if due {
            state.last_step = Some(now);
            let mouse = state.mouse.unwrap_or(state.neko.pos);
            state.neko.step(mouse, [screen.width(), screen.height()], rand::random::<u32>());
        }
        let [x, y] = state.neko.pos;
        let rect = Rect::from_center_size(pos2(x, y), vec2(CELL, CELL));
        let size = sheet.size_vec2();
        let (col, row) = state.neko.cell;
        let uv = Rect::from_min_size(
            pos2(f32::from(col) * CELL / size.x, f32::from(row) * CELL / size.y),
            vec2(CELL / size.x, CELL / size.y),
        );
        ctx.layer_painter(LayerId::new(Order::Tooltip, egui::Id::new("rencord-oneko"))).image(sheet.id(), rect, uv, Color32::WHITE);
        ctx.request_repaint_after(Duration::from_millis(STEP_MS));
    }
}
