//! Safe built-in file classification and native viewer loaders:
//! - UTF-8 Text Editor with size cap, binary rejection, and atomic disk saves (`FS-11`)
//! - Native Image Viewer (`PNG`/`JPEG`/`GIF`/`WebP`/`BMP`/`ICO` + `SVG` via `resvg`, `FS-12`)
//! - Pure-Rust PDF Document Reader via `hayro` (`FS-14`, 50%–200% zoom, page navigation)
//! - Audio & Video Media metadata + safe external player launcher (`xdg-open`, `FS-13`)

use crate::icons::render_svg_to_rgba;
use crate::FsError;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use image::imageops::FilterType;
use image::{ImageReader, Limits};
use std::fs::{File, OpenOptions};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use zerta_security::{
    read_validated_bytes, read_validated_utf8_text, validate_open_file,
    DEFAULT_MAX_VIDEO_PREVIEW_BYTES,
};

/// Maximum pre-decode image width/height allowed before rejecting potential decompression bombs.
const MAX_DECODE_IMAGE_DIM: u32 = 16_384;

/// Maximum memory allocation allowed during image decoding (64 MiB safety cap).
const MAX_DECODE_IMAGE_ALLOC_BYTES: u64 = 64 * 1024 * 1024;

/// Maximum rendered PDF page width or height in pixels (prevents giant MediaBox OOM).
const MAX_PDF_RENDER_DIM: f32 = 4096.0;

/// Maximum page count permitted when opening an in-process PDF document.
const MAX_PDF_PAGES: usize = 2_000;

/// Maximum raw XML size permitted for in-process SVG preview (2 MiB cap).
const MAX_SVG_VIEWER_BYTES: usize = 2 * 1024 * 1024;

static ATOMIC_SAVE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Viewer category resolved from extension + content magic bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileViewerKind {
    Text,
    Image,
    Pdf,
    Audio,
    Video,
    Unsupported,
}

/// Decoded RGBA8 bitmap ready for upload into an `egui::TextureHandle`.
#[derive(Debug, Clone)]
pub struct DecodedRgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub premultiplied: bool,
}

/// Video preview metadata for the default `PreviewAndExternal` strategy (`FS-13`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoPreviewInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub size_bytes: u64,
    pub mime_type: String,
}

/// Pure-Rust in-memory PDF document backed by `hayro` (`FS-14`).
pub struct PdfDocument {
    path: PathBuf,
    pdf: Pdf,
    page_count: usize,
}

impl std::fmt::Debug for PdfDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfDocument")
            .field("path", &self.path)
            .field("page_count", &self.page_count)
            .finish()
    }
}

impl PdfDocument {
    /// Validates and parses a local PDF file up to `max_bytes`.
    pub fn open(path: &Path, max_bytes: u64) -> Result<Self, FsError> {
        let (validated, bytes) = read_validated_bytes(path, max_bytes)?;
        let pdf = Pdf::new(Arc::new(bytes))
            .map_err(|err| FsError::Viewer(format!("failed to parse PDF: {err:?}")))?;
        let page_count = pdf.pages().len();
        if page_count > MAX_PDF_PAGES {
            return Err(FsError::Viewer(format!(
                "refusing oversized PDF ({page_count} pages, max {MAX_PDF_PAGES})"
            )));
        }
        Ok(Self {
            path: validated.canonical_path,
            pdf,
            page_count,
        })
    }

    /// Number of pages in the PDF document.
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.page_count
    }

    /// Canonical filesystem path of this PDF.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Renders `page_index` (0-based) at `zoom` (`0.5..=2.0`) onto an opaque white RGBA bitmap.
    pub fn render_page(&self, page_index: usize, zoom: f32) -> Result<DecodedRgbaImage, FsError> {
        let pages = self.pdf.pages();
        let page = pages.get(page_index).ok_or_else(|| {
            FsError::Viewer(format!(
                "PDF page {} out of bounds (total: {})",
                page_index + 1,
                pages.len()
            ))
        })?;

        let requested_scale = zoom.clamp(0.5, 2.0);
        let (base_w, base_h) = page.render_dimensions();
        let max_side = base_w.max(base_h).max(1.0);
        let safe_scale = requested_scale.min(MAX_PDF_RENDER_DIM / max_side).max(0.1);
        let cache = RenderCache::new();
        let interp = InterpreterSettings::default();
        let render_settings = RenderSettings::default();
        let pixmap_settings = PixmapSettings {
            x_scale: safe_scale,
            y_scale: safe_scale,
            bg_color: WHITE,
        };

        let pixmap = hayro::render(page, &cache, &interp, &render_settings, &pixmap_settings);
        let width = u32::from(pixmap.width());
        let height = u32::from(pixmap.height());
        let rgba = pixmap.data_as_u8_slice().to_vec();

        Ok(DecodedRgbaImage {
            width,
            height,
            rgba,
            premultiplied: true,
        })
    }
}

