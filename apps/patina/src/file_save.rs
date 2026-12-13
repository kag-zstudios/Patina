//! Saving an attachment where the save dialog says (the plugins'
//! DirectFileDownload and VoiceDownload). The dialog and the download run on
//! their own thread, and the file is written in pieces, never whole in memory.

use eframe::egui;
use std::io::Write;
use std::sync::Mutex;

/// Finished saves: (toast text, is an error).
static DONE: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

/// Discord's biggest uploads are 500 MB.
const MAX_FILE: u64 = 1024 * 1024 * 1024;

/// Ask where to save the attachment at `url`, suggesting `name`, then download it there.
pub fn save(ctx: &egui::Context, url: &str, name: &str) {
    use plugins::plugins::direct_file_download::{file_name, is_attachment};
    if !is_attachment(url) {
        return;
    }
    let (url, name, ctx) = (url.to_string(), file_name(name), ctx.clone());
    let _ = std::thread::Builder::new().name("patina-file-save".into()).spawn(move || {
        let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Download")).set_file_name(&name).save_file() else {
            return;
        };
        let done = match download(&url, &path) {
            Ok(()) => (crate::i18n::trf("Saved {name}.", &[("name", &name)]), false),
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                (crate::i18n::trf("Couldn't save {name}: {e}", &[("name", &name), ("e", &e)]), true)
            }
        };
        if let Ok(mut list) = DONE.lock() {
            list.push(done);
        }
        ctx.request_repaint();
    });
}

/// Toasts of the saves that finished since the last call.
pub fn poll() -> Vec<(String, bool)> {
    DONE.lock().map(|mut d| std::mem::take(&mut *d)).unwrap_or_default()
}

fn download(url: &str, path: &std::path::Path) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    // (Errors without the address: attachment links are signed.)
    rt.block_on(async {
        let mut r = reqwest::get(url).await.and_then(|r| r.error_for_status()).map_err(|e| e.without_url().to_string())?;
        let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut written = 0u64;
        while let Some(piece) = r.chunk().await.map_err(|e| e.without_url().to_string())? {
            written += piece.len() as u64;
            if written > MAX_FILE {
                return Err(crate::i18n::tr("the file is too big").to_string());
            }
            file.write_all(&piece).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}
