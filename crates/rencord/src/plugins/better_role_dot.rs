//! Port of Vencord's BetterRoleDot: clicking the role dot beside a name in
//! chat (Accessibility → Role Colours → "Show role colours next to names")
//! copies the role's colour, and names can keep their colour beside the dot.
//! The client does both (it looks the plugin up by [`ID`]).

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "BetterRoleDot";
pub const BOTH_STYLES: &str = "bothStyles";
pub const COPY_IN_PROFILE: &str = "copyRoleColorInProfilePopout";

pub struct BetterRoleDot;

impl Plugin for BetterRoleDot {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Copy role colour on RoleDot (accessibility setting) click. Also allows using both RoleDot and coloured names simultaneously.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(BOTH_STYLES, "Show both role dot and coloured names", "", false),
            SettingDef::bool(COPY_IN_PROFILE, "Allow click on role dot in profile popout to copy role colour", "", false),
        ]
    }
}

/// A role colour (0xRRGGBB) as Discord writes it: "#1abc9c".
pub fn color_hex(color: u32) -> String {
    format!("#{:06x}", color & 0x00ff_ffff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_as_hex() {
        assert!(!BetterRoleDot.meta().default_enabled);
        assert_eq!(color_hex(0x1abc9c), "#1abc9c");
        assert_eq!(color_hex(0xff), "#0000ff");
    }
}
