//! Port of Vencord's CustomRPC: a Rich Presence of your own (name, details,
//! state, pictures, timestamps, buttons, party, type) in your status. It goes
//! out like a game's Rich Presence, through the presence update RustCord
//! already sends: the application ID's pictures by key, or picture URLs made
//! into Discord's external assets (the request Discord's client makes for a
//! game's Rich Presence pictures).

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::{json, Value};

pub const ID: &str = "CustomRPC";

/// Where the activity carries the name you chose on its way to the backend
/// (taken out of anything a program on the PC sends).
pub const NAME_KEY: &str = "rencord_custom_rpc_name";

const TYPES: &[(&str, &str)] = &[("0", "Playing"), ("1", "Streaming"), ("2", "Listening"), ("3", "Watching"), ("5", "Competing")];
const TIMESTAMPS: &[(&str, &str)] = &[("none", "None"), ("now", "Since RustCord started showing it"), ("time", "Same as your current time"), ("custom", "Custom")];

pub struct CustomRpc;

impl Plugin for CustomRpc {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Add a fully customisable Rich Presence (Game status) to your Discord profile. Picture URLs are sent to Discord to be made into its external assets, as it does for games.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("appID", "Application ID", "Application ID (required)", "", false),
            SettingDef::text("appName", "Application name", "Application name (required)", "", false),
            SettingDef::text("details", "Details", "Details (line 1)", "", false),
            SettingDef::text("detailsURL", "Details URL", "Details URL", "https://", false),
            SettingDef::text("state", "State", "State (line 2)", "", false),
            SettingDef::text("stateURL", "State URL", "State URL", "https://", false),
            SettingDef::select("type", "Activity type", "Activity type", "0", TYPES),
            SettingDef::text("streamLink", "Twitch.tv or YouTube.com link", "Twitch.tv or YouTube.com link (only for Streaming activity type)", "https://twitch.tv/", false),
            SettingDef::select("timestampMode", "Timestamp mode", "Timestamp mode", "none", TIMESTAMPS),
            SettingDef::number("startTime", "Start timestamp", "Start timestamp in milliseconds (only for custom timestamp mode)", 0.0, 0.0, 1e14),
            SettingDef::number("endTime", "End timestamp", "End timestamp in milliseconds (only for custom timestamp mode)", 0.0, 0.0, 1e14),
            SettingDef::text("imageBig", "Large image", "Large image URL or asset key", "", false),
            SettingDef::text("imageBigURL", "Large image link", "URL that opens when you click on the large image", "https://", false),
            SettingDef::text("imageBigTooltip", "Large image text", "Large image tooltip text", "", false),
            SettingDef::text("imageSmall", "Small image", "Small image URL or asset key", "", false),
            SettingDef::text("imageSmallURL", "Small image link", "URL that opens when you click on the small image", "https://", false),
            SettingDef::text("imageSmallTooltip", "Small image text", "Small image tooltip text", "", false),
            SettingDef::text("buttonOneText", "Button 1 text", "Button 1 text", "", false),
            SettingDef::text("buttonOneURL", "Button 1 URL", "Button 1 URL", "https://", false),
            SettingDef::text("buttonTwoText", "Button 2 text", "Button 2 text", "", false),
            SettingDef::text("buttonTwoURL", "Button 2 URL", "Button 2 URL", "https://", false),
            SettingDef::number("partySize", "Party size", "Party size (0 for none)", 0.0, 0.0, 10_000.0),
            SettingDef::number("partyMaxSize", "Maximum party size", "Maximum party size (0 for none)", 0.0, 0.0, 10_000.0),
        ]
    }
}

/// Local midnight of the day `now_ms` falls on, in milliseconds.
fn midnight_ms(now_ms: u64) -> u64 {
    use chrono::{Local, TimeZone, Timelike};
    match Local.timestamp_millis_opt(now_ms as i64).single() {
        Some(t) => now_ms.saturating_sub(u64::from(t.num_seconds_from_midnight()) * 1000 + u64::from(t.timestamp_subsec_millis())),
        None => now_ms,
    }
}

fn web(url: &str) -> Option<&str> {
    let url = url.trim();
    (url.starts_with("https://") || url.starts_with("http://")).then_some(url).filter(|u| u.len() > "https://".len())
}

