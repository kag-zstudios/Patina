//! Port of Vencord's FixImagesQuality. RustCord asks Discord's media proxy
//! for chat pictures at the size they're drawn, in interface points; on a
//! screen scaled past 100 % that's fewer pixels than the screen shows, and
//! the proxy compresses them lossily. With this, the client asks for every
//! pixel the screen can show (never more than the original has) and for
//! lossless pictures, as Discord's web client does on such screens.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "FixImagesQuality";

pub struct FixImagesQuality;

impl Plugin for FixImagesQuality {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Loads pictures in chat losslessly, as sharp as your screen can show them (up to their original resolution).",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// The size to ask for a picture drawn `w` × `h` points at `scale` pixels a
/// point, never past its original size (when known), keeping its shape.
pub fn pixel_size(w: f32, h: f32, scale: f32, original: Option<(u32, u32)>) -> (u32, u32) {
    let scale = if scale.is_finite() && scale > 1.0 { scale } else { 1.0 };
    let (mut pw, mut ph) = (w * scale, h * scale);
    if let Some((ow, oh)) = original.filter(|&(ow, oh)| ow > 0 && oh > 0) {
        let fit = (ow as f32 / pw).min(oh as f32 / ph).min(1.0);
        pw *= fit;
        ph *= fit;
    }
    ((pw.round() as u32).max(1), (ph.round() as u32).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!FixImagesQuality.meta().default_enabled);
    }

    #[test]
    fn scales_up_to_the_original() {
        assert_eq!(pixel_size(400.0, 300.0, 1.5, Some((4000, 3000))), (600, 450));
        assert_eq!(pixel_size(400.0, 300.0, 2.0, Some((500, 375))), (500, 375));
        assert_eq!(pixel_size(400.0, 300.0, 1.0, None), (400, 300));
        assert_eq!(pixel_size(400.0, 300.0, f32::NAN, None), (400, 300));
    }
}
