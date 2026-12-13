//! Declarative plugin settings, rendered generically by the client (the native
//! equivalent of Vencord's `definePluginSettings`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Number(f64),
    Text(String),
}

#[derive(Clone, Debug)]
pub enum SettingKind {
    Bool {
        default: bool,
    },
    Text {
        default: &'static str,
        multiline: bool,
        placeholder: &'static str,
    },
    Number {
        default: f64,
        min: f64,
        max: f64,
    },
    /// Stored as the option's value string.
    Select {
        default: &'static str,
        options: &'static [(&'static str, &'static str)],
    },
    /// A credential (an API key, a service's token): the client keeps it in
    /// the OS credential store, never in rencord.json, and never logs it.
    Secret {
        placeholder: &'static str,
    },
    /// A button that opens `url` in your browser (nothing is stored).
    Link {
        url: &'static str,
    },
}

impl SettingKind {
    pub fn default_value(&self) -> SettingValue {
        match self {
            SettingKind::Bool { default } => SettingValue::Bool(*default),
            SettingKind::Text { default, .. } => SettingValue::Text(default.to_string()),
            SettingKind::Number { default, .. } => SettingValue::Number(*default),
            SettingKind::Select { default, .. } => SettingValue::Text(default.to_string()),
            SettingKind::Secret { .. } | SettingKind::Link { .. } => SettingValue::Text(String::new()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct SettingDef {
    pub key: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: SettingKind,
}

impl SettingDef {
    pub fn bool(key: &'static str, label: &'static str, description: &'static str, default: bool) -> Self {
        Self { key, label, description, kind: SettingKind::Bool { default } }
    }

    pub fn text(key: &'static str, label: &'static str, description: &'static str, placeholder: &'static str, multiline: bool) -> Self {
        Self {
            key,
            label,
            description,
            kind: SettingKind::Text { default: "", multiline, placeholder },
        }
    }

    pub fn number(key: &'static str, label: &'static str, description: &'static str, default: f64, min: f64, max: f64) -> Self {
        Self { key, label, description, kind: SettingKind::Number { default, min, max } }
    }

    pub fn select(
        key: &'static str,
        label: &'static str,
        description: &'static str,
        default: &'static str,
        options: &'static [(&'static str, &'static str)],
    ) -> Self {
        Self { key, label, description, kind: SettingKind::Select { default, options } }
    }

    /// A credential: see [`SettingKind::Secret`].
    pub fn secret(key: &'static str, label: &'static str, description: &'static str, placeholder: &'static str) -> Self {
        Self { key, label, description, kind: SettingKind::Secret { placeholder } }
    }

    /// A button opening `url` in the browser: see [`SettingKind::Link`].
    pub fn link(key: &'static str, label: &'static str, description: &'static str, url: &'static str) -> Self {
        Self { key, label, description, kind: SettingKind::Link { url } }
    }
}

/// A plugin's current settings: stored values with fallbacks to the defaults.
#[derive(Clone, Default)]
pub struct PluginSettings {
    defs: Vec<SettingDef>,
    values: BTreeMap<String, SettingValue>,
}

/// (Credentials are left out, so a debug print can't log them.)
impl std::fmt::Debug for PluginSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginSettings").field("values", &self.saved_values()).finish_non_exhaustive()
    }
}

impl PluginSettings {
    pub fn new(defs: Vec<SettingDef>, values: BTreeMap<String, SettingValue>) -> Self {
        Self { defs, values }
    }

    pub fn defs(&self) -> &[SettingDef] {
        &self.defs
    }

    pub fn values(&self) -> &BTreeMap<String, SettingValue> {
        &self.values
    }

    /// Whether `key` is a credential (kept out of rencord.json).
    pub fn is_secret(&self, key: &str) -> bool {
        self.defs.iter().any(|d| d.key == key && matches!(d.kind, SettingKind::Secret { .. }))
    }

    /// The values that may be written to rencord.json: all but credentials.
    pub fn saved_values(&self) -> BTreeMap<String, SettingValue> {
        self.values.iter().filter(|(k, _)| !self.is_secret(k)).map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    pub fn get(&self, key: &str) -> SettingValue {
        self.values
            .get(key)
            .cloned()
            .or_else(|| {
                self.defs
                    .iter()
                    .find(|d| d.key == key)
                    .map(|d| d.kind.default_value())
            })
            .unwrap_or(SettingValue::Bool(false))
    }

    pub fn bool(&self, key: &str) -> bool {
        matches!(self.get(key), SettingValue::Bool(true))
    }

    pub fn number(&self, key: &str) -> f64 {
        match self.get(key) {
            SettingValue::Number(n) => n,
            SettingValue::Text(t) => t.parse().unwrap_or(0.0),
            SettingValue::Bool(b) => b as u8 as f64,
        }
    }

    pub fn text(&self, key: &str) -> String {
        match self.get(key) {
            SettingValue::Text(t) => t,
            SettingValue::Number(n) => n.to_string(),
            SettingValue::Bool(b) => b.to_string(),
        }
    }

    /// Comma / whitespace / newline separated list.
    pub fn list(&self, key: &str) -> Vec<String> {
        self.text(key)
            .split(|c: char| c == ',' || c.is_whitespace())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }

    pub fn set(&mut self, key: &str, value: SettingValue) {
        self.values.insert(key.to_string(), value);
    }
}
