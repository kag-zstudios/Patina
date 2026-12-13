//! Port of Vencord's PauseInvitesForever: "Pause Indefinitely" under Pause
//! Invites in a server's Security Actions, which adds the INVITES_DISABLED
//! feature to the server (the way Discord's older clients paused invites
//! with no end), in one request when you press it.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "PauseInvitesForever";

pub const FEATURE: &str = "INVITES_DISABLED";

pub struct PauseInvitesForever;

impl Plugin for PauseInvitesForever {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: adds \"Pause Indefinitely\" to a server's Security Actions, which pauses its invites with no end date by setting a server feature directly. Discord's web client only pauses invites for up to 24 hours.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// The server's features with invites disabled, for the PATCH that sends
/// them all; `None` when invites are disabled already.
pub fn features_with_invites_disabled(features: &[String]) -> Option<Vec<String>> {
    if features.iter().any(|f| f == FEATURE) {
        return None;
    }
    let mut out = features.to_vec();
    out.push(FEATURE.to_string());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_feature_once() {
        assert!(!PauseInvitesForever.meta().default_enabled);
        assert!(PauseInvitesForever.meta().description.starts_with("Risky:"));
        let have = vec!["COMMUNITY".to_string()];
        assert_eq!(features_with_invites_disabled(&have), Some(vec!["COMMUNITY".to_string(), FEATURE.to_string()]));
        assert_eq!(features_with_invites_disabled(&[FEATURE.to_string()]), None);
    }
}
