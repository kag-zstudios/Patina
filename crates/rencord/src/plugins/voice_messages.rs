//! Port of Vencord's VoiceMessages: "Send Voice Message" in the message box's
//! "+" menu records from the microphone (or takes an audio file), shows the
//! waveform to play back, and sends it as Discord's mobile client does: one
//! Ogg Opus file with its length and waveform, and the voice message flag.

use crate::settings::SettingDef;
use crate::{Plugin, PluginMeta};

pub const ID: &str = "VoiceMessages";
pub const NOISE_SUPPRESSION: &str = "noiseSuppression";
/// Discord's IS_VOICE_MESSAGE message flag.
pub const FLAG: u64 = 1 << 13;
/// Discord's Send Voice Messages permission.
pub const SEND_VOICE_MESSAGES: u64 = 1 << 46;
/// The name Discord's clients give the file.
pub const FILE_NAME: &str = "voice-message.ogg";

pub struct VoiceMessages;

impl Plugin for VoiceMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "VoiceMessages",
            description: "Allows you to send voice messages like on mobile. To do so, open the upload button's menu and click Send Voice Message",
            authors: &["RustCord"],
            vencord_equivalent: Some("VoiceMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        // (Vencord's echoCancellation is left out: nothing plays while RustCord
        // records, so there's no echo to take out.)
        vec![SettingDef::bool(NOISE_SUPPRESSION, "Noise Suppression", "Clean up background noise in recordings (RNNoise, as calls' Voice Isolation).", true)]
    }
}

/// Discord's waveform for 48 kHz mono `pcm` (Vencord's sums): one byte of
/// loudness per tenth of a second, 32 to 256 of them, boosted so quiet
/// recordings still show.
pub fn waveform(pcm: &[f32]) -> Vec<u8> {
    let duration = pcm.len() as f64 / 48_000.0;
    let bins = ((duration * 10.0).floor() as usize).clamp(32.min(pcm.len()), 256);
    if bins == 0 {
        return Vec::new();
    }
    let per_bin = pcm.len() / bins;
    if per_bin == 0 {
        return vec![0; bins];
    }
    let mut out: Vec<f64> = (0..bins)
        .map(|b| {
            let squares: f64 = pcm[b * per_bin..(b + 1) * per_bin].iter().map(|&s| f64::from(s) * f64::from(s)).sum();
            ((squares / per_bin as f64).sqrt() * 255.0).floor().min(255.0)
        })
        .collect();
    let max = out.iter().copied().fold(0.0, f64::max);
    if max > 0.0 {
        let ratio = 1.0 + (255.0 / max - 1.0) * (100.0 * (max / 255.0).powi(3)).min(1.0);
        for b in &mut out {
            *b = (*b * ratio).floor().min(255.0);
        }
    }
    out.into_iter().map(|b| b as u8).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!VoiceMessages.meta().default_enabled);
    }

    #[test]
    fn a_bin_per_tenth_of_a_second() {
        let loud: Vec<f32> = (0..48_000 * 5).map(|i| if i % 2 == 0 { 0.5 } else { -0.5 }).collect();
        let w = waveform(&loud);
        assert_eq!(w.len(), 50);
        assert!(w.iter().all(|&b| b >= 254), "loud and boosted to the top");
        assert_eq!(waveform(&vec![0.0; 48_000 * 60]).len(), 256);
        assert_eq!(waveform(&[0.0; 4_800]).len(), 32, "never fewer than 32");
        assert!(waveform(&[0.0; 4_800]).iter().all(|&b| b == 0));
        assert!(waveform(&[]).is_empty());
    }
}
