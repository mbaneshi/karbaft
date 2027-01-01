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

/// The dashboard's own files. The build also leaves a Brotli and a gzip copy of each text file
/// beside it (`precompress` in svelte.config.js). The copies of the page itself are in there too
/// (a few hundred bytes) but are never sent: the page is never sent compressed (see
/// [`encoding_for`]), and no stored copy is served by its own name.
#[derive(RustEmbed)]
#[folder = "../../web/dashboard/build/"]
struct Dashboard;

/// The encodings a file may be sent in, best first, as the extension of its stored copy.
const ENCODINGS: [(&str, &str); 2] = [("br", "br"), ("gzip", "gz")];

/// How much the client wants `coding` (`Accept-Encoding: gzip, br;q=0.8, *;q=0`): the quality it
/// names, or, when not named, the one of a `*`; `None` when it takes it not at all (an explicit
/// zero is a no).
fn wants(asked: &HeaderMap, coding: &str) -> Option<f32> {
    let (mut named, mut star) = (None, None);
    for value in asked.get_all(header::ACCEPT_ENCODING) {
        for token in value.to_str().unwrap_or("").split(',') {
            let mut parts = token.split(';');
            let name = parts.next().unwrap_or("").trim();
            let q = parts
                .find_map(|p| p.trim().strip_prefix("q="))
                .and_then(|q| q.trim().parse::<f32>().ok())
                .unwrap_or(1.0);
            if name.eq_ignore_ascii_case(coding) {
                named = Some(q);
            } else if name == "*" {
                star = Some(q);
            }
        }
    }
    named.or(star).filter(|q| *q > 0.0)
}

/// The stored copy to send for `name`, with its `Content-Encoding`, when the file is one that
/// travels compressed. NOT the page (it is built per request and holds the site's own words) and
/// NOT anything that is not a text file of the build; the API is not here at all. Compressing an
/// answer that holds a secret next to something a visitor can influence is a known attack
/// (BREACH), so those need their own decision first.
fn encoding_for(
    name: &str,
    asked: &HeaderMap,
    plain_len: usize,
) -> Option<(&'static str, EmbeddedFile)> {
    if name.ends_with(".html") || name.is_empty() {
        return None;
    }
    // What the client takes, the one it wants most first; Brotli, listed first, wins a tie.
    let mut wanted: Vec<(f32, &str, &str)> = ENCODINGS
        .iter()
        .filter_map(|(coding, ext)| wants(asked, coding).map(|q| (q, *coding, *ext)))
        .collect();
    wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
    // A copy that is not smaller than the file (a tiny script) is not worth sending.
    wanted.into_iter().find_map(|(_, coding, ext)| {
        let copy = Dashboard::get(&format!("{name}.{ext}"))?;
        (copy.data.len() < plain_len).then_some((coding, copy))
    })
}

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
    // The stored compressed copies are never served by their own name.
    if path.ends_with(".br") || path.ends_with(".gz") {
        return StatusCode::NOT_FOUND.into_response();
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
        "background_color": Brand::PAGE, "icons": icons,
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
    // A file with compressed copies is sent in the best one the client takes, with `Vary` so a
    // cache keeps each apart, and an entity tag of its own per encoding. A client that takes
    // none gets the plain file. Where something in front already compresses (Caddy) it sees
    // `Content-Encoding` and leaves the body as it is.
    let has_copies = !name.ends_with(".html") && Dashboard::get(&format!("{name}.br")).is_some();
    match encoding_for(name, asked, file.data.len()) {
        Some((coding, copy)) => {
            let mut res = respond_as(name, copy, asked, "");
            res.headers_mut()
                .insert(header::CONTENT_ENCODING, HeaderValue::from_static(coding));
            res.headers_mut()
                .append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            res
        }
        None => {
            let mut res = respond_as(name, file, asked, "");
            if has_copies {
                res.headers_mut()
                    .append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            }
            res
        }
    }
}

/// `name` is the plain file's: its type and its cache rule apply when `file` is a stored copy of it.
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
