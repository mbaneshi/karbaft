//! App mounts (ADR 0027): a module's built browser app, served from the
//! `[apps]` directory to signed-in end users only. The module here is a test
//! one with the `cad` module's id and prefix, so these run in every build.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::{Config, EndUsersConfig},
    ctx::Ctx,
    db::DB_FILE,
    module::Module,
    sdk::{AppMount, ModuleBuilder},
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::json;
use std::net::SocketAddr;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

/// Only the site's not-found page says this.
const NOT_FOUND: &str = "صفحه پیدا نشد";

struct Tool;

impl Module for Tool {
    fn manifest(&self) -> &'static str {
        "id = \"cad\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.app_mount(AppMount { prefix: "cad" });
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

struct T {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
    dir: tempfile::TempDir,
}

/// `<tmp>/app` holds the built app; `<tmp>/secret` is beside it, outside.
fn files() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app");
    std::fs::create_dir_all(app.join("assets")).unwrap();
    std::fs::write(app.join("index.html"), "APP").unwrap();
    std::fs::write(app.join("a.js"), "JS").unwrap();
    std::fs::create_dir_all(app.join("_app/immutable")).unwrap();
    std::fs::write(app.join("_app/immutable/h.js"), "HASHED").unwrap();
    std::fs::write(app.join("version.json"), "{}").unwrap();
    std::fs::write(app.join("assets/b.css"), "CSS").unwrap();
    std::fs::write(app.join(".env"), "SECRET").unwrap();
    std::fs::write(dir.path().join("secret"), "SECRET").unwrap();
    dir
}

async fn setup_with(
    dir: tempfile::TempDir,
    apps: Option<PathBuf>,
    end_users: Option<EndUsersConfig>,
) -> T {
    setup_config(dir, apps, end_users, |_, _| {}).await
}

async fn setup_config(
    dir: tempfile::TempDir,
    apps: Option<PathBuf>,
    end_users: Option<EndUsersConfig>,
    edit: fn(&mut Config, &Path),
) -> T {
    let mut config = Config {
        end_users,
        apps: apps.map(|p| ("cad".to_owned(), p)).into_iter().collect(),
        ..Config::minimal(dir.path().join("data"))
    };
    edit(&mut config, dir.path());
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Tool)];
    let sms = Arc::new(Sms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    T {
        app,
        state,
        sms,
        dir,
    }
}

async fn setup() -> T {
    let dir = files();
    let app = dir.path().join("app");
    setup_with(dir, Some(app), Some(EndUsersConfig::default())).await
}

/// A password made at run time: no secret is written into a test.
fn fresh_password() -> String {
    format!("pw-{:016x}", rand::random::<u64>())
}

