//! Port of Vencord's petpet: `/petpet` turns a picture (a file, a link or
//! someone's avatar) into a head-pat GIF, put in the message box as an
//! upload as Vencord does. The hand is Vencord's ten frames, downloaded once.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "petpet";

/// The command and its description.
pub const COMMAND: (&str, &str) = ("petpet", "Create a petpet gif. You can only specify one of the image options");
/// How many frames the pat has (each a hand picture).
pub const FRAMES: usize = 10;
/// Vencord's defaults: 20 ms between frames (browsers play shorter delays
/// wrongly) and 128 px.
pub const DEFAULT_DELAY: u32 = 20;
pub const DEFAULT_RESOLUTION: u32 = 128;
/// RustCord's cap, so a mistyped size can't take minutes and gigabytes.
pub const MAX_RESOLUTION: u32 = 1024;

pub struct Petpet;

impl Plugin for Petpet {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "petpet",
            description: "Adds a /petpet slash command to create headpet gifs from any image",
            authors: &["RustCord"],
            vencord_equivalent: Some("petpet"),
            default_enabled: false,
        }
    }
}

/// Where Vencord's hand frame `i` comes from.
pub fn frame_url(i: usize) -> String {
    format!("https://raw.githubusercontent.com/VenPlugs/petpet/main/frames/pet{i}.gif")
}

/// The command's options, as an application command's: (type, name,
/// description). 4 integer, 11 attachment, 3 text, 6 user, 5 true/false.
pub const OPTIONS: [(u8, &str, &str); 6] = [
    (4, "delay", "The delay between each frame in ms. Rounded to nearest 10ms. Defaults to the minimum value of 20."),
    (4, "resolution", "Resolution for the gif. Defaults to 120. If you enter an insane number and it freezes Discord that's your fault."),
    (11, "image", "Image attachment to use"),
    (3, "url", "URL to fetch image from"),
    (6, "user", "User whose avatar to use as image"),
    (5, "no-server-pfp", "Use the normal avatar instead of the server specific one when using the 'user' option"),
];

/// Where the picture goes in frame `i` of a `resolution`-pixel GIF: x, y,
/// width, height (Vencord's squash and stretch).
pub fn squish(i: usize, resolution: u32) -> (i32, i32, u32, u32) {
    let j = if i < FRAMES / 2 { i } else { FRAMES - i } as f32;
    let width = 0.8 + j * 0.02;
    let height = 0.8 - j * 0.05;
    let offset_x = (1.0 - width) * 0.5 + 0.1;
    let offset_y = 1.0 - height - 0.08;
    let r = resolution as f32;
    ((offset_x * r).round() as i32, (offset_y * r).round() as i32, ((width * r).round() as u32).max(1), ((height * r).round() as u32).max(1))
}

/// The delay and size asked for, checked as Vencord does (the delay at
/// least 20 ms), in GIF delay units (10 ms).
pub fn timing(delay: Option<i64>, resolution: Option<i64>) -> Result<(u16, u32), &'static str> {
    let delay = delay.unwrap_or(i64::from(DEFAULT_DELAY));
    if delay < 20 {
        return Err("Delay must be at least 20.");
    }
    let resolution = resolution.unwrap_or(i64::from(DEFAULT_RESOLUTION));
    if !(16..=i64::from(MAX_RESOLUTION)).contains(&resolution) {
        return Err("Resolution must be between 16 and 1024.");
    }
    Ok((((delay + 5) / 10).min(i64::from(u16::MAX)) as u16, resolution as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!Petpet.meta().default_enabled);
    }

    #[test]
    fn squashes_then_springs_back() {
        assert_eq!(squish(0, 100), (20, 12, 80, 80));
        let (_, _, w5, h5) = squish(5, 100);
        assert!(w5 > 80 && h5 < 80, "most squashed half way");
        assert_eq!(squish(1, 100), squish(9, 100));
    }

    #[test]
    fn checks_the_options() {
        assert_eq!(timing(None, None), Ok((2, 128)));
        assert_eq!(timing(Some(64), Some(256)), Ok((6, 256)));
        assert!(timing(Some(10), None).is_err());
        assert!(timing(None, Some(100_000)).is_err());
        assert!(frame_url(9).ends_with("/pet9.gif"));
    }
}
