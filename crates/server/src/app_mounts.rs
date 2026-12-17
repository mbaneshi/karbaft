//! App mounts (ADR 0027): a module's built browser app, served from the
//! directory the site config names in `[apps] <module id>`, to signed-in end
//! users only. Generic: this file names no module.
//!
//! An address is the site's not-found page unless the module is on,
//! `[end_users]` is set, and the directory exists and is not refused (it may
//! neither hold `data_dir` nor overlap the local storage directory). Then `GET /<prefix>` goes
//! to `/<prefix>/`, and a visitor who is not signed in goes to `/u/sign-in`.
//!
//! These files come from disk on the public internet. A requested path is
//! taken only as plain names (no `..`, no dot files, no backslash), and what
//! it resolves to, symlinks followed, must still be inside the directory.

use crate::app::AppState;
use crate::end_users::{MaybeSubject, query_encode};
use crate::public::{not_found, server_error};
use crate::storage::local_dir;
use axum::{
    Router,
    body::Body,
    extract::{Path, State, rejection::PathRejection},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};
use karb_core::config::Config;
use karb_core::storage::Backend;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path as FsPath, PathBuf};
use tokio::io::AsyncReadExt;

const INDEX: &str = "index.html";

/// Three routes per compiled mount, whatever the module's state (checked per
/// request). Also logs what is wrong with `[apps]`, once, at boot.
pub fn routes(state: &AppState) -> Router<AppState> {
    let mounts = state.modules.app_mounts();
    let ids: Vec<&str> = mounts.iter().map(|(id, _)| id.as_str()).collect();
    let signs_in = state.end_users.enabled();
    for warning in config_warnings(&state.config.apps, &ids, signs_in) {
        tracing::warn!("{warning}");
    }
    for id in &ids {
        if let Err(why) = app_dir(&state.config, id) {
            log_refused(id, why);
        }
    }
    let mut router = Router::new();
    for (module, mount) in mounts {
        let prefix = mount.prefix;
        let m = module.clone();
        let bare = get(move |State(state): State<AppState>, uri: Uri| async move {
            if root_of(&state, &m).is_none() {
                return not_found(&state).await;
            }
            let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
            redirect(
                &state,
                StatusCode::PERMANENT_REDIRECT,
                &format!("/{prefix}/{query}"),
            )
        });
        let m = module.clone();
        let index = get(
            move |State(state): State<AppState>,
                  who: MaybeSubject,
                  headers: HeaderMap,
                  uri: Uri| async move {
                let inm = headers.get(header::IF_NONE_MATCH);
                serve(&state, &m, who, &uri, "", inm).await
            },
        );
        let file = get(
            move |State(state): State<AppState>,
                  who: MaybeSubject,
                  headers: HeaderMap,
                  uri: Uri,
                  path: Result<Path<String>, PathRejection>| async move {
                let inm = headers.get(header::IF_NONE_MATCH);
                match path {
                    Ok(Path(path)) => serve(&state, &module, who, &uri, &path, inm).await,
                    // Not UTF-8 once decoded: no such file.
                    Err(_) => not_found(&state).await,
                }
            },
        );
        router = router
            .route(&format!("/{prefix}"), bare)
            .route(&format!("/{prefix}/"), index)
            .route(&format!("/{prefix}/{{*path}}"), file);
    }
    router
}

/// What the boot log says about `[apps]`, given the compiled mounts' modules.
fn config_warnings(
    apps: &BTreeMap<String, PathBuf>,
    mounted: &[&str],
    signs_in: bool,
) -> Vec<String> {
    let nobody = (!signs_in && !apps.is_empty()).then(|| {
        "[apps] is set without [end_users]: no app is served and members keep no files".to_owned()
    });
    let each = apps.iter().filter_map(|(key, dir)| {
        if !mounted.contains(&key.as_str()) {
            Some(format!(
                "[apps] {key}: no module in this build has an app by that name; ignored"
            ))
        } else if !dir.is_dir() {
            Some(format!(
                "[apps] {key}: {} is not a directory; the app is not served",
                dir.display()
            ))
        } else {
            None
        }
    });
    nobody.into_iter().chain(each).collect()
}

/// The canonical directory to serve from, or `None` when the app is absent.
/// Resolved per request, so a deploy may swap a symlink under a running site.
fn root_of(state: &AppState, module: &str) -> Option<PathBuf> {
    if !state.modules.is_enabled(module) || !state.end_users.enabled() {
        return None;
    }
    app_dir(&state.config, module).unwrap_or_else(|why| {
        log_refused(module, why);
        None
    })
}