struct Res {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Res {
    fn header(&self, name: header::HeaderName) -> &str {
        self.headers.get(name).map_or("", |v| v.to_str().unwrap())
    }
}

async fn send(t: &T, method: &str, uri: &str, cookie: Option<&str>, form: &str) -> Res {
    let peer: SocketAddr = "10.0.0.1:40000".parse().unwrap();
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .extension(ConnectInfo(peer));
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    if method == "POST" {
        b = b.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
    }
    let req = b.body(Body::from(form.to_owned())).unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

async fn get(t: &T, uri: &str, cookie: Option<&str>) -> Res {
    send(t, "GET", uri, cookie, "").await
}

async fn get_if_none_match(t: &T, uri: &str, cookie: Option<&str>, tag: &str) -> Res {
    let peer: SocketAddr = "10.0.0.1:40000".parse().unwrap();
    let mut b = Request::builder()
        .uri(uri)
        .header(header::IF_NONE_MATCH, tag)
        .extension(ConnectInfo(peer));
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let res = t
        .app
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

/// Signs a member in through `/u/...`; returns the `karb_member=...` pair.
async fn sign_in(t: &T) -> String {
    let r = send(t, "POST", "/u/sign-in", None, "phone=09121234567").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let text = t.sms.0.lock().unwrap().last().expect("an sms").clone();
    let code: String = text.chars().filter(char::is_ascii_digit).collect();
    let form = format!("phone=09121234567&code={code}&next=%2Fcad%2F");
    let r = send(t, "POST", "/u/verify", None, &form).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.header(header::LOCATION), "/cad/");
    let c = r.header(header::SET_COOKIE).split(';').next().unwrap();
    c.to_owned()
}

fn assert_site_not_found(r: &Res, uri: &str) {
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}: {}", r.body);
    assert!(r.body.contains(NOT_FOUND), "{uri}: {}", r.body);
}

#[tokio::test]
async fn signed_out_is_sent_to_sign_in() {
    let t = setup().await;
    for (uri, next) in [
        ("/cad/", "%2Fcad%2F"),
        ("/cad/a.js", "%2Fcad%2Fa.js"),
        ("/cad/deep/link?x=1", "%2Fcad%2Fdeep%2Flink%3Fx%3D1"),
        ("/cad/nope.js", "%2Fcad%2Fnope.js"),
    ] {
        for cookie in [None, Some("karb_member=forged")] {
            let r = get(&t, uri, cookie).await;
            assert_eq!(r.status, StatusCode::SEE_OTHER, "{uri}");
            assert_eq!(
                r.header(header::LOCATION),
                format!("/u/sign-in?next={next}"),
                "{uri}"
            );
            assert!(!r.body.contains("APP") && !r.body.contains("JS"), "{uri}");
        }
    }
}

#[tokio::test]
async fn bare_prefix_redirects() {
    let t = setup().await;
    for (uri, to) in [("/cad", "/cad/"), ("/cad?x=1", "/cad/?x=1")] {
        let r = get(&t, uri, None).await;
        assert_eq!(r.status, StatusCode::PERMANENT_REDIRECT, "{uri}");
        assert_eq!(r.header(header::LOCATION), to, "{uri}");
    }
}

#[tokio::test]
async fn member_gets_files_and_spa_fallback() {
    let t = setup().await;
    let c = sign_in(&t).await;
    for (uri, body, kind) in [
        ("/cad/", "APP", "text/html"),
        ("/cad/index.html", "APP", "text/html"),
        ("/cad/a.js", "JS", "javascript"),
        ("/cad/assets/b.css", "CSS", "text/css"),
        ("/cad/deep/link", "APP", "text/html"),
        ("/cad/deep/link/", "APP", "text/html"),
        ("/cad/assets", "APP", "text/html"),
    ] {
        let r = get(&t, uri, Some(&c)).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
        assert_eq!(r.body, body, "{uri}");
        assert!(r.header(header::CONTENT_TYPE).contains(kind), "{uri}");
        assert_eq!(r.header(header::X_CONTENT_TYPE_OPTIONS), "nosniff");
        assert_eq!(
            r.header(header::CONTENT_SECURITY_POLICY),
            "frame-ancestors 'none'"
        );
        assert_eq!(r.header(header::CACHE_CONTROL), "private, no-cache");
    }
    for uri in ["/cad/nope.js", "/cad/deep/nope.css"] {
        assert_site_not_found(&get(&t, uri, Some(&c)).await, uri);
    }
}

#[tokio::test]
async fn traversal_is_refused() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let app = t.dir.path().join("app");
    let secret = t.dir.path().join("secret");
    symlink(&secret, app.join("leak.txt")).unwrap();
    symlink(&secret, app.join("leak")).unwrap();
    symlink(t.dir.path(), app.join("up")).unwrap();
    // A sibling whose name starts with the root's name.
    std::fs::create_dir(t.dir.path().join("app-old")).unwrap();
    std::fs::write(t.dir.path().join("app-old/x"), "SECRET").unwrap();
    symlink(t.dir.path().join("app-old/x"), app.join("sibling")).unwrap();
    let absolute = secret.to_str().unwrap().replace('/', "%2F");
    let absolute = format!("/cad/{absolute}");
    for uri in [
        "/cad/..%2Fsecret",
        "/cad/..%2F..%2Fsecret",
        "/cad/%2e%2e/secret",
        "/cad/%2E%2E%2Fsecret",
        "/cad/../secret",
        "/cad/assets/..%2F..%2Fsecret",
        "/cad/assets/%2e%2e/a.js",
        "/cad/.%2Fa.js",
        "/cad//a.js",
        "/cad/..%5Csecret",
        "/cad/a.js%00",
        "/cad/%ff",
        "/cad/.env",
        "/cad/leak.txt",
        "/cad/leak",
        "/cad/up/secret",
        "/cad/sibling",
        absolute.as_str(),
    ] {
        let r = get(&t, uri, Some(&c)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}: {}", r.body);
        assert!(!r.body.contains("SECRET"), "{uri}");
    }
}

#[tokio::test]
async fn an_index_linked_out_of_the_directory_is_not_served() {
    let dir = files();
    let app = dir.path().join("app");
    std::fs::remove_file(app.join("index.html")).unwrap();
    symlink(dir.path().join("secret"), app.join("index.html")).unwrap();
    let t = setup_with(dir, Some(app), Some(EndUsersConfig::default())).await;
    let c = sign_in(&t).await;
    for uri in ["/cad/", "/cad/deep/link", "/cad/index.html"] {
        assert_site_not_found(&get(&t, uri, Some(&c)).await, uri);
    }
}

/// A deploy may swap the configured directory's symlink under a running site.
#[tokio::test]
async fn the_configured_directory_may_be_a_symlink() {
    let dir = files();
    let link = dir.path().join("current");
    symlink(dir.path().join("app"), &link).unwrap();
    let t = setup_with(dir, Some(link), Some(EndUsersConfig::default())).await;
    let c = sign_in(&t).await;
    assert_eq!(get(&t, "/cad/a.js", Some(&c)).await.body, "JS");
}