/// Classifies `path` using magic bytes (`infer`) first, then extension (`mime_guess`),
/// with a safe UTF-8 probe fallback for extensionless source/config files.
///
/// Immediately returns [`FileViewerKind::Unsupported`] for non-regular files (e.g., directories,
/// FIFOs/named pipes, sockets, device nodes) without calling `File::open` so special files can
/// never block the UI thread.
#[must_use]
pub fn classify_file(path: &Path) -> FileViewerKind {
    // Guard against FIFOs, sockets, device nodes, and directories before opening
    if !std::fs::metadata(path).is_ok_and(|meta| meta.is_file()) {
        return FileViewerKind::Unsupported;
    }

    // 1. Magic-byte detection on the first 8 KiB
    if let Ok(mut f) = File::open(path) {
        let mut head = [0_u8; 8192];
        if let Ok(n) = f.read(&mut head) {
            let slice = &head[..n];
            if let Some(kind) = infer::get(slice) {
                let mime = kind.mime_type();
                if mime == "application/pdf" {
                    return FileViewerKind::Pdf;
                }
                if mime.starts_with("image/") {
                    return FileViewerKind::Image;
                }
                if mime.starts_with("audio/") {
                    return FileViewerKind::Audio;
                }
                if mime.starts_with("video/") {
                    return FileViewerKind::Video;
                }
            }
        }
    }

    // 2. Extension-based MIME detection
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if matches!(ext.as_deref(), Some("svg")) {
        return FileViewerKind::Image;
    }
    if matches!(ext.as_deref(), Some("pdf")) {
        return FileViewerKind::Pdf;
    }

    if let Some(guess) = mime_guess::from_path(path).first() {
        let essence = guess.essence_str();
        if essence == "application/pdf" {
            return FileViewerKind::Pdf;
        }
        if essence.starts_with("image/") {
            return FileViewerKind::Image;
        }
        if essence.starts_with("audio/") {
            return FileViewerKind::Audio;
        }
        if essence.starts_with("video/") {
            return FileViewerKind::Video;
        }
        if essence.starts_with("text/")
            || matches!(
                essence,
                "application/json"
                    | "application/toml"
                    | "application/xml"
                    | "application/javascript"
                    | "application/x-sh"
                    | "application/x-yaml"
            )
        {
            return FileViewerKind::Text;
        }
    }

    // 3. Common source/config extensions & UTF-8 text probe fallback
    if matches!(
        ext.as_deref(),
        Some(
            "rs" | "toml"
                | "yaml"
                | "yml"
                | "md"
                | "txt"
                | "log"
                | "conf"
                | "cfg"
                | "ini"
                | "env"
                | "sh"
                | "zsh"
                | "bash"
                | "fish"
                | "py"
                | "js"
                | "ts"
                | "tsx"
                | "jsx"
                | "c"
                | "h"
                | "cpp"
                | "hpp"
                | "go"
                | "java"
                | "css"
                | "html"
                | "xml"
                | "sql"
                | "wgsl"
                | "gitignore"
                | "lock"
        )
    ) {
        return FileViewerKind::Text;
    }

    if let Ok(mut f) = File::open(path) {
        let mut head = [0_u8; 4096];
        if let Ok(n) = f.read(&mut head) {
            let slice = &head[..n];
            if !slice.contains(&0) && std::str::from_utf8(slice).is_ok() {
                return FileViewerKind::Text;
            }
        }
    }

    FileViewerKind::Unsupported
}

/// Validates and reads a UTF-8 text file safely for the in-app Text Editor (`FS-11`).
pub fn load_text_for_editor(path: &Path, max_bytes: u64) -> Result<String, FsError> {
    Ok(read_validated_utf8_text(path, max_bytes)?)
}

