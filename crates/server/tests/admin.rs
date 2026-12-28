use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::config::Config;
use karb_server::app::build_app;
use tower::ServiceExt;

async fn setup() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, _state) = build_app(config).await.unwrap();
    (app, dir)
}

async fn get(app: &Router, uri: &str) -> Response<Body> {
    app.clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn text(res: Response<Body>) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

#[tokio::test]
async fn admin_root_serves_rtl_shell() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    assert_eq!(res.headers()["x-frame-options"], "DENY");
    assert_eq!(
        res.headers()["content-security-policy"],
        "frame-ancestors 'none'"
    );
    assert!(text(res).await.contains("dir=\"rtl\""));
}

#[tokio::test]
async fn admin_spa_route_falls_back_to_index() {
    let (app, _d) = setup().await;
    let index = text(get(&app, "/admin/").await).await;
    let res = get(&app, "/admin/settings/site").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(text(res).await, index);
}

#[tokio::test]
async fn admin_without_slash_redirects() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin").await;
    assert_eq!(res.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(res.headers()[header::LOCATION], "/admin/");
}

#[tokio::test]
async fn admin_serves_font_with_mime() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/fonts/Vazirmatn.woff2").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "font/woff2");
}

#[tokio::test]
async fn admin_missing_asset_is_404_not_index() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/_app/does-not-exist.js").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn admin_serves_manifest_and_icons_with_types() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/manifest.webmanifest").await;
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(ct.contains("json"), "manifest content type {ct}");
    let manifest: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(manifest["start_url"], "/admin/");
    assert_eq!(manifest["scope"], "/admin/");
    for icon in manifest["icons"].as_array().unwrap() {
        let src = icon["src"].as_str().unwrap();
        let res = get(&app, src).await;
        assert_eq!(res.status(), StatusCode::OK, "{src}");
        assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png", "{src}");
    }
    let res = get(&app, "/admin/favicon.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/svg+xml");
    let res = get(&app, "/admin/icons/icon-192.png").await;
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png");
    let res = get(&app, "/admin/icons/x.png").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let shell = text(get(&app, "/admin/").await).await;
    assert!(
        shell.contains("rel=\"manifest\""),
        "shell links the manifest"
    );
}

/// A second visit does not fetch the dashboard again.
#[tokio::test]
async fn a_browser_keeps_what_cannot_change_and_asks_for_the_rest() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/").await;
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-cache");
    let shell = text(res).await;
    let start = shell.find("/admin/_app/immutable/").expect("a built file");
    let hashed = &shell[start..start + shell[start..].find('"').unwrap()];
    let res = get(&app, hashed).await;
    assert_eq!(res.status(), StatusCode::OK, "{hashed}");
    assert_eq!(
        res.headers()[header::CACHE_CONTROL],
        "public, max-age=31536000, immutable"
    );

    let font = "/admin/fonts/Vazirmatn.woff2";
    let res = get(&app, font).await;
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-cache");
    let tag = res.headers()[header::ETAG].clone();
    let ask = |tag: &str| {
        Request::get(font)
            .header(header::IF_NONE_MATCH, tag)
            .body(Body::empty())
            .unwrap()
    };
    let res = app
        .clone()
        .oneshot(ask(tag.to_str().unwrap()))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(res.headers()[header::ETAG], tag);
    assert!(text_len(res).await == 0);
    let res = app.clone().oneshot(ask("\"other\"")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // A file that is not there is never kept.
    let res = get(&app, "/admin/_app/immutable/gone.js").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert!(res.headers().get(header::CACHE_CONTROL).is_none());
}

async fn text_len(res: Response<Body>) -> usize {
    res.into_body().collect().await.unwrap().to_bytes().len()
}

/// The first script the page loads, as `/admin/...`.
async fn first_script(app: &Router) -> String {
    let html = text(get(app, "/admin/").await).await;
    let start = html
        .find("/admin/_app/immutable/entry/start.")
        .expect("a start script");
    html[start..start + html[start..].find('"').unwrap()].to_owned()
}