#[tokio::test]
async fn absent_without_config_or_sign_in_or_dir() {
    let on = || Some(EndUsersConfig::default());
    type Apps = fn(&Path) -> Option<PathBuf>;
    let cases: [(&str, Apps, Option<EndUsersConfig>); 4] = [
        ("no [apps]", |_| None, on()),
        ("no [end_users]", |d| Some(d.join("app")), None),
        ("missing dir", |d| Some(d.join("nope")), on()),
        ("a file, not a dir", |d| Some(d.join("secret")), on()),
    ];
    for (case, apps, end_users) in cases {
        let dir = files();
        let apps = apps(dir.path());
        let signs_in = end_users.is_some();
        let t = setup_with(dir, apps, end_users).await;
        let cookie = if signs_in {
            Some(sign_in(&t).await)
        } else {
            None
        };
        for uri in ["/cad", "/cad/", "/cad/a.js", "/cad/deep/link"] {
            for c in [None, cookie.as_deref()] {
                assert_site_not_found(&get(&t, uri, c).await, &format!("{case} {uri}"));
            }
        }
    }
}

#[tokio::test]
async fn disabled_module_is_not_found() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let admin = create_user(&t.state.pool, "admin", &fresh_password(), "admin")
        .await
        .unwrap();
    t.state
        .commands
        .run(
            &Ctx::system(admin),
            "modules.set_enabled",
            json!({"module": "cad", "enabled": false}),
        )
        .await
        .unwrap();
    for uri in ["/cad", "/cad/", "/cad/a.js"] {
        assert_site_not_found(&get(&t, uri, Some(&c)).await, uri);
    }
}

/// The database and blobs live in the data directory: a mount that would
/// reach them serves nothing.
#[tokio::test]
async fn a_directory_that_holds_the_data_is_refused() {
    type Apps = fn(&Path) -> PathBuf;
    let cases: [(&str, Apps); 6] = [
        ("the data dir", |d| d.join("data")),
        ("its parent", |d| d.to_path_buf()),
        ("the root", |_| PathBuf::from("/")),
        ("a symlink to it", |d| {
            symlink(d.join("data"), d.join("link")).unwrap();
            d.join("link")
        }),
        ("the storage dir", |d| d.join("data/storage")),
        ("inside the storage dir", |d| {
            let dir = d.join("data/storage/objects");
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }),
    ];
    for (case, apps) in cases {
        let dir = files();
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        let apps = apps(dir.path());
        let t = setup_with(dir, Some(apps), Some(EndUsersConfig::default())).await;
        let c = sign_in(&t).await;
        assert!(t.dir.path().join("data").join(DB_FILE).is_file());
        let db = format!("/cad/{DB_FILE}");
        for uri in ["/cad", "/cad/", db.as_str(), "/cad/storage/signing.key"] {
            assert_site_not_found(&get(&t, uri, Some(&c)).await, &format!("{case} {uri}"));
        }
    }
}

/// On a filesystem that ignores case, another spelling is the same directory.
#[tokio::test]
async fn another_spelling_of_the_data_dir_is_refused() {
    let dir = files();
    std::fs::create_dir_all(dir.path().join("data")).unwrap();
    let other = dir.path().join("DATA");
    if !other.is_dir() {
        return;
    }
    let t = setup_with(dir, Some(other), Some(EndUsersConfig::default())).await;
    let c = sign_in(&t).await;
    assert_site_not_found(&get(&t, &format!("/cad/{DB_FILE}"), Some(&c)).await, "DATA");
}

#[tokio::test]
async fn a_directory_inside_the_data_dir_is_served() {
    let dir = files();
    let app = dir.path().join("data/apps/cad");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("a.js"), "JS").unwrap();
    let t = setup_with(dir, Some(app), Some(EndUsersConfig::default())).await;
    let c = sign_in(&t).await;
    assert_eq!(get(&t, "/cad/a.js", Some(&c)).await.body, "JS");
}

#[tokio::test]
async fn a_symlink_swapped_to_the_data_dir_is_refused() {
    let dir = files();
    let link = dir.path().join("current");
    symlink(dir.path().join("app"), &link).unwrap();
    let t = setup_with(dir, Some(link.clone()), Some(EndUsersConfig::default())).await;
    let c = sign_in(&t).await;
    assert_eq!(get(&t, "/cad/a.js", Some(&c)).await.body, "JS");
    std::fs::remove_file(&link).unwrap();
    symlink(t.dir.path().join("data"), &link).unwrap();
    for uri in ["/cad/", &format!("/cad/{DB_FILE}")] {
        assert_site_not_found(&get(&t, uri, Some(&c)).await, uri);
    }
}

