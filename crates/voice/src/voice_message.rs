//! Voice messages (Rencord's VoiceMessages): recording from the chosen microphone,
//! sound converted to 48 kHz mono, and the Ogg Opus file Discord's mobile client sends.
//!
//! The recorder runs its own capture stream on its own thread, apart from any call.

use crate::mic::{Downmix, Resampler};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use opus2::{Application, Bitrate, Channels, Encoder};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The longest recording kept (stored as 16-bit samples: 55 MB).
pub const MAX_LENGTH: Duration = Duration::from_secs(600);
const MAX_SAMPLES: usize = 48_000 * 600;
/// libopus' look-ahead at 48 kHz, which players skip.
const PRE_SKIP: u16 = 312;
const FRAME: usize = 960;

struct Shared {
    samples: Mutex<Vec<i16>>,
    /// The latest callback's level, dBFS as f32 bits.
    level: AtomicU32,
    stop: AtomicBool,
    error: Mutex<Option<String>>,
}

/// A recording under way. Dropping it stops the microphone.
pub struct Recorder {
    shared: Arc<Shared>,
    started: Instant,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Recorder {
    /// Open the microphone chosen in settings (else the system default) and record.
    pub fn start() -> Self {
        let shared = Arc::new(Shared {
            samples: Mutex::new(Vec::with_capacity(48_000 * 30)),
            level: AtomicU32::new((-100.0f32).to_bits()),
            stop: AtomicBool::new(false),
            error: Mutex::new(None),
        });
        let worker = shared.clone();
        let thread = std::thread::Builder::new()
            .name("rustcord-voice-message".into())
            .spawn(move || {
                if let (Err(e), Ok(mut slot)) = (record(&worker), worker.error.lock()) {
                    *slot = Some(e.to_string());
                }
            })
            .ok();
        Self { shared, started: Instant::now(), thread }
    }

    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// The microphone's level now, in dBFS.
    pub fn level_db(&self) -> f32 {
        f32::from_bits(self.shared.level.load(Ordering::Relaxed))
    }

    /// Why recording failed, if it did.
    pub fn error(&self) -> Option<String> {
        self.shared.error.lock().ok().and_then(|e| e.clone())
    }

    /// Whether it has stopped by itself (the 10-minute limit, or a failure).
    pub fn finished(&self) -> bool {
        self.thread.as_ref().is_none_or(std::thread::JoinHandle::is_finished)
    }

    /// Stop and hand over what was recorded (48 kHz mono).
    pub fn stop(mut self) -> Vec<f32> {
        self.shared.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let samples = self.shared.samples.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default();
        samples.into_iter().map(|s| f32::from(s) / 32_768.0).collect()
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
    }
}

fn record(shared: &Arc<Shared>) -> Result<(), &'static str> {
    let host = cpal::default_host();
    let wanted = crate::settings::wanted_devices().0;
    let device = wanted
        .as_deref()
        .and_then(|id| crate::audio::chosen_device(&host, id, true))
        .or_else(|| host.default_input_device())
        .ok_or("No microphone is available")?;
    let config = crate::audio::input_config(&device)?;
    let channels = usize::from(config.channels());
    let rate = config.sample_rate();
    let stream_config = config.config();
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => input::<f32>(&device, stream_config, channels, rate, shared.clone()),
        cpal::SampleFormat::I16 => input::<i16>(&device, stream_config, channels, rate, shared.clone()),
        cpal::SampleFormat::I32 => input::<i32>(&device, stream_config, channels, rate, shared.clone()),
        cpal::SampleFormat::U16 => input::<u16>(&device, stream_config, channels, rate, shared.clone()),
        _ => Err("Microphone sample format is not supported"),
    }?;
    stream.play().map_err(|_| "Could not start microphone; check system microphone permission")?;
    while !shared.stop.load(Ordering::Acquire) {
        if shared.samples.lock().is_ok_and(|s| s.len() >= MAX_SAMPLES) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

fn input<T>(device: &cpal::Device, config: cpal::StreamConfig, channels: usize, rate: u32, shared: Arc<Shared>) -> Result<cpal::Stream, &'static str>
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    let mut downmix = Downmix::new(channels, rate);
    let mut resampler = Resampler::new(rate);
    let mut frame = vec![0.0f32; channels];
    let mut out: Vec<i16> = Vec::with_capacity(4096);
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                out.clear();
                let mut energy = 0.0f32;
                for chunk in data.chunks_exact(channels) {
                    for (f, s) in frame.iter_mut().zip(chunk) {
                        let v = s.to_sample::<f32>();
                        *f = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
                    }
                    let mono = downmix.mix(&frame);
                    energy += mono * mono;
                    let mut push = |s: f32| out.push((s.clamp(-1.0, 1.0) * 32_767.0) as i16);
                    match resampler.as_mut() {
                        Some(r) => r.process(mono, &mut push),
                        None => push(mono),
                    }
                }
                let n = (data.len() / channels.max(1)).max(1) as f32;
                let db = 10.0 * (energy / n).max(1e-10).log10();
                shared.level.store(db.max(-100.0).to_bits(), Ordering::Relaxed);
                if let Ok(mut s) = shared.samples.try_lock() {
                    let room = MAX_SAMPLES.saturating_sub(s.len());
                    s.extend_from_slice(&out[..out.len().min(room)]);
                }
            },
            |error| log::warn!("voice message: microphone error: {error}"),
            None,
        )
        .map_err(|_| "Could not open microphone; check device and microphone permission")
}