async fn get_with(app: &Router, uri: &str, accept: Option<&str>) -> Response<Body> {
    let mut req = Request::get(uri);
    if let Some(a) = accept {
        req = req.header(header::ACCEPT_ENCODING, a);
    }
    app.clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

/// The biggest script the page links: a file of a real size, whatever the build.
async fn biggest_script(app: &Router) -> String {
    let html = text(get(app, "/admin/").await).await;
    let mut best = (0, String::new());
    for part in html.split('"') {
        if part.starts_with("/admin/_app/immutable/") && part.ends_with(".js") {
            let n = get_with(app, part, None)
                .await
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .len();
            if n > best.0 {
                best = (n, part.to_owned());
            }
        }
    }
    assert!(
        best.0 > 5_000,
        "the page links no script of a real size: {best:?}"
    );
    best.1
}

#[tokio::test]
async fn a_script_is_sent_in_the_best_encoding_the_client_takes() {
    let (app, _d) = setup().await;
    let uri = biggest_script(&app).await;
    let plain = get_with(&app, &uri, None).await;
    assert_eq!(plain.status(), StatusCode::OK);
    assert!(plain.headers().get(header::CONTENT_ENCODING).is_none());
    assert_eq!(plain.headers()[header::VARY], "Accept-Encoding");
    let plain_tag = plain.headers()[header::ETAG].clone();
    let plain_body = plain.into_body().collect().await.unwrap().to_bytes();
    for (accept, coding) in [
        ("br, gzip", "br"),
        ("gzip", "gzip"),
        ("gzip, br;q=0.5", "gzip"),
        ("*", "br"),
        ("br;q=0, gzip", "gzip"),
    ] {
        let res = get_with(&app, &uri, Some(accept)).await;
        assert_eq!(res.status(), StatusCode::OK, "{accept}");
        assert_eq!(res.headers()[header::CONTENT_ENCODING], coding, "{accept}");
        assert_eq!(res.headers()[header::VARY], "Accept-Encoding", "{accept}");
        // The type and the cache rule are the plain file's, and the tag is the copy's own.
        assert!(
            res.headers()[header::CONTENT_TYPE]
                .to_str()
                .unwrap()
                .contains("javascript")
        );
        assert_eq!(
            res.headers()[header::CACHE_CONTROL],
            "public, max-age=31536000, immutable"
        );
        assert_ne!(res.headers()[header::ETAG], plain_tag);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(
            body.len() < plain_body.len() / 2,
            "{accept}: {} against {}",
            body.len(),
            plain_body.len()
        );
        if coding == "gzip" {
            assert_eq!(&body[..2], &[0x1f, 0x8b], "a gzip stream");
        }
    }
    // A client that takes nothing it can use gets the plain file.
    for accept in ["identity", "br;q=0, gzip;q=0", "deflate"] {
        let res = get_with(&app, &uri, Some(accept)).await;
        assert!(
            res.headers().get(header::CONTENT_ENCODING).is_none(),
            "{accept}"
        );
        assert_eq!(
            res.into_body().collect().await.unwrap().to_bytes(),
            plain_body,
            "{accept}"
        );
    }
}

/// A file whose compressed copy would be larger than the file is sent as it is (the start
/// script of the build is a stub of a few dozen bytes: its Brotli copy is bigger).
#[tokio::test]
async fn a_file_that_does_not_shrink_is_sent_plain() {
    let (app, _d) = setup().await;
    let uri = first_script(&app).await;
    let plain = get_with(&app, &uri, None)
        .await
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let res = get_with(&app, &uri, Some("br, gzip")).await;
    let encoded = res.headers().get(header::CONTENT_ENCODING).is_some();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    if plain.len() < 200 {
        assert!(!encoded, "a {} byte file was sent encoded", plain.len());
        assert_eq!(body, plain);
    } else {
        assert!(body.len() < plain.len());
    }
}

#[tokio::test]
async fn the_page_and_the_stored_copies_are_never_sent_compressed_or_by_name() {
    let (app, _d) = setup().await;
    // The page is built per request, with the site's own words in it: never compressed.
    for uri in ["/admin/", "/admin/index.html", "/admin/some/route"] {
        let res = get_with(&app, uri, Some("br, gzip")).await;
        assert!(
            res.headers().get(header::CONTENT_ENCODING).is_none(),
            "{uri}"
        );
        let body = text(res).await;
        assert!(body.contains("<html"), "{uri}");
    }
    // The compressed copies are stored beside the files; they are not files of the site.
    let uri = biggest_script(&app).await;
    for stored in [format!("{uri}.br"), format!("{uri}.gz")] {
        assert_eq!(
            get_with(&app, &stored, Some("br")).await.status(),
            StatusCode::NOT_FOUND,
            "{stored}"
        );
    }
    // An answer of the API is not part of this either.
    let res = get_with(&app, "/v1/health", Some("br, gzip")).await;
    assert!(res.headers().get(header::CONTENT_ENCODING).is_none());
}

#[tokio::test]
async fn an_unchanged_copy_is_not_sent_again() {
    let (app, _d) = setup().await;
    let uri = biggest_script(&app).await;
    let first = get_with(&app, &uri, Some("br")).await;
    let tag = first.headers()[header::ETAG].clone();
    let again = app
        .clone()
        .oneshot(
            Request::get(&uri)
                .header(header::ACCEPT_ENCODING, "br")
                .header(header::IF_NONE_MATCH, tag)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(again.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(again.headers()[header::VARY], "Accept-Encoding");
}
