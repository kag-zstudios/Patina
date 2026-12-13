//! petpet (Rencord): `/petpet` builds a head-pat GIF and puts it in the
//! message box as an upload, as Vencord does.

use crate::app::RustCord;
use discord::model::Id;
use eframe::egui;
use rencord::plugins::petpet::{self, FRAMES};
use std::sync::{mpsc, Arc};

/// Where the picture comes from.
enum Picture {
    Ready(Arc<[u8]>),
    /// Downloading (a link or an avatar).
    Url(String),
}

pub struct PetpetJob {
    channel: Id,
    delay: u16,
    resolution: u32,
    picture: Picture,
    /// The GIF being made, off the UI thread.
    making: Option<mpsc::Receiver<Result<Vec<u8>, String>>>,
}

impl RustCord {
    /// `/petpet` with its options (name → value as typed).
    pub(crate) fn petpet_start(&mut self, channel: Id, values: &[(String, String)]) -> Result<(), String> {
        let get = |name: &str| values.iter().find(|(n, _)| n == name).map(|(_, v)| v.trim()).filter(|v| !v.is_empty());
        let number = |name: &str| get(name).map(|v| v.parse::<i64>().map_err(|_| format!("{name} needs a whole number.")));
        let delay = number("delay").transpose()?;
        let resolution = number("resolution").transpose()?;
        let (delay, resolution) = petpet::timing(delay, resolution)?;
        let picture = if let Some(path) = get("image") {
            Picture::Ready(std::fs::read(path).map_err(|e| format!("Couldn't read the image: {e}"))?.into())
        } else if let Some(url) = get("url") {
            if !url.starts_with("https://") && !url.starts_with("http://") {
                return Err("That URL isn't a web link.".into());
            }
            Picture::Url(url.to_string())
        } else if let Some(who) = get("user") {
            let id = who.trim_start_matches("<@").trim_start_matches('!').trim_end_matches('>').trim_start_matches('@');
            let lower = id.to_lowercase();
            let user = id
                .parse::<u64>()
                .ok()
                .and_then(|n| self.store.users.get(&Id(n)))
                .or_else(|| self.store.users.values().find(|u| u.username.to_lowercase() == lower || u.display_name().to_lowercase() == lower))
                .cloned()
                .ok_or_else(|| format!("Couldn't find a user called {id}."))?;
            let guild = self.store.channels.get(&channel).and_then(|c| c.guild_id);
            let server = guild
                .filter(|_| get("no-server-pfp") != Some("true"))
                .and_then(|g| {
                    let hash = self.profiles.get(&(user.id, Some(g)))?.as_ref().ok()?.guild_member.as_ref()?.avatar.clone()?;
                    Some(format!("https://cdn.discordapp.com/guilds/{g}/users/{}/avatars/{hash}.png?size=512", user.id))
                });
            Picture::Url(server.unwrap_or_else(|| user.avatar_or_default(512)))
        } else {
            return Err("No image specified!".into());
        };
        if let Picture::Url(url) = &picture {
            self.plugin_assets.fetch(&self.backend, url);
        }
        self.petpet = Some(PetpetJob { channel, delay, resolution, picture, making: None });
        Ok(())
    }

    pub(crate) fn petpet_tick(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.petpet else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        if let Some(rx) = &job.making {
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => Err("making the GIF failed".into()),
            };
            let channel = job.channel;
            self.petpet = None;
            match result {
                Ok(gif) => self.add_upload_bytes(channel, "petpet.gif".into(), gif),
                Err(e) => self.toast(format!("petpet: {e}"), true),
            }
            return;
        }
        if let Picture::Url(url) = &job.picture {
            match self.plugin_assets.take(url) {
                Some(Ok(bytes)) => job.picture = Picture::Ready(bytes),
                Some(Err(e)) => {
                    self.petpet = None;
                    self.toast(format!("petpet: couldn't download the image ({e})"), true);
                    return;
                }
                None => return,
            }
        }
        let mut hands = Vec::with_capacity(FRAMES);
        for i in 0..FRAMES {
            match self.plugin_assets.get(&self.backend, &petpet::frame_url(i), &format!("petpet-{i}.gif")) {
                Some(Ok(b)) => hands.push(b),
                Some(Err(e)) => {
                    self.petpet = None;
                    self.toast(format!("petpet: couldn't download the hand ({e})"), true);
                    return;
                }
                None => {}
            }
        }
        let Some(job) = &mut self.petpet else { return };
        let Picture::Ready(picture) = &job.picture else { return };
        if hands.len() < FRAMES {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (picture, delay, resolution) = (picture.clone(), job.delay, job.resolution);
        job.making = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(make_gif(&picture, &hands, delay, resolution));
        });
    }
}

/// The pat: the picture squashed under each hand frame in turn.
fn make_gif(picture: &[u8], hands: &[Arc<[u8]>], delay: u16, resolution: u32) -> Result<Vec<u8>, String> {
    use image::imageops::{overlay, resize, FilterType};
    let picture = image::load_from_memory(picture).map_err(|e| format!("that image doesn't open ({e})"))?.to_rgba8();
    let mut out = Vec::new();
    {
        let side = u16::try_from(resolution).map_err(|_| "too big".to_string())?;
        let mut enc = gif::Encoder::new(&mut out, side, side, &[]).map_err(|e| e.to_string())?;
        enc.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;
        for (i, hand) in hands.iter().enumerate() {
            let hand = image::load_from_memory(hand).map_err(|e| format!("a hand frame doesn't open ({e})"))?.to_rgba8();
            let mut canvas = image::RgbaImage::new(resolution, resolution);
            let (x, y, w, h) = petpet::squish(i, resolution);
            overlay(&mut canvas, &resize(&picture, w, h, FilterType::Triangle), i64::from(x), i64::from(y));
            overlay(&mut canvas, &resize(&hand, resolution, resolution, FilterType::Triangle), 0, 0);
            let mut pixels = canvas.into_raw();
            let mut frame = gif::Frame::from_rgba_speed(side, side, &mut pixels, 10);
            frame.delay = delay;
            frame.dispose = gif::DisposalMethod::Background;
            enc.write_frame(&frame).map_err(|e| e.to_string())?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32, px: [u8; 4]) -> Arc<[u8]> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba(px));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner().into()
    }

    #[test]
    fn makes_a_ten_frame_gif() {
        let hand = png(112, 112, [0, 0, 0, 0]);
        let hands = vec![hand; FRAMES];
        let gif = make_gif(&png(64, 64, [255, 0, 0, 255]), &hands, 2, 64).unwrap();
        let decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(gif)).unwrap();
        use image::AnimationDecoder;
        assert_eq!(decoder.into_frames().count(), FRAMES);
    }
}