fn log_refused(module: &str, why: &str) {
    tracing::error!("[apps] {module}: the directory {why}; the app is not served");
}

/// The configured directory, canonical. `Ok(None)` when there is none;
/// `Err` says why the one there is may not be served.
fn app_dir(config: &Config, module: &str) -> Result<Option<PathBuf>, &'static str> {
    let dir = config.apps.get(module);
    let Some(root) = dir.and_then(|d| std::fs::canonicalize(d).ok()) else {
        return Ok(None);
    };
    if !root.is_dir() {
        return Ok(None);
    }
    // The database and, by default, the stored files live there. A directory
    // nested inside it is fine. What cannot be checked is refused.
    let data = std::fs::canonicalize(&config.data_dir);
    if data.and_then(|data| within(&data, &root)).unwrap_or(true) {
        return Err("is or holds data_dir");
    }
    if config.storage.backend == Backend::Local {
        let overlaps = match std::fs::canonicalize(local_dir(config)) {
            Ok(blobs) => {
                within(&blobs, &root).unwrap_or(true) || within(&root, &blobs).unwrap_or(true)
            }
            // Nothing is stored yet.
            Err(e) => e.kind() != ErrorKind::NotFound,
        };
        if overlaps {
            return Err("overlaps the local storage directory");
        }
    }
    Ok(Some(root))
}

/// Whether canonical `inner` is `outer` or below it. By file identity, so
/// that another spelling on a disk that ignores case still counts.
#[cfg(unix)]
fn within(inner: &FsPath, outer: &FsPath) -> std::io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let id = |p: &FsPath| std::fs::metadata(p).map(|m| (m.dev(), m.ino()));
    let outer = id(outer)?;
    for dir in inner.ancestors() {
        if id(dir)? == outer {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(not(unix))]
fn within(inner: &FsPath, outer: &FsPath) -> std::io::Result<bool> {
    Ok(inner.starts_with(outer))
}

/// Whether members may keep files: some app is configured for a module that
/// is on, and its mount is not refused.
pub fn member_storage_open(state: &AppState) -> bool {
    state.modules.app_mounts().iter().any(|(id, _)| {
        state.modules.is_enabled(id)
            && state.config.apps.contains_key(id)
            && app_dir(&state.config, id).is_ok()
    })
}

struct Validators {
    len: u64,
    tag: String,
}

enum Found {
    /// Opened, with the length and tag of that same open file.
    File(tokio::fs::File, Validators),
    /// Nothing by that name (or a directory).
    Missing,
    /// Outside the directory, or unreadable.
    Refused,
}

/// Opens `root/name`. `root` is canonical; `name` has passed [`plain`].
async fn read_inside(root: &FsPath, name: &str) -> Found {
    let real = match tokio::fs::canonicalize(root.join(name)).await {
        Ok(real) => real,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Found::Missing;
        }
        Err(_) => return Found::Refused,
    };
    // Component-wise: `/x/app-old` is not inside `/x/app`.
    if !real.starts_with(root) {
        return Found::Refused;
    }
    match tokio::fs::metadata(&real).await {
        Ok(m) if m.is_dir() => Found::Missing,
        // Only regular files: opening a FIFO would hang the request.
        Ok(m) if m.is_file() => {
            let Ok(file) = tokio::fs::File::open(&real).await else {
                return Found::Refused;
            };
            // Length and tag come from the file we hold, so they match the
            // bytes streamed even if a deploy replaces the path meanwhile.
            match file.metadata().await {
                Ok(m) if m.is_file() => Found::File(
                    file,
                    Validators {
                        len: m.len(),
                        tag: etag(&m),
                    },
                ),
                _ => Found::Refused,
            }
        }
        _ => Found::Refused,
    }
}

/// A strong validator from size and modification time (nanoseconds): cheap,
/// and it needs no read of the file, which a content hash would. A rewrite
/// that keeps both size and mtime to the clock's tick is not seen; build
/// tools that copy with `cp -p` keep mtimes, so a changed file differs in
/// one of the two in practice.
fn etag(m: &std::fs::Metadata) -> String {
    let nanos = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    format!("\"{:x}-{:x}\"", m.len(), nanos)
}

/// Whether an `If-None-Match` value covers `tag` (weak comparison, as RFC
/// 9110 requires for this header).
fn none_match(value: &str, tag: &str) -> bool {
    value
        .split(',')
        .map(str::trim)
        .any(|t| t == "*" || t.strip_prefix("W/").unwrap_or(t) == tag)
}

