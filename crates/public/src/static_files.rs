//! The theme's static files: what is sent, and under which tag.

use crate::render::Renderer;

/// A theme file, its tag, and whether the asker already holds it.
pub struct ThemeFile {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub etag: String,
    pub unchanged: bool,
}

/// The theme file at `path`; `held` is the request's `If-None-Match`.
pub fn theme_file(renderer: &Renderer, path: &str, held: Option<&str>) -> Option<ThemeFile> {
    let (bytes, mime) = renderer.static_file(path)?;
    let etag = static_etag(&bytes);
    let unchanged = held.is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    Some(ThemeFile {
        bytes,
        mime,
        etag,
        unchanged,
    })
}

/// How a browser may keep a theme file.
pub const STATIC_CACHE: &str = "public, max-age=86400";

/// The tag of these bytes, as a browser sends it back.
pub fn static_etag(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(bytes);
    let hex: String = d[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("\"{hex}\"")
}
