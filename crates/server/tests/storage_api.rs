//! #90 over HTTP with the local adapter: uploads through signed part URLs,
//! downloads with safe headers, share links, media variants, end-user
//! scoping through the subject seam, and the server-side small-file path.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header, request::Parts},
};
use futures_util::StreamExt;
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{CapabilityError, SmsProvider},
    config::{Config, EndUsersConfig},
    ctx::Ctx,
    module::{Capabilities, Module},
    sdk::{AppMount, ModuleBuilder},
    site::SiteModule,
    storage::StorageConfig,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::storage::{MemberLimits, SubjectResolver};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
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

/// A password made at run time: no secret is written into a test.
fn fresh_password() -> String {
    format!("pw-{:016x}", rand::random::<u64>())
}

/// [`login`] as `owner`, with the password it was created with.
async fn login_as(app: &Router, password: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": password}).to_string(),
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

#[async_trait]
impl SubjectResolver for HeaderSubject {
    async fn subject(&self, parts: &Parts) -> Option<String> {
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

// ---- signed-in members (`[end_users]` and a configured app mount) ---------

/// A module with an app mount; the server knows it by no name of its own.
struct Tool;

impl Module for Tool {
    fn manifest(&self) -> &'static str {
        "id = \"tool\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.app_mount(AppMount { prefix: "tool" });
    }
}

#[derive(Default)]
struct Sms(Mutex<Vec<String>>);

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _to: &str, text: &str) -> Result<String, CapabilityError> {
        self.0.lock().unwrap().push(text.to_owned());
        Ok("m".to_owned())
    }
}

struct Site {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
    dir: tempfile::TempDir,
}

/// A site with [`Tool`] compiled in, its app directory inside the data one.
async fn member_site(apps: &[&str]) -> Site {
    site_with(vec![Box::new(SiteModule), Box::new(Tool)], apps, |d| {
        d.join("app")
    })
    .await
}

async fn site_with(
    modules: Vec<Box<dyn Module>>,
    apps: &[&str],
    app_dir: fn(&std::path::Path) -> std::path::PathBuf,
) -> Site {
    site_with_storage(modules, apps, app_dir, StorageConfig::default()).await
}

async fn site_with_storage(
    modules: Vec<Box<dyn Module>>,
    apps: &[&str],
    app_dir: fn(&std::path::Path) -> std::path::PathBuf,
    storage: StorageConfig,
) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        storage,
        end_users: Some(EndUsersConfig::default()),
        apps: apps
            .iter()
            .map(|a| ((*a).to_owned(), app_dir(dir.path())))
            .collect(),
        ..Config::minimal(dir.path())
    };
    let sms = Arc::new(Sms::default());
    let (app, state) = build_app_with(
        config,
        modules,
        Capabilities::default().with_sms(sms.clone()),
    )
    .await
    .unwrap();
    Site {
        app,
        state,
        sms,
        dir,
    }
}

async fn post_form(app: &Router, uri: &str, form: String) -> axum::response::Response {
    let peer: SocketAddr = "10.0.0.1:40000".parse().unwrap();
    app.clone()
        .oneshot(
            Request::post(uri)
                .extension(ConnectInfo(peer))
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(form))
                .unwrap(),
        )
        .await
        .unwrap()
}

