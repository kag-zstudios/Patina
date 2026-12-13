//! Port of Vencord's IrcColors: everyone's name gets a colour of its own,
//! worked out from their user ID like IRC clients do. The colours match
//! Vencord's (the same hash of the ID picks the hue).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "IrcColors";

pub struct IrcColors;

impl Plugin for IrcColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "IrcColors",
            description: "Makes username colours in chat unique, like in IRC clients.",
            authors: &["RustCord"],
            vencord_equivalent: Some("IrcColors"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::number("lightness", "Lightness", "Lightness of the colours, in percent. Higher is lighter.", 70.0, 0.0, 100.0),
            SettingDef::bool("memberListColors", "Member list colours", "Replace role colours in the member list too.", true),
            SettingDef::bool("applyColorOnlyToUsersWithoutColor", "Only people without a colour", "Only colour people whose name has no colour of its own.", false),
            SettingDef::bool("applyColorOnlyInDms", "Only in DMs", "Only colour names in direct messages.", false),
        ]
    }
}

/// Whether a name gets its IRC colour: `coloured` when it has a role
/// colour, `dm` in direct messages, `member_list` in the member list.
pub fn applies(settings: &PluginSettings, coloured: bool, dm: bool, member_list: bool) -> bool {
    (!member_list || settings.bool("memberListColors"))
        && (!coloured || !settings.bool("applyColorOnlyToUsersWithoutColor"))
        && (dm || !settings.bool("applyColorOnlyInDms"))
}

/// The colour of `user`'s name at `lightness` percent: the hue is the
/// XXH64 hash of their ID (as text) mod 360, at full saturation.
pub fn colour(user: u64, lightness: f64) -> [u8; 3] {
    let mut buf = [0u8; 20];
    let mut at = buf.len();
    let mut n = user;
    loop {
        at -= 1;
        buf[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let hue = (xxh64(&buf[at..]) % 360) as f64;
    hsl(hue, 1.0, (lightness / 100.0).clamp(0.0, 1.0))
}

fn hsl(h: f64, s: f64, l: f64) -> [u8; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u8 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r, g, b].map(|v| ((v + m) * 255.0).round() as u8)
}

const P1: u64 = 0x9E37_79B1_85EB_CA87;
const P2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const P3: u64 = 0x1656_67B1_9E37_79F9;
const P4: u64 = 0x85EB_CA77_C2B2_AE63;
const P5: u64 = 0x27D4_EB2F_1656_67C5;

const fn round(acc: u64, lane: u64) -> u64 {
    acc.wrapping_add(lane.wrapping_mul(P2)).rotate_left(31).wrapping_mul(P1)
}

const fn merge(acc: u64, v: u64) -> u64 {
    (acc ^ round(0, v)).wrapping_mul(P1).wrapping_add(P4)
}

fn u64_at(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// XXH64 with seed 0, as Vencord hashes IDs.
fn xxh64(input: &[u8]) -> u64 {
    let mut rest = input;
    let mut h = if input.len() >= 32 {
        let mut v = [P1.wrapping_add(P2), P2, 0, 0u64.wrapping_sub(P1)];
        while rest.len() >= 32 {
            for (i, lane) in v.iter_mut().enumerate() {
                *lane = round(*lane, u64_at(&rest[i * 8..]));
            }
            rest = &rest[32..];
        }
        let h = v[0].rotate_left(1).wrapping_add(v[1].rotate_left(7)).wrapping_add(v[2].rotate_left(12)).wrapping_add(v[3].rotate_left(18));
        v.iter().fold(h, |h, lane| merge(h, *lane))
    } else {
        P5
    };
    h = h.wrapping_add(input.len() as u64);
    while rest.len() >= 8 {
        h = (h ^ round(0, u64_at(rest))).rotate_left(27).wrapping_mul(P1).wrapping_add(P4);
        rest = &rest[8..];
    }
    if rest.len() >= 4 {
        let word = u64::from(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]));
        h = (h ^ word.wrapping_mul(P1)).rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
        rest = &rest[4..];
    }
    for &byte in rest {
        h = (h ^ u64::from(byte).wrapping_mul(P5)).rotate_left(11).wrapping_mul(P1);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(P2);
    h ^= h >> 29;
    h = h.wrapping_mul(P3);
    h ^ (h >> 32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn hashes_like_xxh64() {
        assert_eq!(xxh64(b""), 0xEF46_DB37_51D8_E999);
        assert_eq!(xxh64(b"abc"), 0x44BC_2CF5_AD77_0999);
    }

    #[test]
    fn colours_are_steady_and_lit_as_asked() {
        assert_eq!(colour(80_351_110_224_678_912, 70.0), colour(80_351_110_224_678_912, 70.0));
        assert_eq!(colour(1, 100.0), [255, 255, 255]);
        assert_eq!(colour(1, 0.0), [0, 0, 0]);
        assert_eq!(hsl(0.0, 1.0, 0.5), [255, 0, 0]);
        assert_eq!(hsl(240.0, 1.0, 0.5), [0, 0, 255]);
    }

    #[test]
    fn settings_narrow_where_it_applies() {
        assert!(!IrcColors.meta().default_enabled);
        let mut s = PluginSettings::new(IrcColors.settings(), Default::default());
        assert!(applies(&s, true, false, true));
        s.set("applyColorOnlyToUsersWithoutColor", SettingValue::Bool(true));
        assert!(!applies(&s, true, false, false));
        assert!(applies(&s, false, false, false));
        s.set("applyColorOnlyInDms", SettingValue::Bool(true));
        assert!(!applies(&s, false, false, false));
        assert!(applies(&s, false, true, false));
        s.set("memberListColors", SettingValue::Bool(false));
        assert!(!applies(&s, false, true, true));
    }
}
