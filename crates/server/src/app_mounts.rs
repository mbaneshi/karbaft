//! App mounts (ADR 0027): a module's built browser app, served from the
//! directory the site config names in `[apps] <module id>`, to signed-in end
//! users only. Generic: this file names no module.
//!
//! An address is the site's not-found page unless the module is on,
//! `[end_users]` is set and the directory exists. Then `GET /<prefix>` goes
//! to `/<prefix>/`, and a visitor who is not signed in goes to `/u/sign-in`.
//!
//! These files come from disk on the public internet. A requested path is
//! taken only as plain names (no `..`, no dot files, no backslash), and what
//! it resolves to, symlinks followed, must still be inside the directory.

use crate::app::AppState;
use crate::end_users::{MaybeSubject, query_encode};
use crate::public::{not_found, server_error};
use axum::{
    Router,
    extract::{Path, State, rejection::PathRejection},
    http::{HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::PathBuf;

const INDEX: &str = "index.html";

/// Three routes per compiled mount, whatever the module's state (checked per
/// request). Also logs what is wrong with `[apps]`, once, at boot.
pub fn routes(state: &AppState) -> Router<AppState> {
    let mounts = state.modules.app_mounts();
    let ids: Vec<&str> = mounts.iter().map(|(id, _)| id.as_str()).collect();
    for warning in config_warnings(&state.config.apps, &ids) {
        tracing::warn!("{warning}");
    }
    let mut router = Router::new();
    for (module, mount) in mounts {
        let prefix = mount.prefix;
        let m = module.clone();
        let bare = get(move |State(state): State<AppState>, uri: Uri| async move {
            if root_of(&state, &m).await.is_none() {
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
            move |State(state): State<AppState>, who: MaybeSubject, uri: Uri| async move {
                serve(&state, &m, who, &uri, "").await
            },
        );
        let file = get(
            move |State(state): State<AppState>,
                  who: MaybeSubject,
                  uri: Uri,
                  path: Result<Path<String>, PathRejection>| async move {
                match path {
                    Ok(Path(path)) => serve(&state, &module, who, &uri, &path).await,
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
fn config_warnings(apps: &BTreeMap<String, PathBuf>, mounted: &[&str]) -> Vec<String> {
    apps.iter()
        .filter_map(|(key, dir)| {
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
        })
        .collect()
}

/// The canonical directory to serve from, or `None` when the app is absent.
/// Resolved per request, so a deploy may swap a symlink under a running site.
async fn root_of(state: &AppState, module: &str) -> Option<PathBuf> {
    if !state.modules.is_enabled(module) || !state.end_users.enabled() {
        return None;
    }
    let root = tokio::fs::canonicalize(state.config.apps.get(module)?)
        .await
        .ok()?;
    tokio::fs::metadata(&root)
        .await
        .ok()?
        .is_dir()
        .then_some(root)
}

enum Found {
    File(Vec<u8>),
    /// Nothing by that name (or a directory).
    Missing,
    /// Outside the directory, or unreadable.
    Refused,
}

/// Reads `root/name`. `root` is canonical; `name` has passed [`plain`].
async fn read_inside(root: &std::path::Path, name: &str) -> Found {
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
        Ok(m) if m.is_file() => tokio::fs::read(&real)
            .await
            .map_or(Found::Refused, Found::File),
        _ => Found::Refused,
    }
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
) -> Response {
    let Some(root) = root_of(state, module).await else {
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
    let Found::File(body) = found else {
        return not_found(state).await;
    };
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    let mut kind = mime.essence_str().to_owned();
    if kind.starts_with("text/") || kind.ends_with("javascript") {
        kind.push_str("; charset=utf-8");
    }
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        (
            header::CONTENT_SECURITY_POLICY,
            "frame-ancestors 'none'".to_owned(),
        ),
        // For members only: no shared cache may keep it.
        (header::CACHE_CONTROL, "private, no-cache".to_owned()),
    ];
    (headers, body).into_response()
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
        assert!(config_warnings(&apps("cad", dir.path().into()), &["cad"]).is_empty());
        let w = config_warnings(&apps("cda", dir.path().into()), &["cad"]);
        assert!(w.len() == 1 && w[0].contains("[apps] cda"), "{w:?}");
        let w = config_warnings(&apps("cad", dir.path().join("nope")), &["cad"]);
        assert!(w.len() == 1 && w[0].contains("nope"), "{w:?}");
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