/// A real sign-in by SMS code; returns the `karb_member=...` cookie pair.
async fn sign_in(site: &Site, phone: &str) -> String {
    let r = post_form(&site.app, "/u/sign-in", format!("phone={phone}")).await;
    assert_eq!(r.status(), StatusCode::OK);
    let code: String = site
        .sms
        .0
        .lock()
        .unwrap()
        .last()
        .expect("an sms")
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    let r = post_form(&site.app, "/u/verify", format!("phone={phone}&code={code}")).await;
    assert_eq!(r.status(), StatusCode::SEE_OTHER);
    r.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

const ALICE: &str = "09121234567";
const BOB: &str = "09351112233";

async fn put(app: &Router, cookie: &str, query: &str, body: &[u8]) -> Resp {
    send(
        app,
        "POST",
        &format!("/v1/storage/small?{query}"),
        &[("cookie", cookie), ("content-type", "text/plain")],
        body.to_vec(),
    )
    .await
}

async fn put_ok(app: &Router, cookie: &str, name: &str, body: &[u8]) -> String {
    let r = put(app, cookie, &format!("filename={name}"), body).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    r.json()["id"].as_str().unwrap().to_owned()
}

async fn get(app: &Router, cookie: &str, uri: &str) -> Resp {
    api(app, "GET", uri, &[("cookie", cookie)], None).await
}

async fn ids(app: &Router, auth: &[(&str, &str)]) -> Vec<String> {
    let r = api(app, "GET", "/v1/storage/files", auth, None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    r.json()["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap().to_owned())
        .collect()
}

async fn png() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(64, 32, image::Rgb([1, 2, 3]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

#[tokio::test]
async fn member_uploads_lists_downloads_deletes_own_file() {
    let site = member_site(&["tool"]).await;
    let app = &site.app;
    let alice = sign_in(&site, ALICE).await;
    let auth = [("cookie", alice.as_str())];
    // A subject in the query is ignored.
    let r = put(app, &alice, "filename=part.step&subject=site", b"abc").await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let subject = get(app, &alice, "/u/me").await.json()["subject_id"].clone();
    assert_eq!(r.json()["subject_id"], subject);
    let id = r.json()["id"].as_str().unwrap().to_owned();
    assert_eq!(ids(app, &auth).await, std::slice::from_ref(&id));
    let d = get(app, &alice, &format!("/v1/storage/files/{id}/download")).await;
    let f = send(
        app,
        "GET",
        &local(d.json()["url"].as_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(f.body, b"abc");
    let r = api(
        app,
        "DELETE",
        &format!("/v1/storage/files/{id}"),
        &auth,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert!(ids(app, &auth).await.is_empty());
}

#[tokio::test]
async fn members_cannot_see_each_others_files() {
    let site = member_site(&["tool"]).await;
    let app = &site.app;
    let alice = sign_in(&site, ALICE).await;
    let bob = sign_in(&site, BOB).await;
    let r = send(
        app,
        "POST",
        "/v1/storage/small?filename=a.png",
        &[("cookie", alice.as_str()), ("content-type", "image/png")],
        png().await,
    )
    .await;
    let id = r.json()["id"].as_str().unwrap().to_owned();
    let auth = [("cookie", bob.as_str())];
    assert!(ids(app, &auth).await.is_empty());
    let subject = r.json()["subject_id"].as_str().unwrap().to_owned();
    let q = get(app, &bob, &format!("/v1/storage/quota?subject={subject}")).await;
    assert_ne!(q.json()["subject_id"], json!(subject));
    assert_eq!(q.json()["used_bytes"], 0);
    let listed = get(app, &bob, &format!("/v1/storage/files?subject={subject}")).await;
    assert_eq!(listed.json()["items"], json!([]));
    for (m, u) in [
        ("GET", format!("/v1/storage/files/{id}/download")),
        ("GET", format!("/v1/storage/files/{id}/preview")),
        ("DELETE", format!("/v1/storage/files/{id}")),
    ] {
        let r = api(app, m, &u, &auth, None).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{m} {u}");
    }
    // Alice still has it, and sees its preview.
    let r = get(app, &alice, &format!("/v1/storage/files/{id}/preview")).await;
    assert_eq!(r.status, StatusCode::FOUND);
    // A cross-site write with her cookie is refused.
    let r = api(
        app,
        "DELETE",
        &format!("/v1/storage/files/{id}"),
        &[("cookie", alice.as_str()), ("sec-fetch-site", "cross-site")],
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn member_is_limited() {
    let site = member_site(&["tool"]).await;
    let app = &site.app;
    let alice = sign_in(&site, ALICE).await;
    let auth = [("cookie", alice.as_str())];
    let id = put_ok(app, &alice, "a.txt", b"abc").await;
    let r = put(app, &alice, "filename=a.png&kind=media", &png().await).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let start = json!({"filename": "x", "content_type": "x/y", "size_bytes": 3});
    let files = format!("/v1/storage/files/{id}/shares");
    for (m, u, body) in [
        ("GET", "/v1/storage/files?kind=media".to_owned(), None),
        ("POST", "/v1/storage/uploads".to_owned(), Some(start)),
        (
            "POST",
            format!("/v1/storage/uploads/{id}/complete"),
            Some(json!({"parts": []})),
        ),
        ("DELETE", format!("/v1/storage/uploads/{id}"), None),
        ("GET", files.clone(), None),
        ("POST", files, Some(json!({"expires_in_hours": 1}))),
        ("DELETE", "/v1/storage/shares/any".to_owned(), None),
        (
            "PUT",
            "/v1/storage/quota".to_owned(),
            Some(json!({"subject_id": "x", "max_bytes": 1})),
        ),
    ] {
        let r = api(app, m, &u, &auth, body).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{m} {u}: {}", r.json());
    }
    // The single-file cap of the server-side path still holds.
    let r = put(app, &alice, "filename=big", &vec![0; 10 * MIB + 1]).await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(r.json()["code"], "storage.too_large");
}

#[tokio::test]
async fn member_quota_is_100_mib() {
    let site = member_site(&["tool"]).await;
    let app = &site.app;
    let alice = sign_in(&site, ALICE).await;
    let q = get(app, &alice, "/v1/storage/quota").await.json();
    assert_eq!(q["max_bytes"], 104_857_600);
    // Exactly the quota fits; one byte more does not.
    let chunk = vec![0; 10 * MIB];
    for i in 0..10 {
        put_ok(app, &alice, &format!("f{i}"), &chunk).await;
    }
    let r = put(app, &alice, "filename=more", b"x").await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["code"], "storage.quota_exceeded");
    let q = get(app, &alice, "/v1/storage/quota").await.json();
    assert_eq!(q["used_bytes"], 104_857_600);
    assert_eq!(q["available_bytes"], 0);
}

#[tokio::test]
async fn member_is_shut_out_of_the_rest_of_v1() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    for u in ["/v1/commands", "/v1/end-users", "/v1/auth/me"] {
        for headers in [
            vec![("cookie", alice.as_str())],
            vec![("cookie", alice.as_str()), ("x-karb-as", "member")],
        ] {
            let r = api(&site.app, "GET", u, &headers, None).await;
            assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{u}");
        }
    }
}

#[tokio::test]
async fn as_member_header_beats_dashboard_session() {
    let site = member_site(&["tool"]).await;
    let app = &site.app;
    let password = fresh_password();
    create_user(&site.state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let admin = login_as(app, &password).await;
    let alice = sign_in(&site, ALICE).await;
    let theirs = put_ok(app, &admin, "site.txt", b"site").await;
    let both = format!("{admin}; {alice}");
    let as_member = [("cookie", both.as_str()), ("x-karb-as", "member")];
    let r = send(
        app,
        "POST",
        "/v1/storage/small?filename=mine.txt&subject=site",
        &[as_member[0], as_member[1], ("content-type", "text/plain")],
        b"mine".to_vec(),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    assert_ne!(r.json()["subject_id"], "site");
    let mine = r.json()["id"].as_str().unwrap().to_owned();
    assert_eq!(ids(app, &as_member).await, [mine]);
    let r = api(
        app,
        "GET",
        &format!("/v1/storage/files/{theirs}/download"),
        &as_member,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // Without the header the dashboard session wins.
    assert_eq!(ids(app, &[("cookie", both.as_str())]).await.len(), 2);
    // With it and no member session: nobody.
    let r = api(
        app,
        "GET",
        "/v1/storage/files",
        &[("cookie", admin.as_str()), ("x-karb-as", "member")],
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

async fn assert_no_member_storage(site: &Site, cookie: &str, case: &str) {
    let r = get(&site.app, cookie, "/v1/storage/files").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{case}");
    let r = put(&site.app, cookie, "filename=a", b"a").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{case}");
}

#[tokio::test]
async fn no_apps_no_member_storage() {
    for apps in [&[][..], &["other"][..]] {
        let site = member_site(apps).await;
        let alice = sign_in(&site, ALICE).await;
        assert_no_member_storage(&site, &alice, &format!("{apps:?}")).await;
    }
}

/// A build without the module's feature: `[apps]` alone opens nothing.
#[tokio::test]
async fn an_apps_key_without_a_compiled_mount_opens_nothing() {
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let site = site_with(modules, &["tool", "cad"], |d| d.join("app")).await;
    let alice = sign_in(&site, ALICE).await;
    assert_no_member_storage(&site, &alice, "no mount").await;
}

#[tokio::test]
async fn member_storage_follows_the_module_switch() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let admin = create_user(&site.state.pool, "owner", &fresh_password(), "admin")
        .await
        .unwrap();
    let ctx = Ctx::system(admin);
    for enabled in [false, true] {
        site.state
            .commands
            .run(
                &ctx,
                "modules.set_enabled",
                json!({"module": "tool", "enabled": enabled}),
            )
            .await
            .unwrap();
        if enabled {
            put_ok(&site.app, &alice, "a", b"a").await;
        } else {
            assert_no_member_storage(&site, &alice, "disabled").await;
        }
    }
}

/// A mount that would serve the database or the stored files opens nothing.
#[tokio::test]
async fn a_refused_mount_opens_no_member_storage() {
    for app_dir in [
        (|d| d.to_path_buf()) as fn(&std::path::Path) -> std::path::PathBuf,
        |d| d.parent().unwrap().to_path_buf(),
        |d| d.join("storage"),
    ] {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Tool)];
        let site = site_with(modules, &["tool"], app_dir).await;
        let alice = sign_in(&site, ALICE).await;
        assert_no_member_storage(&site, &alice, "refused mount").await;
    }
}

// ---- one upload body per member --------------------------------------------

/// A request body that sends nothing until the returned sender does, and
/// says whether the server ever asked for it.
fn held_body() -> (
    Body,
    tokio::sync::oneshot::Sender<&'static str>,
    Arc<std::sync::atomic::AtomicBool>,
) {
    let (tx, rx) = tokio::sync::oneshot::channel::<&'static str>();
    let read = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen = read.clone();
    let stream = futures_util::stream::once(async move {
        seen.store(true, std::sync::atomic::Ordering::SeqCst);
        rx.await.map_err(std::io::Error::other)
    });
    (Body::from_stream(stream), tx, read)
}

fn slow_upload(cookie: &str, body: Body) -> Request<Body> {
    Request::post("/v1/storage/small?filename=slow")
        .header(header::COOKIE, cookie)
        .body(body)
        .unwrap()
}

#[tokio::test]
async fn a_member_holds_one_upload_body_at_a_time() {
    use std::sync::atomic::Ordering::SeqCst;
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let bob = sign_in(&site, BOB).await;
    let (body, finish, reading) = held_body();
    let first = tokio::spawn(site.app.clone().oneshot(slow_upload(&alice, body)));
    for _ in 0..5_000 {
        if reading.load(SeqCst) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    }
    assert!(reading.load(SeqCst));
    let (body, _never, read) = held_body();
    let second = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        site.app.clone().oneshot(slow_upload(&alice, body)),
    )
    .await
    .expect("refused without waiting")
    .unwrap();
    assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(!read.load(SeqCst), "the second body was read");
    // Nobody else waits for a slow client.
    for i in 0..20 {
        put_ok(&site.app, &bob, &format!("b{i}"), b"b").await;
    }
    finish.send("abc").unwrap();
    let first = first.await.unwrap().unwrap();
    assert_eq!(first.status(), StatusCode::CREATED);
    put_ok(&site.app, &alice, "after", b"a").await;
}

/// A client that hangs up mid-body must not keep the member's turn.
#[tokio::test]
async fn an_abandoned_body_frees_the_members_turn() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let (body, finish, _) = held_body();
    drop(finish);
    let r = site
        .app
        .clone()
        .oneshot(slow_upload(&alice, body))
        .await
        .unwrap();
    assert!(r.status().is_client_error(), "{}", r.status());
    put_ok(&site.app, &alice, "after", b"a").await;
}

/// A body that trickles: one byte now, then nothing for a long while.
fn trickling_body() -> Body {
    let stream = futures_util::stream::once(async { Ok::<_, std::io::Error>(vec![b'x']) }).chain(
        futures_util::stream::once(async {
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
            Ok(vec![b'y'])
        }),
    );
    Body::from_stream(stream)
}

/// A client that stalls mid-body is cut off with a 408, and its turn is
/// free again at once.
#[tokio::test]
async fn a_stalled_upload_body_times_out_and_frees_the_turn() {
    let site = member_site(&["tool"]).await;
    site.state.files.set_upload_timeouts(
        std::time::Duration::from_millis(100),
        std::time::Duration::from_secs(5),
    );
    let alice = sign_in(&site, ALICE).await;
    let r = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        site.app
            .clone()
            .oneshot(slow_upload(&alice, trickling_body())),
    )
    .await
    .expect("the server gave up on the stalled body")
    .unwrap();
    assert_eq!(r.status(), StatusCode::REQUEST_TIMEOUT);
    let body = r.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["code"], "storage.upload_timeout", "{v}");
    assert_nothing_kept(&site).await;
    put_ok(&site.app, &alice, "after", b"a").await;
}

/// A body that keeps sending, but too slowly to finish, hits the total
/// deadline.
#[tokio::test]
async fn a_dripping_upload_body_hits_the_total_deadline() {
    let site = member_site(&["tool"]).await;
    site.state.files.set_upload_timeouts(
        std::time::Duration::from_secs(5),
        std::time::Duration::from_millis(300),
    );
    let alice = sign_in(&site, ALICE).await;
    let drip = futures_util::stream::unfold(0u8, |n| async move {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        Some((Ok::<_, std::io::Error>(vec![n]), n.wrapping_add(1)))
    });
    let r = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        site.app
            .clone()
            .oneshot(slow_upload(&alice, Body::from_stream(drip))),
    )
    .await
    .expect("the server gave up on the dripping body")
    .unwrap();
    assert_eq!(r.status(), StatusCode::REQUEST_TIMEOUT);
    put_ok(&site.app, &alice, "after", b"a").await;
}

/// A member whose account is gone by the time the bytes are stored.
struct Ghost;

#[async_trait]
impl SubjectResolver for Ghost {
    async fn subject(&self, _parts: &Parts) -> Option<String> {
        Some("gone".to_owned())
    }
    fn limits(&self) -> Option<MemberLimits> {
        Some(MemberLimits {
            quota_bytes: 10,
            max_files: 10,
            uploads_per_hour: 10,
        })
    }
}

#[tokio::test]
async fn an_upload_that_outlives_its_account_is_removed() {
    let site = member_site(&["tool"]).await;
    site.state.files.set_subjects(Arc::new(Ghost));
    let r = put(&site.app, "x=y", "filename=a", b"abc").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let left: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM storage_object WHERE state != 'deleted'")
            .fetch_one(&site.state.pool)
            .await
            .unwrap();
    assert_eq!(left, 0);
}

// ---- hung-up uploads and the bounds on churn ------------------------------

/// The stored objects of the local adapter, part-written ones aside.
fn blobs(dir: &std::path::Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| {
            let p = e.path();
            if p.is_dir() {
                blobs(&p)
            } else {
                let skip = p.extension().is_some_and(|x| x == "tmp" || x == "key");
                usize::from(!skip)
            }
        })
        .sum()
}

async fn count(site: &Site, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&site.state.pool)
        .await
        .unwrap()
}

const LIVE: &str = "SELECT COUNT(*) FROM storage_object WHERE state != 'deleted'";
const READY: &str = "SELECT COUNT(*) FROM storage_object WHERE state = 'ready'";

/// Sends an upload and hangs up as soon as `reached` holds: the request's
/// future is polled by hand and then dropped, as on a client disconnect.
async fn hang_up_when(site: &Site, cookie: &str, reached: impl AsyncFn() -> bool) {
    let req = Request::post("/v1/storage/small?filename=a")
        .header(header::COOKIE, cookie)
        .body(Body::from("abc"))
        .unwrap();
    let mut res = Box::pin(site.app.clone().oneshot(req));
    for _ in 0..5_000 {
        let done =
            std::future::poll_fn(|cx| std::task::Poll::Ready(res.as_mut().poll(cx).is_ready()))
                .await;
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        if reached().await || done {
            return;
        }
    }
    panic!("the upload never got there");
}

/// Waits for background work to leave neither a live row nor a byte.
async fn assert_nothing_kept(site: &Site) {
    let store = site.dir.path().join("storage");
    for _ in 0..500 {
        if count(site, LIVE).await == 0 && blobs(&store) == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!(
        "kept: {} rows, {} blobs",
        count(site, LIVE).await,
        blobs(&store)
    );
}

#[tokio::test]
async fn erasing_after_a_hung_up_upload_leaves_no_bytes() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let store = site.dir.path().join("storage");
    hang_up_when(&site, &alice, async || blobs(&store) > 0).await;
    let r = send(
        &site.app,
        "POST",
        "/u/account/erase",
        &[
            ("cookie", alice.as_str()),
            ("content-type", "application/x-www-form-urlencoded"),
        ],
        b"confirm=yes".to_vec(),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_nothing_kept(&site).await;
}

#[tokio::test]
async fn a_hung_up_upload_for_an_erased_account_is_removed() {
    let site = member_site(&["tool"]).await;
    site.state.files.set_subjects(Arc::new(Ghost));
    hang_up_when(&site, "x=y", async || count(&site, READY).await > 0).await;
    assert_nothing_kept(&site).await;
}

#[tokio::test]
async fn a_member_may_not_store_nothing() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let r = put(&site.app, &alice, "filename=a", b"").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "storage.invalid");
    assert_eq!(count(&site, "SELECT COUNT(*) FROM storage_object").await, 0);
    let q = get(&site.app, &alice, "/v1/storage/quota").await.json();
    assert_eq!(q["max_file_bytes"], 10 * MIB);
    // Staff are as before.
    let password = fresh_password();
    create_user(&site.state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let admin = login_as(&site.app, &password).await;
    let r = put(&site.app, &admin, "filename=a", b"").await;
    assert_eq!(r.status, StatusCode::CREATED);
    let q = get(&site.app, &admin, "/v1/storage/quota").await.json();
    assert_eq!(q["max_file_bytes"], 5 * 1024 * MIB);
}

#[tokio::test]
async fn a_member_keeps_at_most_1000_files_however_they_arrive() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let id = put_ok(&site.app, &alice, "a", b"a").await;
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 998)
         INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                     declared_bytes, size_bytes, state, created_at)
         SELECT 'f' || i, subject_id, 'file', 'o/f' || i, 'a', 'text/plain', 1, 1, 'ready',
                created_at
         FROM n, storage_object WHERE storage_object.id = ?",
    )
    .bind(&id)
    .execute(&site.state.pool)
    .await
    .unwrap();
    // 999 kept; six at once for the last place.
    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..6 {
        let (app, cookie) = (site.app.clone(), alice.clone());
        tasks.spawn(async move {
            let r = put(&app, &cookie, &format!("filename=b{i}"), b"b").await;
            (r.status, r.json()["code"].clone())
        });
    }
    let results = tasks.join_all().await;
    let created = results.iter().filter(|r| r.0 == StatusCode::CREATED);
    assert_eq!(created.count(), 1, "{results:?}");
    for r in results.iter().filter(|r| r.0 != StatusCode::CREATED) {
        assert!(
            *r == (StatusCode::CONFLICT, json!("storage.quota_exceeded"))
                || *r == (StatusCode::TOO_MANY_REQUESTS, json!("rate_limited")),
            "{results:?}"
        );
    }
    assert_eq!(count(&site, LIVE).await, 1000);
}