/// Your Rich Presence as a game would send it over RPC (application ID,
/// activity), or None while the application ID or name is missing, as
/// Vencord leaves it off then. `since_ms` is when it started showing.
pub fn activity(settings: &PluginSettings, now_ms: u64, since_ms: u64) -> Option<(String, Value)> {
    let app_id = settings.text("appID").trim().to_string();
    let name = settings.text("appName").trim().to_string();
    if name.is_empty() || app_id.is_empty() || !app_id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let kind: u64 = settings.text("type").parse().unwrap_or(0);
    let mut a = json!({ "type": kind, NAME_KEY: name });
    for (key, field) in [("details", "details"), ("state", "state")] {
        let v = settings.text(key);
        if !v.trim().is_empty() {
            a[field] = json!(v.trim());
        }
    }
    if let Some(u) = web(&settings.text("detailsURL")) {
        a["details_url"] = json!(u);
    }
    if let Some(u) = web(&settings.text("stateURL")) {
        a["state_url"] = json!(u);
    }
    if kind == 1 {
        if let Some(u) = web(&settings.text("streamLink")) {
            a["url"] = json!(u);
        }
    }
    match settings.text("timestampMode").as_str() {
        "now" => a["timestamps"] = json!({ "start": since_ms }),
        "time" => a["timestamps"] = json!({ "start": midnight_ms(now_ms) }),
        "custom" => {
            let mut ts = serde_json::Map::new();
            for (key, field) in [("startTime", "start"), ("endTime", "end")] {
                let v = settings.number(key);
                if v.is_finite() && v > 0.0 {
                    ts.insert(field.into(), json!(v as u64));
                }
            }
            if !ts.is_empty() {
                a["timestamps"] = Value::Object(ts);
            }
        }
        _ => {}
    }
    let mut assets = serde_json::Map::new();
    for (image, link, tip, prefix) in [("imageBig", "imageBigURL", "imageBigTooltip", "large"), ("imageSmall", "imageSmallURL", "imageSmallTooltip", "small")] {
        let key = settings.text(image).trim().to_string();
        if key.is_empty() {
            continue;
        }
        assets.insert(format!("{prefix}_image"), json!(key));
        let tip = settings.text(tip);
        if !tip.trim().is_empty() {
            assets.insert(format!("{prefix}_text"), json!(tip.trim()));
        }
        if let Some(u) = web(&settings.text(link)) {
            assets.insert(format!("{prefix}_url"), json!(u));
        }
    }
    if !assets.is_empty() {
        a["assets"] = Value::Object(assets);
    }
    let buttons: Vec<Value> = [("buttonOneText", "buttonOneURL"), ("buttonTwoText", "buttonTwoURL")]
        .iter()
        .filter_map(|(label, url)| {
            let label = settings.text(label);
            let url = settings.text(url);
            (!label.trim().is_empty()).then(|| web(&url).map(|u| json!({ "label": label.trim(), "url": u }))).flatten()
        })
        .collect();
    if !buttons.is_empty() {
        a["buttons"] = Value::Array(buttons);
    }
    let (size, max) = (settings.number("partySize"), settings.number("partyMaxSize"));
    if size >= 1.0 && max >= size {
        a["party"] = json!({ "size": [size as u64, max as u64] });
    }
    Some((app_id, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn needs_an_application_and_builds_vencords_activity() {
        assert!(!CustomRpc.meta().default_enabled);
        let mut s = PluginSettings::new(CustomRpc.settings(), Default::default());
        assert!(activity(&s, 0, 0).is_none());
        s.set("appID", SettingValue::Text("1234".into()));
        s.set("appName", SettingValue::Text("Ferris".into()));
        s.set("details", SettingValue::Text("Crabbing".into()));
        s.set("type", SettingValue::Text("1".into()));
        s.set("streamLink", SettingValue::Text("https://twitch.tv/x".into()));
        s.set("timestampMode", SettingValue::Text("now".into()));
        s.set("imageBig", SettingValue::Text("https://example.com/a.png".into()));
        s.set("buttonOneText", SettingValue::Text("Site".into()));
        s.set("buttonOneURL", SettingValue::Text("https://example.com".into()));
        s.set("buttonTwoText", SettingValue::Text("No link".into()));
        s.set("partySize", SettingValue::Number(2.0));
        s.set("partyMaxSize", SettingValue::Number(4.0));
        let (app, a) = activity(&s, 5000, 4000).unwrap();
        assert_eq!(app, "1234");
        assert_eq!(a[NAME_KEY], "Ferris");
        assert_eq!(a["type"], 1);
        assert_eq!(a["url"], "https://twitch.tv/x");
        assert_eq!(a["timestamps"]["start"], 4000);
        assert_eq!(a["assets"]["large_image"], "https://example.com/a.png");
        assert_eq!(a["buttons"].as_array().map(Vec::len), Some(1));
        assert_eq!(a["party"]["size"], json!([2, 4]));
        assert!(a["state"].is_null());
    }
}
