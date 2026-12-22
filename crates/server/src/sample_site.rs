//! A sample site says so. `karb pack apply --demo` leaves a marker file in
//! the site's data folder before it writes made-up content; a server that
//! finds it at start puts a line above the header of every public page,
//! asks search engines not to index, and serves an empty sitemap. No pack
//! field or dashboard setting reaches it (operator notes:
//! `docs/guides/pack-format.md`).

use anyhow::Context;
use axum::{http::HeaderValue, response::Response};
use chrono::{DateTime, Utc};
use std::io::{ErrorKind, Write};
use std::path::Path;

/// The marker's name, directly in the data folder and nowhere else.
pub const FILE: &str = "sample-site";

/// The line a sample site shows, per language. The control room's demo check
/// looks for it.
pub const LINE_FA: &str = "این سایت نمونه است و برای نمایش ساخته شده";
pub const LINE_AR: &str = "هذا موقع تجريبي أُنشئ للعرض";
pub const LINE_EN: &str = "This is a sample site, made for demonstration";

/// The answer header, with [`INTAKE_DISCARDED`] as its value, by which a
/// sample site says it keeps nothing a visitor sends. The control room's demo
/// check reads it.
pub const INTAKE_HEADER: &str = "x-karb-sample-intake";
pub const INTAKE_DISCARDED: &str = "discarded";

/// Only a missing file means no: in doubt the site is a sample. Its content
/// is never read.
pub fn is_sample(data_dir: &Path) -> bool {
    !matches!(
        std::fs::symlink_metadata(data_dir.join(FILE)),
        Err(e) if e.kind() == ErrorKind::NotFound
    )
}

/// Writes the marker, one line for the operator. One already there is kept.
pub fn mark(data_dir: &Path, pack_id: &str, now: DateTime<Utc>) -> anyhow::Result<()> {
    let path = data_dir.join(FILE);
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    match made {
        Ok(mut f) => writeln!(f, "{} {pack_id}", now.format("%Y-%m-%d")),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
    .with_context(|| {
        format!(
            "cannot write {}: no made-up content was added",
            path.display()
        )
    })
}

/// The header every answer of a sample site carries.
pub(crate) async fn noindex(mut res: Response) -> Response {
    res.headers_mut()
        .insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}
