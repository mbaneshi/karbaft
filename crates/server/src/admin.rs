//! The dashboard SPA, embedded in the binary and served under `/admin/`.

use crate::app::AppState;
use crate::app_mounts::none_match;
use crate::brand::{Brand, ICONS};
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use karb_core::text::Lang;
use rust_embed::{EmbeddedFile, RustEmbed};
use serde_json::json;

#[derive(RustEmbed)]
#[folder = "../../web/dashboard/build/"]
struct Dashboard;

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/admin", get(|| async { Redirect::permanent("/admin/") }))
        .route(
            "/admin/",
            get(|State(s): State<AppState>, h: HeaderMap| async move { serve("", &h, &s) }),
        )
        .route(
            "/admin/{*path}",
            get(
                |State(s): State<AppState>, Path(p): Path<String>, h: HeaderMap| async move {
                    serve(&p, &h, &s)
                },
            ),
        )
}

/// The page's opening tag as built, and as a site that is not Persian-speaking
/// gets it: the dashboard starts in Portuguese on a Portuguese site until a person
/// chooses. A text the Portuguese dashboard does not have yet shows in English.
const PERSIAN_TAG: &str = r#"<html lang="fa" dir="rtl">"#;
const PORTUGUESE_TAG: &str = r#"<html lang="pt-PT" dir="ltr" data-default-lang="pt">"#;

fn serve(path: &str, asked: &HeaderMap, state: &AppState) -> Response {
    let path = path.trim_start_matches('/');
    if path.split('/').any(|seg| seg == "..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if let Some(response) = branded(crate::brand::current(), path) {
        return response;
    }
    if !path.is_empty()
        && let Some(file) = Dashboard::get(path)
    {
        return respond(path, file, asked);
    }
    let last = path.rsplit('/').next().unwrap_or("");
    if last.contains('.') {
        return StatusCode::NOT_FOUND.into_response();
    }
    match Dashboard::get("index.html") {
        Some(mut index) => {
            // The tag names the built file, so each variant of the page has its own.
            let mut variant = String::new();
            let mut html = String::from_utf8_lossy(&index.data).into_owned();
            if state.live.base() == Lang::Pt {
                html = html.replacen(PERSIAN_TAG, PORTUGUESE_TAG, 1);
                variant.push_str("-pt");
            }
            // A site that lists its dashboard languages says so on the page (checked at load).
            if let Some(list) = &state.config.dashboard_languages {
                let joined = list.join(",");
                html = html.replacen("<html ", &format!("<html data-languages=\"{joined}\" "), 1);
                variant.push_str(&format!("-l{}", joined.replace(',', "")));
            }
            if !variant.is_empty() {
                index.data = html.into_bytes().into();
            }
            respond_as("index.html", index, asked, &variant)
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The icons and the manifest of a brand other than the one built in; the
/// dashboard's own files are never sent in its place.
fn branded(brand: &Brand, path: &str) -> Option<Response> {
    if brand.is_built_in() {
        return None;
    }
    let (mime, bytes) = if path == "brand.css" {
        ("text/css", brand.css()?.into_bytes())
    } else if path == "manifest.webmanifest" {
        ("application/manifest+json", manifest(brand).into_bytes())
    } else if ICONS.contains(&path) {
        match brand.icon(path) {
            Some(bytes) if path.ends_with(".svg") => ("image/svg+xml", bytes.to_vec()),
            Some(bytes) => ("image/png", bytes.to_vec()),
            None if path == "favicon.svg" => ("image/svg+xml", brand.letter_icon().into_bytes()),
            None => return Some(StatusCode::NOT_FOUND.into_response()),
        }
    } else {
        return None;
    };
    Some(
        (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "no-cache"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                // A picture only, however it is opened.
                (
                    header::CONTENT_SECURITY_POLICY,
                    "default-src 'none'; style-src 'unsafe-inline'; sandbox",
                ),
            ],
            bytes,
        )
            .into_response(),
    )
}

/// The built dashboard's manifest with this brand's name and icons.
fn manifest(brand: &Brand) -> String {
    let mut icons = vec![];
    for (name, sizes, purpose) in [
        ("icons/icon-192.png", "192x192", "any"),
        ("icons/icon-512.png", "512x512", "any"),
        ("icons/icon-512.png", "512x512", "maskable"),
    ] {
        if brand.icon(name).is_some() {
            icons.push(json!({"src": format!("/admin/{name}"), "sizes": sizes,
                              "type": "image/png", "purpose": purpose}));
        }
    }
    if icons.is_empty() {
        icons.push(json!({"src": "/admin/favicon.svg", "sizes": "any",
                          "type": "image/svg+xml", "purpose": "any"}));
    }
    let name = brand.local_name("fa");
    let mut manifest = json!({
        "name": "پنل مدیریت", "lang": "fa", "dir": "rtl",
        "id": "/admin/", "start_url": "/admin/", "scope": "/admin/",
        "display": "standalone", "theme_color": brand.primary(),
        "background_color": "#fff8ed", "icons": icons,
    });
    if !name.is_empty() {
        manifest["name"] = json!(name);
        manifest["short_name"] = json!(name);
    }
    manifest.to_string()
}

/// Hashed build output never changes under its name, so a browser keeps it.
/// Everything else (`index.html`, the fonts) is asked for again by its tag, so
/// a new release shows at the next load and an unchanged file is not sent
/// twice. None of it is private: it is the same for every site.
fn respond(name: &str, file: EmbeddedFile, asked: &HeaderMap) -> Response {
    respond_as(name, file, asked, "")
}

fn respond_as(name: &str, file: EmbeddedFile, asked: &HeaderMap, variant: &str) -> Response {
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    let hash = file.metadata.sha256_hash();
    let tag = format!(
        "\"{}{variant}\"",
        hash[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let fresh = asked
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| none_match(v, &tag));
    let mut res = if fresh {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        (StatusCode::OK, file.data.into_owned()).into_response()
    };
    let h = res.headers_mut();
    let keep = if name.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(keep));
    if let Ok(v) = HeaderValue::from_str(&tag) {
        h.insert(header::ETAG, v);
    }
    if let Ok(v) = HeaderValue::from_str(mime.as_ref()) {
        h.insert(header::CONTENT_TYPE, v);
    }
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("frame-ancestors 'none'"),
    );
    res
}
