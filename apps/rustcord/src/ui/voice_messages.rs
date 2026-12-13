//! VoiceMessages (Rencord): the window that records (or takes an audio
//! file), plays it back with its waveform, and sends it as a voice message.

use crate::app::RustCord;
use crate::backend::Command;
use base64::Engine;
use discord::model::{Id, OutgoingMessage, Upload, UploadData, VoiceMeta};
use eframe::egui::{self, pos2, vec2, Rect, RichText, Sense};
use rencord::plugins::voice_messages::{self as vm, waveform};
use std::sync::{mpsc, Arc};
use std::time::Duration;
use voice::voice_message::{self as rec, Recorder};

/// The player's key for the clip being previewed.
const PREVIEW: &str = "rencord://voice-message-preview";

/// A clip ready to send.
struct Clip {
    ogg: Arc<[u8]>,
    duration: f64,
    waveform: Vec<u8>,
}

pub struct VoiceWindow {
    channel: Id,
    recorder: Option<Recorder>,
    preparing: Option<mpsc::Receiver<Result<Clip, String>>>,
    clip: Option<Clip>,
}

/// Recorded or decoded 48 kHz mono to a clip: denoised if asked, encoded, measured.
fn finish(mut pcm: Vec<f32>, denoise: bool, original: Option<Arc<[u8]>>) -> Result<Clip, String> {
    if pcm.len() < 4_800 {
        return Err("That's too short to send.".into());
    }
    if denoise {
        rec::denoise(&mut pcm);
    }
    let ogg = match original {
        Some(file) => file,
        None => rec::encode_ogg_opus(&pcm)?.into(),
    };
    Ok(Clip { duration: pcm.len() as f64 / 48_000.0, waveform: waveform(&pcm), ogg })
}

/// An audio file as 48 kHz mono, and whether it's already Ogg Opus (sent as it is).
fn decode_file(bytes: Arc<[u8]>) -> Result<(Vec<f32>, bool), String> {
    let limit = 48_000 * rec::MAX_LENGTH.as_secs() as usize;
    if let Some(mut s) = voice::OggOpus::new(&bytes) {
        let channels = usize::from(s.channels());
        let (mut all, mut buf) = (Vec::new(), Vec::new());
        while s.decode_next(&mut buf) && all.len() < limit * channels {
            all.extend_from_slice(&buf);
        }
        return Ok((rec::to_mono_48k(&all, channels, 48_000), true));
    }
    let decoder = crate::audio::decode(bytes)?;
    use rodio::Source;
    let (channels, rate) = (usize::from(decoder.channels().get()), decoder.sample_rate().get());
    let most = limit.saturating_mul(channels).saturating_mul(rate as usize) / 48_000;
    let all: Vec<f32> = decoder.take(most).collect();
    if all.is_empty() {
        return Err("That file has no sound.".into());
    }
    Ok((rec::to_mono_48k(&all, channels, rate), false))
}

impl RustCord {
    /// "Send Voice Message" from the "+" menu.
    pub(crate) fn voice_message_open(&mut self, channel: Id) {
        let perms = self.store.channels.get(&channel).and_then(|c| self.store.channel_perms(c));
        let guild = self.store.channels.get(&channel).is_some_and(|c| c.guild_id.is_some());
        if guild && perms.is_some_and(|p| p & vm::SEND_VOICE_MESSAGES == 0) {
            self.toast(crate::i18n::tr("You don't have permission to send voice messages here."), true);
            return;
        }
        self.voice_window = Some(VoiceWindow { channel, recorder: None, preparing: None, clip: None });
    }

    fn close_voice_window(&mut self) {
        if self.audio.state(PREVIEW).playing {
            let _ = self.audio.toggle(PREVIEW);
        }
        self.voice_window = None;
    }

