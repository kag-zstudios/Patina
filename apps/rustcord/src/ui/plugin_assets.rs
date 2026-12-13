//! Files Rencord plugins download once and keep (oneko's sprite sheet,
//! petpet's hands): read from the cache folder when they are there, fetched
//! without any Discord login otherwise, and saved for next time.

use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub struct Assets {
    /// url → the file, or why it couldn't be had (not asked again this run).
    loaded: HashMap<String, Result<Arc<[u8]>, String>>,
    /// url → file name in the cache folder (none: not kept), while it downloads.
    pending: HashMap<String, Option<String>>,
}

fn cached(name: &str) -> Option<std::path::PathBuf> {
    crate::paths::cache_dir().map(|d| d.join("rencord").join(name))
}

impl Assets {
    /// Whether an `Event::Bytes` for `url` is one of these.
    pub fn wants(&self, url: &str) -> bool {
        self.pending.contains_key(url)
    }

    /// A download finished: keep it, and save it under its cache name.
    pub fn arrived(&mut self, url: String, result: Result<Arc<[u8]>, String>) {
        let Some(name) = self.pending.remove(&url) else { return };
        let path = name.as_deref().and_then(cached);
        let name = name.unwrap_or_else(|| "a picture".into());
        if let (Ok(bytes), Some(path)) = (&result, path) {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::write(&path, bytes) {
                log::warn!("rencord: couldn't cache {name}: {e}");
            }
        }
        if let Err(e) = &result {
            log::warn!("rencord: couldn't download {name}: {e}");
        }
        self.loaded.insert(url, result);
    }

    /// The file at `url`, kept as `name`: `None` while it downloads (asked
    /// for here the first time), `Some(Err)` when it couldn't be had.
    pub fn get(&mut self, backend: &crate::backend::Backend, url: &str, name: &str) -> Option<Result<Arc<[u8]>, String>> {
        if let Some(r) = self.loaded.get(url) {
            return Some(r.clone());
        }
        if self.pending.contains_key(url) {
            return None;
        }
        if let Some(bytes) = cached(name).and_then(|p| std::fs::read(p).ok()).filter(|b| !b.is_empty()) {
            let bytes: Arc<[u8]> = bytes.into();
            self.loaded.insert(url.to_string(), Ok(bytes.clone()));
            return Some(Ok(bytes));
        }
        self.pending.insert(url.to_string(), Some(name.to_string()));
        backend.send(crate::backend::Command::FetchBytes(url.to_string()));
        None
    }

    /// Download `url` once, not kept on disk; [`Self::take`] has it.
    pub fn fetch(&mut self, backend: &crate::backend::Backend, url: &str) {
        self.loaded.remove(url);
        self.pending.insert(url.to_string(), None);
        backend.send(crate::backend::Command::FetchBytes(url.to_string()));
    }

    /// A [`Self::fetch`]ed download once it's there.
    pub fn take(&mut self, url: &str) -> Option<Result<Arc<[u8]>, String>> {
        self.loaded.remove(url)
    }
}
