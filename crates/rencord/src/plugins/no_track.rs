//! Port of Vencord's NoTrack. RustCord itself sends Discord no analytics,
//! metrics or crash reports, so the only place left is Discord's own login
//! page, whose tracking requests RustCord already fails. With NoTrack on, that
//! page's `/track` and Sentry requests are stopped too, and all of them are
//! answered on the PC as if sent, so the page has nothing to retry. The client
//! does it in `login-handoff.js`; Rencord's settings belong to RustCord, not to
//! an account, so they're known before anyone logs in.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "NoTrack";

pub struct NoTrack;

impl Plugin for NoTrack {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Discord's login page gets its tracking requests (analytics, metrics, Sentry) answered on your PC, so none are sent or retried. RustCord itself never sends any.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        let meta = NoTrack.meta();
        assert_eq!(meta.vencord_equivalent, Some("NoTrack"));
        assert!(!meta.default_enabled);
    }
}