/// Atomically writes `content` to `path` via an exclusive same-directory temp file
/// (`create_new(true)`, preventing symlink-following attacks) + `sync_all` + `rename`.
///
/// When overwriting an existing regular file on Unix, the temporary file is created with
/// restrictive `0o600` permissions before any bytes are written, and the original file's
/// permission bits (e.g. `0o600` private secrets or `0o755` scripts) are restored on the open
/// descriptor prior to `rename`.
pub fn save_text_atomic(path: &Path, content: &str) -> Result<(), FsError> {
    let existing_perms = match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            if !meta.file_type().is_file() {
                return Err(FsError::Viewer(
                    "refusing to overwrite non-regular file or symlink".to_owned(),
                ));
            }
            Some(meta.permissions())
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(FsError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let base_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("zerta_edit");

    let mut chosen_tmp: Option<(PathBuf, File)> = None;
    for _ in 0..16 {
        let seq = ATOMIC_SAVE_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{base_name}.zerta-tmp.{}.{seq}",
            std::process::id()
        ));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        if existing_perms.is_some() {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&candidate) {
            Ok(f) => {
                chosen_tmp = Some((candidate, f));
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(source) => {
                return Err(FsError::Io {
                    path: candidate,
                    source,
                });
            }
        }
    }

    let (tmp_path, mut f) = chosen_tmp.ok_or_else(|| {
        FsError::Viewer("could not allocate unique temporary file for atomic save".to_owned())
    })?;

    let write_res = f
        .write_all(content.as_bytes())
        .and_then(|()| {
            if let Some(perms) = existing_perms {
                f.set_permissions(perms)?;
            }
            Ok(())
        })
        .and_then(|()| f.sync_all());
    drop(f);

    if let Err(source) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(FsError::Io {
            path: tmp_path,
            source,
        });
    }

    std::fs::rename(&tmp_path, path).map_err(|source| {
        let _ = std::fs::remove_file(&tmp_path);
        FsError::Io {
            path: path.to_path_buf(),
            source,
        }
    })?;

    // Sync parent directory entry so rename durability survives sudden power loss (`M3`).
    #[cfg(unix)]
    if let Ok(dir_handle) = File::open(parent) {
        let _ = dir_handle.sync_all();
    }

    Ok(())
}

/// Safely loads and decodes an image (`PNG`, `JPEG`, `GIF`, `WebP`, `BMP`, `ICO`, or `SVG`),
/// scaling oversized images proportionally within `max_dim` to protect system memory.
pub fn decode_image_rgba(
    path: &Path,
    max_bytes: u64,
    max_dim: u32,
) -> Result<DecodedRgbaImage, FsError> {
    let is_svg_hint = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let read_cap = if is_svg_hint {
        max_bytes.min(MAX_SVG_VIEWER_BYTES as u64)
    } else {
        max_bytes
    };
    let (validated, bytes) = read_validated_bytes(path, read_cap)?;

    let is_svg = validated
        .canonical_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));

    if is_svg {
        if bytes.len() > MAX_SVG_VIEWER_BYTES {
            return Err(FsError::Viewer(format!(
                "refusing oversized SVG ({} bytes, max {MAX_SVG_VIEWER_BYTES})",
                bytes.len()
            )));
        }
        let xml = String::from_utf8(bytes)
            .map_err(|_| FsError::Viewer("SVG file is not valid UTF-8".to_owned()))?;
        let upper = xml.to_ascii_uppercase();
        if upper.contains("<!ENTITY") || upper.contains("<!DOCTYPE") {
            return Err(FsError::Viewer(
                "refusing SVG with XML DTD/ENTITY declarations".to_owned(),
            ));
        }
        let raster = render_svg_to_rgba(&xml, max_dim, max_dim)
            .ok_or_else(|| FsError::Viewer("failed to rasterize SVG image".to_owned()))?;
        return Ok(DecodedRgbaImage {
            width: raster.width,
            height: raster.height,
            rgba: raster.rgba_premultiplied,
            premultiplied: true,
        });
    }

    let mut reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|err| FsError::Viewer(format!("failed to detect image format: {err}")))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DECODE_IMAGE_DIM);
    limits.max_image_height = Some(MAX_DECODE_IMAGE_DIM);
    limits.max_alloc = Some(MAX_DECODE_IMAGE_ALLOC_BYTES);
    reader.limits(limits);

    let (orig_w, orig_h) = reader
        .into_dimensions()
        .map_err(|err| FsError::Viewer(format!("invalid or oversized image header: {err}")))?;
    if orig_w == 0 || orig_h == 0 || orig_w > MAX_DECODE_IMAGE_DIM || orig_h > MAX_DECODE_IMAGE_DIM
    {
        return Err(FsError::Viewer(format!(
            "refusing oversized image ({orig_w}x{orig_h}, max {MAX_DECODE_IMAGE_DIM}px)"
        )));
    }

    let mut decode_reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|err| FsError::Viewer(format!("failed to detect image format: {err}")))?;
    let mut decode_limits = Limits::default();
    decode_limits.max_image_width = Some(MAX_DECODE_IMAGE_DIM);
    decode_limits.max_image_height = Some(MAX_DECODE_IMAGE_DIM);
    decode_limits.max_alloc = Some(MAX_DECODE_IMAGE_ALLOC_BYTES);
    decode_reader.limits(decode_limits);

    let mut img = decode_reader
        .decode()
        .map_err(|err| FsError::Viewer(format!("failed to decode image: {err}")))?;
    if img.width() > max_dim || img.height() > max_dim {
        img = img.resize(max_dim, max_dim, FilterType::Triangle);
    }
    let rgba = img.to_rgba8();
    Ok(DecodedRgbaImage {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
        premultiplied: false,
    })
}

