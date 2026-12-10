//! #90 over HTTP with the local adapter: uploads through signed part URLs,
//! downloads with safe headers, share links, media variants, end-user
//! scoping through the subject seam, and the server-side small-file path.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header, request::Parts},
};
use ground_core::{auth::create_user, config::Config, module::Capabilities, site::SiteModule};
use ground_server::app::{AppState, build_app_with};
use ground_server::storage::SubjectResolver;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const MIB: usize = 1024 * 1024;

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

struct Resp {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: Vec<u8>,
) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp {
        status,
        headers,
        body,
    }
}

async fn api(
    app: &Router,
    method: &str,
    uri: &str,
    auth: &[(&str, &str)],
    body: Option<Value>,
) -> Resp {
    let mut h = auth.to_vec();
    let bytes = match &body {
        Some(b) => {
            h.push(("content-type", "application/json"));
            b.to_string().into_bytes()
        }
        None => Vec::new(),
    };
    send(app, method, uri, &h, bytes).await
}

/// The path and query of an absolute URL on this site.
fn local(url: &str) -> String {
    let u = url::Url::parse(url).unwrap();
    format!("{}?{}", u.path(), u.query().unwrap_or(""))
}

async fn setup() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        Capabilities::default(),
    )
    .await
    .unwrap();
    create_user(&state.pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let cookie = login(&app).await;
    (app, state, cookie, dir)
}

