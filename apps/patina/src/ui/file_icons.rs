//! The file-type icons of Discord's file cards: a 30 × 40 page with a
//! folded corner and a mark for what kind of file it is (archive, document,
//! code, audio, video, spreadsheet, or anything else).

use eframe::egui::{self, Rect, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Archive,
    Document,
    Code,
    Audio,
    Video,
    Spreadsheet,
    Generic,
}

/// What kind of file `filename` is, by its extension (or, without a known
/// one, its MIME type), as Discord picks the card's icon.
pub fn file_kind(filename: &str, content_type: Option<&str>) -> FileKind {
    let ext = filename.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let by_ext = match ext.as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "lz" | "lzma" | "cab" | "iso" | "dmg" | "jar" | "apk" | "deb" | "rpm" => Some(FileKind::Archive),
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "pages" | "tex" | "epub" | "ppt" | "pptx" | "odp" | "key" => Some(FileKind::Document),
        "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" | "numbers" => Some(FileKind::Spreadsheet),
        "mp3" | "wav" | "ogg" | "oga" | "opus" | "flac" | "m4a" | "aac" | "wma" | "aiff" | "mid" | "midi" => Some(FileKind::Audio),
        "mp4" | "mov" | "avi" | "mkv" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "mpeg" | "3gp" => Some(FileKind::Video),
        "rs" | "py" | "js" | "mjs" | "ts" | "tsx" | "jsx" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "java" | "kt" | "go" | "rb" | "php" | "swift" | "lua" | "sh" | "bat" | "ps1" | "cmd" | "json" | "yaml" | "yml" | "toml" | "ini" | "xml" | "html" | "htm" | "css" | "scss" | "sql" | "dart" | "zig" | "hs" | "ex" | "exs" | "r" | "pl" | "vue" | "svelte" | "diff" | "patch" | "log" => Some(FileKind::Code),
        _ => None,
    };
    by_ext.unwrap_or_else(|| match content_type.unwrap_or_default().split('/').next().unwrap_or_default() {
        "audio" => FileKind::Audio,
        "video" => FileKind::Video,
        "text" => FileKind::Document,
        _ => FileKind::Generic,
    })
}

/// The page (a folded top-right corner) every icon is drawn on.
const PAGE: &str = r##"<path fill="#f2f3f5" d="M0 3a3 3 0 0 1 3-3h17l10 10v27a3 3 0 0 1-3 3H3a3 3 0 0 1-3-3z"/><path fill="#c4c9ce" d="M20 0v7a3 3 0 0 0 3 3h7z"/>"##;

fn mark(kind: FileKind) -> &'static str {
    match kind {
        // A zip's teeth down the page.
        FileKind::Archive => r##"<path fill="#80848e" d="M11 4h4v3h-4zM15 7h4v3h-4zM11 10h4v3h-4zM15 13h4v3h-4zM11 16h4v3h-4zM15 19h4v3h-4z"/><rect x="11" y="23" width="8" height="9" rx="2" fill="#80848e"/><rect x="13" y="27" width="4" height="3" rx="1" fill="#f2f3f5"/>"##,
        FileKind::Document => r##"<path fill="#5865f2" d="M6 16h18v2.5H6zM6 21h18v2.5H6zM6 26h18v2.5H6zM6 31h11v2.5H6z"/>"##,
        FileKind::Code => r##"<path fill="none" stroke="#23a55a" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" d="M11 19l-5 5 5 5M19 19l5 5-5 5M16.5 17l-3 14"/>"##,
        FileKind::Audio => r##"<path fill="#eb459e" d="M20 15v11.5a3.5 3.5 0 1 1-2.5-3.35V19l-6 1.5v8a3.5 3.5 0 1 1-2.5-3.35V18z"/>"##,
        FileKind::Video => r##"<rect x="5" y="17" width="20" height="15" rx="2.5" fill="#5865f2"/><path fill="#f2f3f5" d="M13 21v7l6-3.5z"/>"##,
        FileKind::Spreadsheet => r##"<rect x="6" y="15" width="18" height="18" rx="2" fill="#23a55a"/><path fill="#f2f3f5" d="M8 21h14v1.5H8zM8 26h14v1.5H8zM14 17h1.5v14H14z"/>"##,
        FileKind::Generic => r##"<path fill="#b5bac1" d="M6 18h18v2.5H6zM6 23h18v2.5H6zM6 28h12v2.5H6z"/>"##,
    }
}

/// The icon's SVG.
pub fn svg(kind: FileKind) -> String {
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="40" viewBox="0 0 30 40">{PAGE}{}</svg>"##, mark(kind))
}

/// Paint `kind`'s icon into `rect` (30 × 40 in Discord's card).
pub fn paint(ui: &Ui, rect: Rect, kind: FileKind) {
    let uri = format!("bytes://file-icon-{kind:?}.svg");
    egui::Image::new(egui::ImageSource::Bytes { uri: uri.into(), bytes: egui::load::Bytes::Shared(svg(kind).into_bytes().into()) }).paint_at(ui, rect);
}

#[cfg(test)]
mod tests {
    use super::{file_kind, FileKind};

    #[test]
    fn files_get_discords_icons() {
        assert_eq!(file_kind("build.ZIP", None), FileKind::Archive);
        assert_eq!(file_kind("a.tar.gz", None), FileKind::Archive);
        assert_eq!(file_kind("paper.pdf", None), FileKind::Document);
        assert_eq!(file_kind("notes.txt", Some("text/plain")), FileKind::Document);
        assert_eq!(file_kind("main.rs", Some("text/x-rust")), FileKind::Code);
        assert_eq!(file_kind("song.flac", None), FileKind::Audio);
        assert_eq!(file_kind("clip.mkv", None), FileKind::Video);
        assert_eq!(file_kind("sheet.xlsx", None), FileKind::Spreadsheet);
        assert_eq!(file_kind("setup.exe", Some("application/x-msdownload")), FileKind::Generic);
        assert_eq!(file_kind("noext", Some("audio/ogg")), FileKind::Audio);
        assert_eq!(file_kind("noext", None), FileKind::Generic);
    }
}