/// Inspects metadata for a video file under the default `PreviewAndExternal` mode (`FS-13`).
///
/// Only file metadata and MIME type are inspected; video bytes are never loaded into memory.
pub fn inspect_video_preview(path: &Path) -> Result<VideoPreviewInfo, FsError> {
    let validated = validate_open_file(path, DEFAULT_MAX_VIDEO_PREVIEW_BYTES)?;
    let file_name = validated
        .canonical_path
        .file_name()
        .map_or_else(|| "video".to_owned(), |n| n.to_string_lossy().into_owned());
    let mime_type = mime_guess::from_path(&validated.canonical_path)
        .first()
        .map_or_else(|| "video/unknown".to_owned(), |m| m.to_string());
    Ok(VideoPreviewInfo {
        path: validated.canonical_path,
        file_name,
        size_bytes: validated.size_bytes,
        mime_type,
    })
}

/// Opens a local file or directory safely in the user's default OS application
/// (`xdg-open` on Linux) without shell interpolation (`Ctrl+Click` / external media launcher).
///
/// Rejects special files (FIFOs, sockets, devices), `.desktop` launchers, and executable
/// regular files so `Ctrl+Click` cannot silently execute untrusted scripts or binaries.
pub fn open_in_external_app(path: &Path) -> Result<(), FsError> {
    let canonical = std::fs::canonicalize(path).map_err(|source| FsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let path_str = canonical.to_string_lossy();
    if path_str.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(FsError::Viewer(
            "refusing to open path containing control characters".to_owned(),
        ));
    }

    let meta = std::fs::metadata(&canonical).map_err(|source| FsError::Io {
        path: canonical.clone(),
        source,
    })?;
    let ft = meta.file_type();
    if !ft.is_file() && !ft.is_dir() {
        return Err(FsError::Viewer(
            "refusing to open special non-regular filesystem node externally".to_owned(),
        ));
    }
    if ft.is_file() && is_disallowed_external_executable(&canonical, &meta) {
        return Err(FsError::Viewer(
            "refusing to launch executable or .desktop file via external opener; run it explicitly in the terminal".to_owned(),
        ));
    }

    #[cfg(target_os = "linux")]
    let launcher = "xdg-open";
    #[cfg(target_os = "macos")]
    let launcher = "open";
    #[cfg(target_os = "windows")]
    let launcher = "explorer";

    Command::new(launcher)
        .arg(&canonical)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|source| FsError::Io {
            path: canonical,
            source,
        })?;
    Ok(())
}

