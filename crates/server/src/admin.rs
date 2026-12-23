//! The dashboard SPA, embedded in the binary and served under `/admin/`.

use crate::app::AppState;
use crate::app_mounts::none_match;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use karb_core::text::Lang;
use rust_embed::{EmbeddedFile, RustEmbed};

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
/// gets it: the dashboard starts in English until a person chooses.
const PERSIAN_TAG: &str = r#"<html lang="fa" dir="rtl">"#;
const ENGLISH_TAG: &str = r#"<html lang="en" dir="ltr" data-default-lang="en">"#;

fn serve(path: &str, asked: &HeaderMap, state: &AppState) -> Response {
    let path = path.trim_start_matches('/');
    if path.split('/').any(|seg| seg == "..") {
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
            // The tag names the built file, so the English page has its own.
            let mut variant = "";
            if state.live.base() == Lang::Pt {
                let html = String::from_utf8_lossy(&index.data);
                index.data = html
                    .replacen(PERSIAN_TAG, ENGLISH_TAG, 1)
                    .into_bytes()
                    .into();
                variant = "-en";
            }
            respond_as("index.html", index, asked, variant)
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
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