/// `[storage] local_dir` may be anywhere; the mount may not overlap it.
#[tokio::test]
async fn a_directory_that_holds_the_local_storage_is_refused() {
    let dir = files();
    let app = dir.path().join("app");
    let t = setup_config(dir, Some(app), Some(EndUsersConfig::default()), |c, d| {
        c.storage.local_dir = Some(d.join("app/blobs"));
    })
    .await;
    let c = sign_in(&t).await;
    for uri in ["/cad/", "/cad/a.js", "/cad/blobs/signing.key"] {
        assert_site_not_found(&get(&t, uri, Some(&c)).await, uri);
    }
}

#[tokio::test]
async fn files_carry_a_strong_etag_and_length() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let r = get(&t, "/cad/a.js", Some(&c)).await;
    assert_eq!(r.status, StatusCode::OK);
    let tag = r.header(header::ETAG);
    assert!(tag.starts_with('"') && tag.ends_with('"'), "{tag}");
    assert_eq!(r.header(header::CONTENT_LENGTH), "2");
    assert_eq!(r.body, "JS");
    // Stable across requests, different between files.
    assert_eq!(
        get(&t, "/cad/a.js", Some(&c)).await.header(header::ETAG),
        tag
    );
    let other = get(&t, "/cad/assets/b.css", Some(&c)).await;
    assert_ne!(other.header(header::ETAG), tag);
}

#[tokio::test]
async fn a_matching_if_none_match_is_a_304_without_a_body() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let tag = get(&t, "/cad/a.js", Some(&c))
        .await
        .header(header::ETAG)
        .to_owned();
    for header_value in [
        tag.clone(),
        format!("\"zzz\", {tag}"),
        format!("W/{tag}"),
        "*".into(),
    ] {
        let r = get_if_none_match(&t, "/cad/a.js", Some(&c), &header_value).await;
        assert_eq!(r.status, StatusCode::NOT_MODIFIED, "{header_value}");
        assert_eq!(r.body, "");
        assert_eq!(r.header(header::ETAG), tag);
        assert_eq!(r.header(header::CACHE_CONTROL), "private, no-cache");
        assert_eq!(r.header(header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    }
    let r = get_if_none_match(&t, "/cad/a.js", Some(&c), "\"other\"").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, "JS");
}

#[tokio::test]
async fn a_changed_file_is_sent_again() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let path = t.dir.path().join("app/a.js");
    let tag = get(&t, "/cad/a.js", Some(&c))
        .await
        .header(header::ETAG)
        .to_owned();
    // Same size, new modification time.
    std::fs::write(&path, "J2").unwrap();
    let f = std::fs::File::options().write(true).open(&path).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5))
        .unwrap();
    let r = get_if_none_match(&t, "/cad/a.js", Some(&c), &tag).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, "J2");
    assert_ne!(r.header(header::ETAG), tag);
    // Different size.
    let tag = r.header(header::ETAG).to_owned();
    std::fs::write(&path, "LONGER").unwrap();
    let r = get_if_none_match(&t, "/cad/a.js", Some(&c), &tag).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, "LONGER");
}

#[tokio::test]
async fn hashed_assets_are_immutable_for_the_member_only() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let r = get(&t, "/cad/_app/immutable/h.js", Some(&c)).await;
    assert_eq!(r.body, "HASHED");
    assert_eq!(
        r.header(header::CACHE_CONTROL),
        "private, max-age=31536000, immutable"
    );
    for uri in [
        "/cad/",
        "/cad/index.html",
        "/cad/version.json",
        "/cad/deep/link",
    ] {
        let r = get(&t, uri, Some(&c)).await;
        assert_eq!(
            r.header(header::CACHE_CONTROL),
            "private, no-cache",
            "{uri}"
        );
    }
}

#[tokio::test]
async fn a_matching_etag_does_not_open_the_gate() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let tag = get(&t, "/cad/a.js", Some(&c))
        .await
        .header(header::ETAG)
        .to_owned();
    for cookie in [None, Some("karb_member=forged")] {
        let r = get_if_none_match(&t, "/cad/a.js", cookie, &tag).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER);
        assert_eq!(r.header(header::ETAG), "");
        let r = get_if_none_match(&t, "/cad/a.js", cookie, "*").await;
        assert_eq!(r.status, StatusCode::SEE_OTHER);
    }
}

#[tokio::test]
async fn a_large_file_streams_whole() {
    let t = setup().await;
    let c = sign_in(&t).await;
    let big = "x".repeat(300_000);
    std::fs::write(t.dir.path().join("app/big.js"), &big).unwrap();
    let r = get(&t, "/cad/big.js", Some(&c)).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.header(header::CONTENT_LENGTH), "300000");
    assert_eq!(r.body.len(), 300_000);
}