/// Uploads `body` through the API as the browser would; returns the file id.
async fn upload(app: &Router, auth: &[(&str, &str)], start: Value, body: &[u8]) -> String {
    let r = api(app, "POST", "/v1/storage/uploads", auth, Some(start)).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let plan = r.json();
    assert_eq!(plan["direct"], false);
    let part_size = plan["part_size"].as_u64().unwrap() as usize;
    let mut parts = Vec::new();
    for (i, (req, chunk)) in plan["parts"]
        .as_array()
        .unwrap()
        .iter()
        .zip(body.chunks(part_size))
        .enumerate()
    {
        // No cookie: the signed URL alone authorises the part.
        let r = send(
            app,
            "PUT",
            &local(req["url"].as_str().unwrap()),
            &[],
            chunk.to_vec(),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK);
        parts.push(json!({"part_number": i + 1, "etag": r.headers["etag"].to_str().unwrap()}));
    }
    let id = plan["file"]["id"].as_str().unwrap().to_owned();
    let r = api(
        app,
        "POST",
        &format!("/v1/storage/uploads/{id}/complete"),
        auth,
        Some(json!({ "parts": parts })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    assert_eq!(r.json()["state"], "ready");
    id
}

#[tokio::test]
async fn upload_download_and_share_over_http() {
    let (app, _state, cookie, _dir) = setup().await;
    let auth = [("cookie", cookie.as_str())];
    let body: Vec<u8> = (0..(17 * MIB)).map(|i| (i % 249) as u8).collect();
    let id = upload(
        &app,
        &auth,
        json!({"filename": "a/../دفترچه.html", "content_type": "text/html", "size_bytes": body.len()}),
        &body,
    )
    .await;

    let list = api(&app, "GET", "/v1/storage/files", &auth, None)
        .await
        .json();
    assert_eq!(list["items"][0]["filename"], "دفترچه.html");
    assert_eq!(list["items"][0]["subject_id"], "site");

    // The owner's download: HTML is served as an inert attachment.
    let d = api(
        &app,
        "GET",
        &format!("/v1/storage/files/{id}/download"),
        &auth,
        None,
    )
    .await;
    let r = send(
        &app,
        "GET",
        &local(d.json()["url"].as_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, body);
    assert_eq!(r.headers["content-type"], "application/octet-stream");
    assert_eq!(r.headers["x-content-type-options"], "nosniff");
    assert!(
        r.headers["content-disposition"]
            .to_str()
            .unwrap()
            .starts_with("attachment;")
    );
    assert!(
        r.headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("sandbox")
    );

    // A tampered or unsigned URL is refused.
    let tampered = local(d.json()["url"].as_str().unwrap()).replace("d=a", "d=i");
    assert_eq!(
        send(&app, "GET", &tampered, &[], vec![]).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(&app, "GET", "/blob/get?k=o/../../etc/passwd", &[], vec![])
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(
            &app,
            "PUT",
            "/blob/part?k=o/x&u=..&n=1&e=9999999999&s=00",
            &[],
            b"x".to_vec()
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );

    // A share link limited to one download.
    let s = api(
        &app,
        "POST",
        &format!("/v1/storage/files/{id}/shares"),
        &auth,
        Some(json!({"expires_in_hours": 24, "max_downloads": 1})),
    )
    .await;
    assert_eq!(s.status, StatusCode::CREATED, "{}", s.json());
    let link = local(s.json()["url"].as_str().unwrap());
    assert!(link.starts_with("/s/"));
    let r = send(&app, "GET", link.trim_end_matches('?'), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::FOUND);
    assert_eq!(r.headers["cache-control"], "no-store");
    let target = local(r.headers["location"].to_str().unwrap());
    assert_eq!(
        send(&app, "GET", &target, &[], vec![]).await.body.len(),
        body.len()
    );
    let again = send(&app, "GET", link.trim_end_matches('?'), &[], vec![]).await;
    assert_eq!(again.status, StatusCode::GONE);
    let shares = api(
        &app,
        "GET",
        &format!("/v1/storage/files/{id}/shares"),
        &auth,
        None,
    )
    .await;
    assert_eq!(shares.json()["items"][0]["downloads"], 1);

    // Delete, then it is gone everywhere.
    let r = api(
        &app,
        "DELETE",
        &format!("/v1/storage/files/{id}"),
        &auth,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = api(
        &app,
        "GET",
        &format!("/v1/storage/files/{id}/download"),
        &auth,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn quota_and_signin_are_enforced() {
    let (app, _state, cookie, _dir) = setup().await;
    let auth = [("cookie", cookie.as_str())];
    // Signed out: nothing.
    let r = api(&app, "GET", "/v1/storage/files", &[], None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = api(
        &app,
        "PUT",
        "/v1/storage/quota",
        &auth,
        Some(json!({"subject_id": "u-9", "max_bytes": 1000})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let start = |size: u64| json!({"subject_id": "u-9", "filename": "x", "content_type": "x/y", "size_bytes": size});
    let r = api(
        &app,
        "POST",
        "/v1/storage/uploads",
        &auth,
        Some(start(1001)),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["code"], "storage.quota_exceeded");
    let r = api(&app, "POST", "/v1/storage/uploads", &auth, Some(start(900))).await;
    assert_eq!(r.status, StatusCode::CREATED);
    let q = api(&app, "GET", "/v1/storage/quota?subject=u-9", &auth, None)
        .await
        .json();
    assert_eq!(q["reserved_bytes"], 900);
    assert_eq!(q["available_bytes"], 100);
    assert_eq!(q["backend"], "local");
    let r = api(
        &app,
        "POST",
        "/v1/storage/uploads",
        &auth,
        Some(
            json!({"subject_id": "../x", "filename": "x", "content_type": "x/y", "size_bytes": 1}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// The test stand-in for the end-user sign-in capability.
struct HeaderSubject;

impl SubjectResolver for HeaderSubject {
    fn subject(&self, parts: &Parts) -> Option<String> {
        parts
            .headers
            .get("x-test-subject")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }
}

#[tokio::test]
async fn end_users_only_reach_their_own_files() {
    let (app, state, _cookie, _dir) = setup().await;
    // Before the sign-in capability is plugged in, nobody is an end user.
    let alice = [("x-test-subject", "alice")];
    assert_eq!(
        api(&app, "GET", "/v1/storage/files", &alice, None)
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    state.files.set_subjects(Arc::new(HeaderSubject));
    let bob = [("x-test-subject", "bob")];
    // A subject_id in the body is ignored: the file is alice's.
    let id = upload(
        &app,
        &alice,
        json!({"subject_id": "bob", "filename": "a.txt", "content_type": "text/plain", "size_bytes": 3}),
        b"abc",
    )
    .await;
    let mine = api(&app, "GET", "/v1/storage/files?subject=bob", &alice, None)
        .await
        .json();
    assert_eq!(mine["items"][0]["subject_id"], "alice");
    assert_eq!(
        api(&app, "GET", "/v1/storage/files", &bob, None)
            .await
            .json()["items"],
        json!([])
    );
    for (m, u) in [
        ("GET", format!("/v1/storage/files/{id}/download")),
        ("DELETE", format!("/v1/storage/files/{id}")),
        ("GET", format!("/v1/storage/files/{id}/shares")),
    ] {
        assert_eq!(
            api(&app, m, &u, &bob, None).await.status,
            StatusCode::NOT_FOUND,
            "{m} {u}"
        );
    }
    // End users never set quotas.
    let r = api(
        &app,
        "PUT",
        "/v1/storage/quota",
        &alice,
        Some(json!({"subject_id": "alice", "max_bytes": 1_000_000_000_000u64})),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = api(
        &app,
        "POST",
        &format!("/v1/storage/files/{id}/shares"),
        &alice,
        Some(json!({"expires_in_hours": 1})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
}

#[tokio::test]
async fn small_files_and_site_media() {
    let (app, _state, cookie, _dir) = setup().await;
    let img = image::RgbImage::from_pixel(900, 400, image::Rgb([1, 2, 3]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=hero.png&kind=media",
        &[("cookie", cookie.as_str()), ("content-type", "image/png")],
        png,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let id = r.json()["id"].as_str().unwrap().to_owned();
    let r = send(&app, "GET", &format!("/media/{id}?w=600"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::FOUND);
    let v = send(
        &app,
        "GET",
        &local(r.headers["location"].to_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(v.status, StatusCode::OK);
    assert_eq!(v.headers["content-type"], "image/webp");
    assert!(
        v.headers["content-disposition"]
            .to_str()
            .unwrap()
            .starts_with("inline;")
    );
    // Too large for the small path (default cap 10 MiB).
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=big.bin",
        &[
            ("cookie", cookie.as_str()),
            ("content-type", "application/octet-stream"),
        ],
        vec![0; 11 * MIB],
    )
    .await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
    // A file that only claims to be an image.
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=x.png&kind=media",
        &[("cookie", cookie.as_str()), ("content-type", "image/png")],
        b"<svg onload=alert(1)>".to_vec(),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Unknown media is a 404.
    assert_eq!(
        send(&app, "GET", "/media/nope", &[], vec![]).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn private_images_get_a_preview_and_stay_private() {
    let (app, _state, cookie, _dir) = setup().await;
    let auth = [("cookie", cookie.as_str())];
    let img = image::RgbImage::from_pixel(800, 400, image::Rgb([9, 9, 9]));
    let mut jpg = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut jpg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    let id = upload(
        &app,
        &auth,
        json!({"filename": "photo.jpg", "content_type": "image/jpeg", "size_bytes": jpg.len()}),
        &jpg,
    )
    .await;
    // The owner's preview: a redirect to a small JPEG, never cached publicly.
    let r = send(
        &app,
        "GET",
        &format!("/v1/storage/files/{id}/preview?w=300"),
        &auth,
        vec![],
    )
    .await;
    assert_eq!(r.status, StatusCode::FOUND);
    assert!(
        r.headers["cache-control"]
            .to_str()
            .unwrap()
            .starts_with("private")
    );
    let v = send(
        &app,
        "GET",
        &local(r.headers["location"].to_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(v.status, StatusCode::OK);
    assert_eq!(v.headers["content-type"], "image/jpeg");
    let small = image::load_from_memory(&v.body).unwrap();
    assert_eq!(small.width(), 320);
    // Signed out: no preview. And a private image is still not site media.
    let r = send(
        &app,
        "GET",
        &format!("/v1/storage/files/{id}/preview"),
        &[],
        vec![],
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = send(&app, "GET", &format!("/media/{id}?w=300"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // A file that is not an image has no preview.
    let doc = upload(
        &app,
        &auth,
        json!({"filename": "a.pdf", "content_type": "application/pdf", "size_bytes": 9}),
        b"%PDF-1.4\n",
    )
    .await;
    let r = send(
        &app,
        "GET",
        &format!("/v1/storage/files/{doc}/preview"),
        &auth,
        vec![],
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn photos_as_site_media_are_served_as_jpeg() {
    let (app, _state, cookie, _dir) = setup().await;
    let img = image::RgbImage::from_pixel(700, 300, image::Rgb([200, 100, 50]));
    let mut jpg = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut jpg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=hero.jpg&kind=media",
        &[("cookie", cookie.as_str()), ("content-type", "image/jpeg")],
        jpg,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let id = r.json()["id"].as_str().unwrap().to_owned();
    let r = send(&app, "GET", &format!("/media/{id}?w=600"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::FOUND);
    let v = send(
        &app,
        "GET",
        &local(r.headers["location"].to_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(v.status, StatusCode::OK);
    assert_eq!(v.headers["content-type"], "image/jpeg");
}