#[tokio::test]
async fn a_member_uploads_at_most_120_times_an_hour() {
    let site = member_site(&["tool"]).await;
    let alice = sign_in(&site, ALICE).await;
    let bob = sign_in(&site, BOB).await;
    for i in 0..120 {
        put_ok(&site.app, &alice, &format!("f{i}"), b"a").await;
    }
    let r = put(&site.app, &alice, "filename=more", b"a").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.json()["code"], "rate_limited");
    put_ok(&site.app, &bob, "mine", b"b").await;
}

/// A password made at run time, so no fixed credential sits in the test source.
fn runtime_pw() -> String {
    format!(
        "pw-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

/// `next` is present exactly when more rows exist, at every limit, including
/// the 200 cap (the handler asks the store for `limit + 1` rows).
#[tokio::test]
async fn list_next_cursor_is_present_iff_more_rows_exist() {
    let (app, state, cookie, _dir) = setup().await;
    let auth = [("cookie", cookie.as_str())];
    let admin = create_user(&state.pool, "lister", &runtime_pw(), "admin")
        .await
        .unwrap();
    let ctx = Ctx::system(admin);
    for i in 0..201 {
        state
            .files
            .storage
            .put_small(
                &ctx,
                "site",
                karb_core::storage::Kind::File,
                &format!("f{i}.txt"),
                "text/plain",
                b"x".to_vec(),
            )
            .await
            .unwrap();
    }
    // (limit, items returned, next expected)
    for (limit, items, has_next) in [
        (1, 1, true),
        (199, 199, true),
        (200, 200, true),
        (201, 200, true),
        (5000, 200, true),
    ] {
        let r = api(
            &app,
            "GET",
            &format!("/v1/storage/files?limit={limit}"),
            &auth,
            None,
        )
        .await;
        let j = r.json();
        assert_eq!(j["items"].as_array().unwrap().len(), items, "limit={limit}");
        assert_eq!(!j["next"].is_null(), has_next, "limit={limit}");
        if has_next {
            assert_eq!(j["next"], j["items"][items - 1]["id"], "limit={limit}");
        }
    }
    // Walking the pages by cursor reaches every row exactly once.
    let mut seen = 0;
    let mut before = None::<String>;
    loop {
        let r = api(
            &app,
            "GET",
            &match &before {
                Some(b) => format!("/v1/storage/files?limit=200&before={b}"),
                None => "/v1/storage/files?limit=200".to_owned(),
            },
            &auth,
            None,
        )
        .await;
        let j = r.json();
        seen += j["items"].as_array().unwrap().len();
        match j["next"].as_str() {
            Some(n) => before = Some(n.to_owned()),
            None => break,
        }
    }
    assert_eq!(seen, 201);
    // Exactly 200 rows left: no cursor at limit 200.
    let r = api(&app, "GET", "/v1/storage/files?limit=200", &auth, None).await;
    let r = api(
        &app,
        "GET",
        &format!(
            "/v1/storage/files?limit=200&before={}",
            r.json()["items"][0]["id"].as_str().unwrap()
        ),
        &auth,
        None,
    )
    .await;
    let j = r.json();
    assert_eq!(j["items"].as_array().unwrap().len(), 200);
    assert!(j["next"].is_null());
}

// ---- the site-wide storage cap ---------------------------------------------

async fn capped_site(cap: u64) -> Site {
    site_with_storage(
        vec![Box::new(SiteModule), Box::new(Tool)],
        &["tool"],
        |d| d.join("app"),
        StorageConfig {
            site_cap_bytes: cap,
            ..StorageConfig::default()
        },
    )
    .await
}

#[tokio::test]
async fn the_site_cap_refuses_uploads_over_it_and_accepts_just_under() {
    let site = capped_site(100).await;
    let alice = sign_in(&site, ALICE).await;
    let bob = sign_in(&site, BOB).await;
    put_ok(&site.app, &alice, "a", &[b'a'; 60]).await;
    // 60 + 41 > 100, and it is the site's cap, not Bob's quota.
    let r = put(&site.app, &bob, "filename=b", &[b'b'; 41]).await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE, "{}", r.json());
    assert_eq!(r.json()["code"], "storage.site_full");
    assert_eq!(count(&site, LIVE).await, 1);
    // Exactly to the cap is fine.
    put_ok(&site.app, &bob, "b", &[b'b'; 40]).await;
    let r = put(&site.app, &alice, "filename=c", b"c").await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE);
}

