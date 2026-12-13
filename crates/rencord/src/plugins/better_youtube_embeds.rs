//! Port of Vencord's BetterYouTubeEmbeds: YouTube's embedded player without
//! ads, and videos whose owner blocks embedding in Discord (some music
//! labels do) played through YouTube's privacy-enhanced embed host instead.
//! RustCord's embed players run in their own web view; these are the
//! scripts that web view runs in YouTube's player frame. Nothing else is
//! asked of YouTube than its player already asks.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "BetterYouTubeEmbeds";

pub struct BetterYouTubeEmbeds;

impl Plugin for BetterYouTubeEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Block ads & bypass UMG blocks in YouTube embeds.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("fixBlockedEmbeds", "Fix blocked embeds", "Restore videos blocked from displaying in Discord, for example by UMG", true),
            SettingDef::bool("blockAds", "Block ads", "Blocks ads in YouTube embeds. Video may take some seconds to load, due to YouTube's anti-ad measures", true),
        ]
    }
}

/// Is this frame YouTube's embedded player? (Shared by both scripts.)
const IN_PLAYER: &str = "/^https:\\/\\/www\\.youtube(-nocookie)?\\.com\\/embed\\//.test(location.href)";

/// The player's answer (`/youtubei/v1/player`) loses its ad fields, however
/// the player reads it.
const BLOCK_ADS: &str = "const api=location.origin+'/youtubei/v1/player';const ours=r=>r.url===api||r.url.startsWith(api+'?');const strip=o=>{let n=0;if(o&&typeof o==='object')for(const k of ['adPlacements','playerAds','adSlots'])if(Object.prototype.hasOwnProperty.call(o,k)){delete o[k];n++}return n};const json=Response.prototype.json,text=Response.prototype.text;Response.prototype.json=async function(){const o=await json.call(this);if(ours(this))strip(o);return o};Response.prototype.text=async function(){const t=await text.call(this);if(!ours(this))return t;try{const o=JSON.parse(t);return strip(o)?JSON.stringify(o):t}catch{return t}};";

/// A video the player refuses to show embedded is loaded from the
/// privacy-enhanced host instead (once: never from that host itself).
const FIX_BLOCKED: &str = "addEventListener('DOMContentLoaded',()=>{if(location.hostname==='www.youtube-nocookie.com'||!/^\\/embed\\/[\\w-]{11}$/.test(location.pathname))return;let st;try{const raw=window.ytcfg&&ytcfg.get('PLAYER_VARS').embedded_player_response;if(typeof raw!=='string')return;st=JSON.parse(raw).previewPlayabilityStatus}catch{return}if(!st)return;const denied=st.errorCode==='PLAYABILITY_ERROR_CODE_EMBEDDER_IDENTITY_DENIED';const blocked=st.status==='UNPLAYABLE'&&JSON.stringify(st.errorScreen||{}).includes('emb_err_woyt');if(denied||blocked){const u=new URL(location.href);u.hostname='www.youtube-nocookie.com';location.replace(u.href)}});";

/// The page script for the embed web view (empty when both are off).
pub fn script(settings: &PluginSettings) -> String {
    let mut body = String::new();
    if settings.bool("blockAds") {
        body.push_str(BLOCK_ADS);
    }
    if settings.bool("fixBlockedEmbeds") {
        body.push_str(FIX_BLOCKED);
    }
    if body.is_empty() {
        return body;
    }
    format!("(()=>{{if(!{IN_PLAYER})return;{body}}})();")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn each_part_follows_its_setting() {
        assert!(!BetterYouTubeEmbeds.meta().default_enabled);
        let mut s = PluginSettings::new(BetterYouTubeEmbeds.settings(), Default::default());
        let both = script(&s);
        assert!(both.contains("adPlacements") && both.contains("youtube-nocookie"));
        s.set("blockAds", SettingValue::Bool(false));
        assert!(!script(&s).contains("adPlacements"));
        s.set("fixBlockedEmbeds", SettingValue::Bool(false));
        assert!(script(&s).is_empty());
    }
}