/// Interleaved sound of `channels` at `rate` as 48 kHz mono.
pub fn to_mono_48k(samples: &[f32], channels: usize, rate: u32) -> Vec<f32> {
    let channels = channels.clamp(1, 8);
    let mut downmix = Downmix::new(channels, rate);
    let mut resampler = Resampler::new(rate);
    let mut out = Vec::with_capacity(samples.len() / channels * 48_000 / rate.max(1) as usize + 1);
    for frame in samples.chunks_exact(channels) {
        let mono = downmix.mix(frame);
        match resampler.as_mut() {
            Some(r) => r.process(mono, |s| out.push(s)),
            None => out.push(mono),
        }
    }
    out
}

/// RNNoise over 48 kHz mono, as calls' Voice Isolation does.
pub fn denoise(pcm: &mut [f32]) {
    const HOP: usize = nnnoiseless::DenoiseState::FRAME_SIZE;
    let mut state = nnnoiseless::DenoiseState::new();
    let (mut input, mut output) = ([0.0f32; HOP], [0.0f32; HOP]);
    for hop in pcm.chunks_mut(HOP) {
        input.fill(0.0);
        for (scaled, s) in input.iter_mut().zip(hop.iter()) {
            *scaled = s * 32_768.0;
        }
        state.process_frame(&mut output, &input);
        for (s, d) in hop.iter_mut().zip(output.iter()) {
            *s = if d.is_finite() { (d / 32_768.0).clamp(-1.0, 1.0) } else { 0.0 };
        }
    }
}

/// The table for Ogg's CRC-32 (polynomial 0x04c11db7, not reflected).
fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut r = (i as u32) << 24;
        for _ in 0..8 {
            r = if r & 0x8000_0000 != 0 { (r << 1) ^ 0x04c1_1db7 } else { r << 1 };
        }
        *slot = r;
    }
    table
}

fn ogg_crc(table: &[u32; 256], data: &[u8]) -> u32 {
    data.iter().fold(0u32, |crc, b| (crc << 8) ^ table[((crc >> 24) as u8 ^ b) as usize])
}

struct OggWriter {
    out: Vec<u8>,
    serial: u32,
    sequence: u32,
    table: [u32; 256],
}

