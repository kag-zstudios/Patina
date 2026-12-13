//! Part of Vencord's Experiments: a read-only Experiments page (Settings →
//! RustCord) listing the experiment buckets READY assigns your account.
//! READY names experiments only by a hash of their name, and RustCord has
//! no Discord code to look the names up in, so the page shows the hashes.
//! Nothing can be changed there: Vencord's overrides and dev-only features
//! work by pretending to be Discord staff, which this port leaves out.

use crate::{Plugin, PluginMeta};
use serde_json::Value;

pub const ID: &str = "Experiments";

pub struct Experiments;

impl Plugin for Experiments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: ID,
            description: "Risky: an Experiments page (Settings → RustCord) listing the Discord experiments your account is in and its bucket in each, as READY sends them. Discord's web client shows these only to staff. Read-only: overriding them, or Vencord's staff-only features, would mean pretending to be Discord staff, so those aren't included.",
            authors: &["RustCord"],
            vencord_equivalent: Some(ID),
            default_enabled: false,
        }
    }
}

/// One of READY's `experiments` entries: `[hash, revision, bucket, override, ...]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub hash: u32,
    pub revision: i64,
    pub bucket: i64,
    /// Discord set the bucket by hand (an override), not by rollout.
    pub overridden: bool,
}

/// READY's `experiments` (as JSON text), by hash; entries that don't read are skipped.
pub fn assignments(text: &str) -> Vec<Assignment> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let mut out: Vec<Assignment> = list
        .iter()
        .filter_map(|e| {
            let e = e.as_array()?;
            Some(Assignment {
                hash: u32::try_from(e.first()?.as_u64()?).ok()?,
                revision: e.get(1)?.as_i64()?,
                bucket: e.get(2)?.as_i64()?,
                overridden: e.get(3).and_then(Value::as_i64).is_some_and(|o| o != -1),
            })
        })
        .collect();
    out.sort_by_key(|a| a.hash);
    out
}

/// A bucket as Discord's experiment tools name it.
pub fn bucket_label(bucket: i64) -> String {
    match bucket {
        -1 => "Not Eligible".into(),
        0 => "Control".into(),
        n => format!("Treatment {n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_readys_assignments() {
        assert!(!Experiments.meta().default_enabled);
        assert!(Experiments.meta().description.starts_with("Risky:"));
        let list = assignments(r#"[[42,3,1,-1,0,7,0,0],[7,1,0,2],["x"],[9]]"#);
        assert_eq!(
            list,
            [
                Assignment { hash: 7, revision: 1, bucket: 0, overridden: true },
                Assignment { hash: 42, revision: 3, bucket: 1, overridden: false },
            ]
        );
        assert!(assignments("not json").is_empty());
        assert_eq!(bucket_label(-1), "Not Eligible");
        assert_eq!(bucket_label(2), "Treatment 2");
    }
}