fn is_disallowed_external_executable(path: &Path, meta: &std::fs::Metadata) -> bool {
    let blocked_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("desktop"));
    if blocked_ext {
        return true;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 != 0 {
            return true;
        }
    }

    #[cfg(not(unix))]
    let _ = meta;

    false
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn classifies_text_image_and_pdf_and_saves_atomically() {
        let dir = tempdir().unwrap();

        let txt = dir.path().join("notes.md");
        save_text_atomic(&txt, "# ZERTA\nHello").unwrap();
        assert_eq!(classify_file(&txt), FileViewerKind::Text);
        assert_eq!(load_text_for_editor(&txt, 4096).unwrap(), "# ZERTA\nHello");

        let svg = dir.path().join("box.svg");
        std::fs::write(
            &svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="red"/></svg>"#,
        )
        .unwrap();
        assert_eq!(classify_file(&svg), FileViewerKind::Image);
        let decoded = decode_image_rgba(&svg, 1024 * 1024, 128).unwrap();
        assert_eq!(decoded.width, 16);
        assert_eq!(decoded.height, 16);

        // Minimal valid 1-page PDF fixture verified through `hayro`
        let minimal_pdf = b"%PDF-1.4\n\
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] >> endobj\n\
xref\n0 4\n0000000000 65535 f \n0000000009 00000 n \n0000000058 00000 n \n0000000115 00000 n \n\
trailer << /Size 4 /Root 1 0 R >>\nstartxref\n183\n%%EOF\n";
        let pdf_path = dir.path().join("sample.pdf");
        std::fs::write(&pdf_path, minimal_pdf).unwrap();
        assert_eq!(classify_file(&pdf_path), FileViewerKind::Pdf);
        let doc = PdfDocument::open(&pdf_path, 1024 * 1024).unwrap();
        assert_eq!(doc.page_count(), 1);
        let rendered = doc.render_page(0, 1.0).unwrap();
        assert_eq!(rendered.width, 100);
        assert_eq!(rendered.height, 100);
        assert_eq!(rendered.rgba.len(), 100 * 100 * 4);
    }

    #[cfg(unix)]
    #[test]
    fn external_opener_blocks_executables_desktop_entries_and_fifos() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempdir().unwrap();

        let desktop = dir.path().join("evil.desktop");
        std::fs::write(&desktop, "[Desktop Entry]\nExec=id\n").unwrap();
        assert!(matches!(
            open_in_external_app(&desktop),
            Err(FsError::Viewer(_))
        ));

        let script = dir.path().join("run.sh");
        std::fs::write(&script, "#!/bin/sh\necho pwn\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            open_in_external_app(&script),
            Err(FsError::Viewer(_))
        ));

        let fifo = dir.path().join("pipe.fifo");
        let status = Command::new("mkfifo").arg(&fifo).status().unwrap();
        assert!(status.success());
        assert!(matches!(
            open_in_external_app(&fifo),
            Err(FsError::Viewer(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn save_text_atomic_preserves_private_and_executable_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempdir().unwrap();

        let secret = dir.path().join("secret.env");
        std::fs::write(&secret, "API_KEY=old\n").unwrap();
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();

        save_text_atomic(&secret, "API_KEY=new\n").unwrap();
        let secret_mode = std::fs::symlink_metadata(&secret)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(secret_mode, 0o600, "private 0600 mode must be preserved");
        assert_eq!(std::fs::read_to_string(&secret).unwrap(), "API_KEY=new\n");

        let script = dir.path().join("deploy.sh");
        std::fs::write(&script, "#!/bin/sh\necho old\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        save_text_atomic(&script, "#!/bin/sh\necho new\n").unwrap();
        let script_mode = std::fs::symlink_metadata(&script)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(script_mode, 0o755, "executable 0755 mode must be preserved");
        assert_eq!(
            std::fs::read_to_string(&script).unwrap(),
            "#!/bin/sh\necho new\n"
        );
    }

    #[test]
    fn rejects_png_decompression_bomb_before_allocating_bitmap() {
        let dir = tempdir().unwrap();
        let bomb = dir.path().join("bomb.png");
        // Minimal PNG signature + IHDR chunk declaring 30,000 x 30,000 RGBA (~3.6 GiB uncompressed)
        let mut png = Vec::new();
        png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        png.extend_from_slice(&13_u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&30_000_u32.to_be_bytes());
        png.extend_from_slice(&30_000_u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
        png.extend_from_slice(&0_u32.to_be_bytes()); // dummy CRC (dimensions checked pre-decode)
        std::fs::write(&bomb, &png).unwrap();

        let res = decode_image_rgba(&bomb, 1024 * 1024, 1024);
        assert!(
            matches!(res, Err(FsError::Viewer(_))),
            "30000x30000 PNG bomb must be rejected before full decode"
        );

        let entity_svg = dir.path().join("entity.svg");
        std::fs::write(
            &entity_svg,
            r#"<!DOCTYPE svg [<!ENTITY lol "lol">]><svg xmlns="http://www.w3.org/2000/svg"/>"#,
        )
        .unwrap();
        assert!(matches!(
            decode_image_rgba(&entity_svg, 1024 * 1024, 512),
            Err(FsError::Viewer(_))
        ));
    }
}