    pub(crate) fn voice_messages_ui(&mut self, ctx: &egui::Context) {
        let Some(p) = self.rencord.enabled(vm::ID) else {
            if self.voice_window.is_some() {
                self.close_voice_window();
            }
            return;
        };
        let denoise = p.settings.bool(vm::NOISE_SUPPRESSION);
        let Some(mut w) = self.voice_window.take() else { return };
        // A recording that stopped by itself (the 10-minute limit, or the
        // microphone failed).
        if let Some(r) = w.recorder.as_ref().filter(|r| r.finished()) {
            if let Some(e) = r.error() {
                self.toast(crate::i18n::trf("Couldn't record: {e}", &[("e", &e)]), true);
                w.recorder = None;
            } else if let Some(r) = w.recorder.take() {
                let pcm = r.stop();
                let (tx, rx) = mpsc::channel();
                std::thread::spawn(move || tx.send(finish(pcm, denoise, None)));
                w.preparing = Some(rx);
            }
        }
        if let Some(rx) = &w.preparing {
            match rx.try_recv() {
                Ok(Ok(clip)) => {
                    self.audio.remember(PREVIEW.into(), clip.ogg.clone());
                    w.clip = Some(clip);
                    w.preparing = None;
                }
                Ok(Err(e)) => {
                    self.toast(e, true);
                    w.preparing = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => w.preparing = None,
            }
        }
        let t = self.theme.clone();
        let track = self.audio.state(PREVIEW);
        #[derive(PartialEq)]
        enum Do {
            Nothing,
            Close,
            Record,
            Stop,
            File,
            Play,
            Send,
        }
        let mut act = Do::Nothing;
        let dim = super::guild_pages::modal_frame(ctx, &t, "voice_message", 440.0, |ui| {
            egui::Frame::none().inner_margin(16.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                let top = ui.max_rect().right_top();
                ui.label(RichText::new(crate::i18n::tr("Send Voice Message")).size(18.0).strong().color(t.header_primary));
                if super::guild_pages::close_button(ui, &t, top + vec2(-14.0, 14.0), "voice_message") {
                    act = Do::Close;
                }
                if let Some(r) = &w.recorder {
                    let secs = r.elapsed().as_secs();
                    ui.label(RichText::new(format!("● {}:{:02}", secs / 60, secs % 60)).size(16.0).color(t.danger));
                    // The microphone's level, -60 to 0 dB.
                    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                    ui.painter().rect_filled(bar, 3.0, t.bg_hover);
                    let fill = ((r.level_db() + 60.0) / 60.0).clamp(0.0, 1.0);
                    ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * fill, bar.height())), 3.0, t.accent);
                    if ui.button(crate::i18n::tr("Stop Recording")).clicked() {
                        act = Do::Stop;
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(100));
                    return;
                }
                if w.preparing.is_some() {
                    ui.label(RichText::new(crate::i18n::tr("Preparing…")).color(t.text_muted));
                    ui.ctx().request_repaint_after(Duration::from_millis(100));
                    return;
                }
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Start Recording")).clicked() {
                        act = Do::Record;
                    }
                    if ui.button(crate::i18n::tr("Upload File")).clicked() {
                        act = Do::File;
                    }
                });
                let Some(clip) = &w.clip else {
                    ui.label(RichText::new(crate::i18n::tr("Record a voice message, or pick an audio file to send as one.")).color(t.text_muted));
                    return;
                };
                // The waveform, played part in the accent colour.
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
                let played = track.duration.map_or(0.0, |d| track.position.as_secs_f32() / d.as_secs_f32().max(0.001));
                let n = clip.waveform.len().max(1);
                let step = rect.width() / n as f32;
                for (i, b) in clip.waveform.iter().enumerate() {
                    let h = (f32::from(*b) / 255.0 * rect.height()).max(2.0);
                    let x = rect.left() + step * (i as f32 + 0.5);
                    let colour = if (i as f32 + 0.5) / n as f32 <= played { t.accent } else { t.text_muted };
                    ui.painter().rect_filled(Rect::from_center_size(pos2(x, rect.center().y), vec2((step * 0.6).max(1.0), h)), 1.0, colour);
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    act = Do::Play;
                }
                ui.horizontal(|ui| {
                    let label = if track.playing { "Pause" } else { "Play" };
                    if ui.button(crate::i18n::tr(label)).clicked() {
                        act = Do::Play;
                    }
                    let secs = clip.duration.round() as u64;
                    ui.label(RichText::new(format!("{}:{:02}", secs / 60, secs % 60)).color(t.text_muted));
                    if ui.button(RichText::new(crate::i18n::tr("Send")).strong()).clicked() {
                        act = Do::Send;
                    }
                });
            });
        });
        if track.playing {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if act == Do::Close || (dim && w.recorder.is_none()) {
            self.voice_window = Some(w);
            self.close_voice_window();
            return;
        }
        match act {
            Do::Record => {
                if self.audio.state(PREVIEW).playing {
                    let _ = self.audio.toggle(PREVIEW);
                }
                w.clip = None;
                w.recorder = Some(Recorder::start());
            }
            Do::Stop => {
                if let Some(r) = w.recorder.take() {
                    let pcm = r.stop();
                    let (tx, rx) = mpsc::channel();
                    std::thread::spawn(move || tx.send(finish(pcm, denoise, None)));
                    w.preparing = Some(rx);
                }
            }
            Do::File => {
                let picked = rfd::FileDialog::new()
                    .set_title(crate::i18n::tr("Upload a voice message"))
                    .add_filter(crate::i18n::tr("Audio"), &["ogg", "opus", "mp3", "wav", "flac", "m4a", "aac"])
                    .pick_file();
                if let Some(path) = picked {
                    match std::fs::read(&path) {
                        Ok(bytes) => {
                            let bytes: Arc<[u8]> = bytes.into();
                            let (tx, rx) = mpsc::channel();
                            std::thread::spawn(move || {
                                let clip = decode_file(bytes.clone()).and_then(|(pcm, opus)| finish(pcm, false, opus.then_some(bytes)));
                                tx.send(clip)
                            });
                            w.clip = None;
                            w.preparing = Some(rx);
                        }
                        Err(e) => self.toast(crate::i18n::trf("Couldn't read that file: {e}", &[("e", &e)]), true),
                    }
                }
            }
            Do::Play => {
                if let Err(e) = self.audio.toggle(PREVIEW) {
                    self.toast(e, true);
                }
            }
            Do::Send => {
                if let Some(clip) = w.clip.take() {
                    self.send_voice_message(w.channel, clip);
                    self.voice_window = Some(w);
                    self.close_voice_window();
                    return;
                }
            }
            Do::Nothing | Do::Close => {}
        }
        self.voice_window = Some(w);
    }

    fn send_voice_message(&mut self, channel: Id, clip: Clip) {
        let nonce = Id::from_timestamp_ms(crate::app::now_ms()).to_string();
        let msg = OutgoingMessage {
            channel_id: channel,
            nonce,
            flags: vm::FLAG,
            uploads: vec![Upload { filename: vm::FILE_NAME.into(), data: UploadData::Memory(clip.ogg) }],
            voice: Some(VoiceMeta {
                duration_secs: clip.duration,
                waveform: base64::engine::general_purpose::STANDARD.encode(&clip.waveform),
            }),
            ..Default::default()
        };
        self.backend.send(Command::Send(msg));
        self.toast(crate::i18n::tr("Sending voice message…"), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_becomes_a_clip() {
        let pcm: Vec<f32> = (0..48_000).map(|i| (i as f32 * 0.05).sin() * 0.3).collect();
        let clip = finish(pcm, false, None).unwrap();
        assert!((clip.duration - 1.0).abs() < 1e-9);
        assert_eq!(clip.waveform.len(), 32);
        assert!(voice::OggOpus::new(&clip.ogg).is_some());
        assert!(finish(vec![0.0; 100], false, None).is_err());
    }

    #[test]
    fn ogg_opus_files_are_sent_as_they_are() {
        let ogg: Arc<[u8]> = rec::encode_ogg_opus(&vec![0.1; 48_000]).unwrap().into();
        let (pcm, opus) = decode_file(ogg).unwrap();
        assert!(opus);
        assert_eq!(pcm.len(), 48_000);
    }
}