impl OggWriter {
    /// One page of whole packets, which together need at most 255 lacing values.
    fn page(&mut self, packets: &[Vec<u8>], granule: u64, flags: u8) {
        let start = self.out.len();
        self.out.extend_from_slice(b"OggS");
        self.out.push(0);
        self.out.push(flags);
        self.out.extend_from_slice(&granule.to_le_bytes());
        self.out.extend_from_slice(&self.serial.to_le_bytes());
        self.out.extend_from_slice(&self.sequence.to_le_bytes());
        self.out.extend_from_slice(&0u32.to_le_bytes());
        let lacing: Vec<u8> = packets
            .iter()
            .flat_map(|p| std::iter::repeat_n(255u8, p.len() / 255).chain(std::iter::once((p.len() % 255) as u8)))
            .collect();
        self.out.push(lacing.len() as u8);
        self.out.extend_from_slice(&lacing);
        for p in packets {
            self.out.extend_from_slice(p);
        }
        let crc = ogg_crc(&self.table, &self.out[start..]);
        self.out[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
        self.sequence += 1;
    }
}

fn lacing_len(packet: &[u8]) -> usize {
    packet.len() / 255 + 1
}

/// 48 kHz mono as an Ogg Opus file (20 ms packets), the way Discord's
/// mobile client sends a voice message.
pub fn encode_ogg_opus(pcm: &[f32]) -> Result<Vec<u8>, String> {
    let mut encoder = Encoder::new(48_000, Channels::Mono, Application::Voip).map_err(|e| e.to_string())?;
    encoder.set_bitrate(Bitrate::Bits(48_000)).map_err(|e| e.to_string())?;
    let mut ogg = OggWriter { out: Vec::new(), serial: 0x5275_7374, sequence: 0, table: crc_table() };
    let mut head = b"OpusHead".to_vec();
    head.push(1);
    head.push(1);
    head.extend_from_slice(&PRE_SKIP.to_le_bytes());
    head.extend_from_slice(&48_000u32.to_le_bytes());
    head.extend_from_slice(&0i16.to_le_bytes());
    head.push(0);
    ogg.page(&[head], 0, 0x02);
    let vendor = b"RustCord";
    let mut tags = b"OpusTags".to_vec();
    tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    tags.extend_from_slice(vendor);
    tags.extend_from_slice(&0u32.to_le_bytes());
    ogg.page(&[tags], 0, 0);

    // (Enough frames that the look-ahead's delay doesn't cut off the end.)
    let frames = (pcm.len() + usize::from(PRE_SKIP)).div_ceil(FRAME);
    let end = u64::from(PRE_SKIP) + pcm.len() as u64;
    let mut page: Vec<Vec<u8>> = Vec::new();
    let mut segments = 0;
    let mut buf = vec![0u8; 4000];
    let mut chunk = [0.0f32; FRAME];
    for f in 0..frames {
        chunk.fill(0.0);
        let from = f * FRAME;
        let to = (from + FRAME).min(pcm.len());
        if from < to {
            chunk[..to - from].copy_from_slice(&pcm[from..to]);
        }
        let n = encoder.encode_float(&chunk, &mut buf).map_err(|e| e.to_string())?;
        let packet = buf[..n].to_vec();
        let last = f + 1 == frames;
        segments += lacing_len(&packet);
        page.push(packet);
        // About a second a page, and never more lacing values than a page holds.
        if last || page.len() >= 50 || segments > 240 {
            let granule = (((f + 1) * FRAME) as u64).min(end);
            ogg.page(&page, granule, if last { 0x04 } else { 0 });
            page.clear();
            segments = 0;
        }
    }
    Ok(ogg.out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_what_the_decoder_plays_back() {
        let pcm: Vec<f32> = (0..48_000).map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5).collect();
        let file = encode_ogg_opus(&pcm).unwrap();
        let mut s = crate::OggOpus::new(&file).expect("decodes");
        assert_eq!(s.channels(), 1);
        assert_eq!(s.duration(), Duration::from_secs(1));
        let (mut all, mut buf) = (0usize, Vec::new());
        while s.decode_next(&mut buf) {
            all += buf.len();
        }
        assert_eq!(all, 48_000);
    }

    #[test]
    fn pages_carry_a_valid_checksum() {
        let file = encode_ogg_opus(&[0.0; 4_800]).unwrap();
        let table = crc_table();
        let mut at = 0;
        let mut pages = 0;
        while at < file.len() {
            assert_eq!(&file[at..at + 4], b"OggS");
            let segs = file[at + 26] as usize;
            let body: usize = file[at + 27..at + 27 + segs].iter().map(|&b| b as usize).sum();
            let len = 27 + segs + body;
            let mut page = file[at..at + len].to_vec();
            let stored = u32::from_le_bytes(page[22..26].try_into().unwrap());
            page[22..26].fill(0);
            assert_eq!(ogg_crc(&table, &page), stored);
            at += len;
            pages += 1;
        }
        assert_eq!(pages, 3, "head, tags, one page of sound");
    }

    #[test]
    fn makes_mono_48k() {
        let stereo: Vec<f32> = (0..48_000).flat_map(|_| [0.25, 0.25]).collect();
        assert_eq!(to_mono_48k(&stereo, 2, 48_000).len(), 48_000);
        let low = vec![0.1f32; 16_000];
        let up = to_mono_48k(&low, 1, 16_000);
        assert!((up.len() as i64 - 48_000).abs() < 100);
    }
}