/// Whether a decoded path is only plain file names. This refuses `..`, `.`,
/// absolute paths, empty segments, backslashes, NUL and dot files.
fn plain(path: &str) -> bool {
    path.split('/')
        .all(|s| !s.is_empty() && !s.starts_with('.') && !s.contains(['\\', '\0']))
}

async fn serve(
    state: &AppState,
    module: &str,
    MaybeSubject(who): MaybeSubject,
    uri: &Uri,
    path: &str,
    if_none_match: Option<&HeaderValue>,
) -> Response {
    let Some(root) = root_of(state, module) else {
        return not_found(state).await;
    };
    if who.is_none() {
        let next = uri.path_and_query().map_or(uri.path(), |p| p.as_str());
        let to = format!("/u/sign-in?next={}", query_encode(next));
        return redirect(state, StatusCode::SEE_OTHER, &to);
    }
    // `deep/link/` is the same address as `deep/link`.
    let path = path.strip_suffix('/').unwrap_or(path);
    let mut name = if path.is_empty() { INDEX } else { path };
    if !plain(name) {
        return not_found(state).await;
    }
    let mut found = read_inside(&root, name).await;
    // The app's own routes have no extension; a missing asset stays missing.
    let is_route = !name.rsplit('/').next().unwrap_or(name).contains('.');
    if is_route && matches!(found, Found::Missing) {
        name = INDEX;
        found = read_inside(&root, name).await;
    }
    let Found::File(file, Validators { len, tag }) = found else {
        return not_found(state).await;
    };
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    let mut kind = mime.essence_str().to_owned();
    if kind.starts_with("text/") || kind.ends_with("javascript") {
        kind.push_str("; charset=utf-8");
    }
    // Hashed build output never changes under its name. `private`: it is for
    // signed-in members, so no shared cache may keep it. Everything else
    // (index.html, version.json, the fallback) is revalidated, so a deploy
    // shows at the next load.
    let cache = if name.starts_with("_app/immutable/") {
        "private, max-age=31536000, immutable"
    } else {
        "private, no-cache"
    };
    let mut headers = HeaderMap::new();
    let mut put = |name: header::HeaderName, value: &str| {
        if let Ok(v) = HeaderValue::from_str(value) {
            headers.insert(name, v);
        }
    };
    put(header::CONTENT_TYPE, &kind);
    put(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    put(header::CONTENT_SECURITY_POLICY, "frame-ancestors 'none'");
    put(header::CACHE_CONTROL, cache);
    put(header::ETAG, &tag);
    let fresh = if_none_match
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| none_match(v, &tag));
    if fresh {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    let stream = futures_util::stream::unfold(file, |mut f| async move {
        let mut buf = vec![0u8; 64 * 1024];
        match f.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<_, std::io::Error>(buf), f))
            }
            Err(e) => Some((Err(e), f)),
        }
    });
    let mut res = Body::from_stream(stream).into_response();
    res.headers_mut().extend(headers);
    res.headers_mut()
        .insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    res
}

fn redirect(state: &AppState, status: StatusCode, to: &str) -> Response {
    match HeaderValue::try_from(to) {
        Ok(to) => (status, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "app redirect", &e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_about_unknown_keys_and_missing_directories() {
        let dir = tempfile::tempdir().unwrap();
        let apps = |key: &str, path: PathBuf| BTreeMap::from([(key.to_owned(), path)]);
        assert!(config_warnings(&apps("cad", dir.path().into()), &["cad"], true).is_empty());
        let w = config_warnings(&apps("cda", dir.path().into()), &["cad"], true);
        assert!(w.len() == 1 && w[0].contains("[apps] cda"), "{w:?}");
        let w = config_warnings(&apps("cad", dir.path().join("nope")), &["cad"], true);
        assert!(w.len() == 1 && w[0].contains("nope"), "{w:?}");
    }

    #[test]
    fn warns_about_apps_without_sign_in() {
        let dir = tempfile::tempdir().unwrap();
        let apps = BTreeMap::from([("cad".to_owned(), dir.path().to_path_buf())]);
        let w = config_warnings(&apps, &["cad"], false);
        assert!(w.len() == 1 && w[0].contains("[end_users]"), "{w:?}");
        assert!(config_warnings(&BTreeMap::new(), &["cad"], false).is_empty());
    }

    #[test]
    fn only_plain_names_are_paths() {
        assert!(plain("a.js") && plain("assets/a..b.js"));
        for bad in [
            "",
            "/etc/passwd",
            "..",
            "../x",
            "a/..",
            "a/./b",
            "a//b",
            "a\\b",
            "a\0",
            ".env",
            "a/.git/config",
        ] {
            assert!(!plain(bad), "{bad:?}");
        }
    }
}
