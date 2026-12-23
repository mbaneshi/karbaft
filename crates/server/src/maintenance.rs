//! Maintenance mode: the site is closed while an upgrade is checked.
//!
//! The switch is the file [`FILE`] in the data directory, which only root and
//! the site's own user can write. While it is there (read on every request,
//! so no restart is needed):
//!
//! - every request answers 503 with `Retry-After`, except `/healthz` (200,
//!   `maintenance`) and `/readyz` (the usual readiness verdict);
//! - a request carrying the file's one-time value in the [`HEADER`] header is
//!   served as usual: the upgrade's smoke test. The value is the file's first
//!   line, at least [`MIN_PASS`] characters; a shorter or missing one lets
//!   nothing through. The sender's address is never enough;
//! - the background tasks that write or send wait ([`Maintenance::open`]).
//!
//! The page is plain: it reads nothing from the database. Answering a GET it
//! reloads itself, so a payer back from the bank gets through once the site
//! opens; after any other method it does not.
//!
//! The mode is for upgrades: `karb-ctl upgrade-recover`, which the unit runs
//! before each start, removes a file no running upgrade holds (deploy/README.md,
//! "Maintenance mode").

use crate::app::AppState;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The switch's name in the data directory.
pub const FILE: &str = "maintenance";
/// The request header that carries the one-time value; on a maintenance
/// answer it says `on`, which tells a local caller to try again.
pub const HEADER: &str = "x-karb-maintenance";
/// The shortest one-time value that lets a request through.
pub const MIN_PASS: usize = 32;
/// `Retry-After` of a maintenance answer, in seconds.
pub const RETRY_AFTER_SECS: u64 = 120;
/// How often the maintenance page of a GET reloads itself, in seconds.
pub const RELOAD_SECS: u64 = 20;
/// How often a waiting task looks again.
const RECHECK: Duration = Duration::from_secs(1);

pub const SENTENCE: &str = "در حال به‌روزرسانی سایت هستیم و چند دقیقهٔ دیگر برمی‌گردیم.";

#[derive(Debug, Clone)]
pub struct Maintenance {
    file: PathBuf,
}

impl Maintenance {
    pub fn new(data_dir: &Path) -> Maintenance {
        Maintenance {
            file: data_dir.join(FILE),
        }
    }

    /// Whether the site is closed. A switch that is there but cannot be
    /// looked at counts as on.
    pub fn on(&self) -> bool {
        !matches!(self.file.symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound)
    }

    /// Returns once the site is open. A background task calls it before each
    /// pass, so what was due waits and runs afterwards.
    pub async fn open(&self) {
        while self.on() {
            tokio::time::sleep(RECHECK).await;
        }
    }

    /// Whether `headers` carry the switch's one-time value.
    fn passes(&self, headers: &HeaderMap) -> bool {
        let Some(sent) = headers.get(HEADER) else {
            return false;
        };
        let mut text = Vec::new();
        let read =
            std::fs::File::open(&self.file).and_then(|f| f.take(1024).read_to_end(&mut text));
        if read.is_err() {
            return false;
        }
        let first = text.split(|b| *b == b'\n').next().unwrap_or_default();
        let value = first.trim_ascii();
        value.len() >= MIN_PASS && same(value, sent.as_bytes())
    }
}

/// Equality in time that does not depend on where the two differ (or on
/// their lengths): the digests are compared in full.
fn same(a: &[u8], b: &[u8]) -> bool {
    let (a, b) = (Sha256::digest(a), Sha256::digest(b));
    let diff = a.iter().zip(b.iter()).fold(0u8, |d, (x, y)| d | (x ^ y));
    std::hint::black_box(diff) == 0
}

/// The outermost layer: answers every request while the site is closed.
pub async fn gate(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let m = &state.maintenance;
    if !m.on() || matches!(req.uri().path(), "/healthz" | "/readyz") || m.passes(req.headers()) {
        return next.run(req).await;
    }
    closed(req.method(), req.headers())
}

fn closed(method: &Method, headers: &HeaderMap) -> Response {
    let wants_html = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/html"));
    let (kind, body) = if wants_html {
        ("text/html; charset=utf-8", page(method == Method::GET))
    } else {
        ("text/plain; charset=utf-8", SENTENCE.to_owned())
    };
    let mut res = (StatusCode::SERVICE_UNAVAILABLE, body).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
    h.insert(header::RETRY_AFTER, HeaderValue::from(RETRY_AFTER_SECS));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(HEADER, HeaderValue::from_static("on"));
    res
}

fn page(reload: bool) -> String {
    let reload = if reload {
        format!("<meta http-equiv=\"refresh\" content=\"{RELOAD_SECS}\">\n")
    } else {
        String::new()
    };
    format!(
        "<!doctype html>\n<html lang=\"fa\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"robots\" content=\"noindex\">\n{reload}<title>به‌زودی برمی‌گردیم</title>\n\
         <style>:root{{color-scheme:light dark}}body{{font-family:Vazirmatn,Tahoma,sans-serif;\
         display:grid;place-items:center;min-height:100vh;margin:0;padding:1rem;\
         text-align:center}}</style>\n</head>\n<body>\n<p>{SENTENCE}</p>\n</body>\n</html>\n"
    )
}
