//! Port of Vencord's CustomIdle: how long you're away before RustCord shows
//! you as Idle (Discord's 10 minutes), or never. Being away still makes the
//! session afk after the account's inactive timeout, so your phone keeps
//! getting notifications. The client's presence does the timing.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "CustomIdle";

/// Discord's own wait before Idle.
pub const DISCORD_MINUTES: f64 = 10.0;

pub struct CustomIdle;

impl Plugin for CustomIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Choose how many minutes you're away before RustCord shows you as Idle, or turn going Idle off.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number("idleTimeout", "Minutes before going Idle", "0 never goes Idle by itself.", DISCORD_MINUTES, 0.0, 120.0)]
    }
}

/// How long away before Idle, in milliseconds; `None` never.
pub fn idle_after_ms(settings: &PluginSettings) -> Option<u64> {
    let minutes = settings.number("idleTimeout");
    if !minutes.is_finite() || minutes <= 0.0 {
        return None;
    }
    Some((minutes.min(120.0) * 60_000.0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn starts_off_at_discords_ten_minutes() {
        assert!(!CustomIdle.meta().default_enabled);
        let settings = PluginSettings::new(CustomIdle.settings(), Default::default());
        assert_eq!(idle_after_ms(&settings), Some(600_000));
    }

    #[test]
    fn zero_never_goes_idle() {
        let mut settings = PluginSettings::new(CustomIdle.settings(), Default::default());
        settings.set("idleTimeout", SettingValue::Number(0.0));
        assert_eq!(idle_after_ms(&settings), None);
        settings.set("idleTimeout", SettingValue::Number(2.5));
        assert_eq!(idle_after_ms(&settings), Some(150_000));
    }
}