#[tokio::test]
async fn deleting_frees_room_under_the_site_cap() {
    let site = capped_site(100).await;
    let alice = sign_in(&site, ALICE).await;
    let id = put_ok(&site.app, &alice, "a", &[b'a'; 100]).await;
    let r = put(&site.app, &alice, "filename=b", b"b").await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE);
    // The cap does not stop reads or deletes.
    let r = get(
        &site.app,
        &alice,
        &format!("/v1/storage/files/{id}/download"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = get(&site.app, &alice, "/v1/storage/files").await;
    assert_eq!(r.status, StatusCode::OK);
    let r = api(
        &site.app,
        "DELETE",
        &format!("/v1/storage/files/{id}"),
        &[("cookie", alice.as_str())],
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    put_ok(&site.app, &alice, "b", &[b'b'; 100]).await;
}

#[tokio::test]
async fn the_site_cap_counts_every_kind_and_the_multipart_path() {
    let png = png().await;
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        storage: StorageConfig {
            site_cap_bytes: png.len() as u64 + 400,
            ..StorageConfig::default()
        },
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, vec![Box::new(SiteModule)], Capabilities::default())
        .await
        .unwrap();
    let pw = runtime_pw();
    create_user(&state.pool, "owner", &pw, "admin")
        .await
        .unwrap();
    let cookie = login_as(&app, &pw).await;
    let auth = [("cookie", cookie.as_str()), ("content-type", "text/plain")];
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=a.png&kind=media",
        &[("cookie", cookie.as_str()), ("content-type", "image/png")],
        png.clone(),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=b",
        &auth,
        vec![b'b'; 401],
    )
    .await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE, "{}", r.json());
    let r = api(
        &app,
        "POST",
        "/v1/storage/uploads",
        &[("cookie", cookie.as_str())],
        Some(json!({"filename": "big", "content_type": "text/plain", "size_bytes": 401})),
    )
    .await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE, "{}", r.json());
    let r = api(
        &app,
        "POST",
        "/v1/storage/uploads",
        &[("cookie", cookie.as_str())],
        Some(json!({"filename": "ok", "content_type": "text/plain", "size_bytes": 400})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
}

// ---- Published files beyond pictures: the public door ----

async fn publish(app: &Router, cookie: &str, name: &str, ct: &str, body: Vec<u8>) -> Resp {
    send(
        app,
        "POST",
        &format!("/v1/storage/small?filename={name}&kind=media"),
        &[("cookie", cookie), ("content-type", ct)],
        body,
    )
    .await
}

#[tokio::test]
async fn a_published_document_is_downloaded_through_its_own_door() {
    let (app, _state, cookie, _dir) = setup().await;
    let pdf = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n".to_vec();
    let r = publish(&app, &cookie, "list.pdf", "application/pdf", pdf.clone()).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let id = r.json()["id"].as_str().unwrap().to_owned();

    // No sign-in: the door answers anyone, with a short-lived address.
    let r = send(&app, "GET", &format!("/media/{id}/file"), &[], vec![]).await;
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
    assert_eq!(v.body, pdf);
    assert_eq!(v.headers["content-type"], "application/pdf");
    assert_eq!(v.headers["x-content-type-options"], "nosniff");
    assert_eq!(
        v.headers["content-security-policy"],
        "default-src 'none'; sandbox"
    );
    let shown = v.headers["content-disposition"].to_str().unwrap();
    assert!(shown.starts_with("attachment;"), "{shown}");
    // The pictures' door does not serve it.
    assert_eq!(
        send(&app, "GET", &format!("/media/{id}"), &[], vec![])
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // A private file of the same type has no door, signed in or not.
    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=private.pdf",
        &[
            ("cookie", cookie.as_str()),
            ("content-type", "application/pdf"),
        ],
        pdf,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let private = r.json()["id"].as_str().unwrap().to_owned();
    for auth in [vec![], vec![("cookie", cookie.as_str())]] {
        let r = send(
            &app,
            "GET",
            &format!("/media/{private}/file"),
            &auth,
            vec![],
        )
        .await;
        assert_eq!(r.status, StatusCode::NOT_FOUND);
    }
    assert_eq!(
        send(&app, "GET", "/media/nope/file", &[], vec![])
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_page_or_a_drawing_is_never_published_and_a_sound_plays_in_place() {
    let (app, _state, cookie, _dir) = setup().await;
    let page = b"<!doctype html><script>alert(1)</script>".to_vec();
    let drawing = br#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>"#.to_vec();
    let located = [
        &[0, 0, 0, 16][..],
        b"ftypisom\0\0\0\0",
        &[0, 0, 0, 28][..],
        b"moov",
        &[0, 0, 0, 20][..],
        b"udta",
        &[0, 0, 0, 12][..],
        b"\xA9xyz+35/",
    ]
    .concat();
    let cases: [(&str, &str, &[u8], &str); 7] = [
        ("x.html", "text/html", &page, "storage.not_public_type"),
        (
            "x.svg",
            "image/svg+xml",
            &drawing,
            "storage.not_public_type",
        ),
        ("x.pdf", "application/pdf", &page, "storage.type_mismatch"),
        (
            "x.pdf",
            "application/pdf",
            &drawing,
            "storage.type_mismatch",
        ),
        ("x.mp4", "video/mp4", &page, "storage.type_mismatch"),
        ("x.mp3", "audio/mpeg", &drawing, "storage.type_mismatch"),
        ("x.mp4", "video/mp4", &located, "storage.has_location"),
    ];
    for (i, (name, ct, body, code)) in cases.into_iter().enumerate() {
        let r = publish(&app, &cookie, name, ct, body.to_vec()).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "case {i}");
        assert_eq!(r.json()["code"], code, "case {i}");
    }

    let sound = [&b"ID3\x04\0\0\0\0\0\0"[..], &[0u8; 64]].concat();
    let r = publish(&app, &cookie, "a.mp3", "audio/mpeg", sound).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.json());
    let id = r.json()["id"].as_str().unwrap().to_owned();
    let r = send(&app, "GET", &format!("/media/{id}/file"), &[], vec![]).await;
    let v = send(
        &app,
        "GET",
        &local(r.headers["location"].to_str().unwrap()),
        &[],
        vec![],
    )
    .await;
    assert_eq!(v.headers["content-type"], "audio/mpeg");
    assert_eq!(v.headers["x-content-type-options"], "nosniff");
    let shown = v.headers["content-disposition"].to_str().unwrap();
    assert!(shown.starts_with("inline;"), "{shown}");
}
