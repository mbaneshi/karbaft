//! A site marked a sample (`karb pack apply --demo`) says so on every public
//! page and asks not to be indexed; no other site changes.

use assert_cmd::Command;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{config::Config, text::Lang};
use karb_server::{app::build_app, sample_site};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

const LINE: &str = "این سایت نمونه است و برای نمایش ساخته شده";
#[cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
const STRIP: &str = "<aside class=\"sample-strip\">";

/// A site's folder: `site.toml` beside `data/`.
struct Site {
    dir: tempfile::TempDir,
}

impl Site {
    fn new() -> Site {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("site.toml"),
            format!(
                "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
                dir.path().join("data")
            ),
        )
        .unwrap();
        Site { dir }
    }

    fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    fn marker(&self) -> PathBuf {
        self.data().join(sample_site::FILE)
    }

    fn apply(&self, pack: &Path, flags: &[&str]) -> std::process::Output {
        Command::cargo_bin("karb")
            .unwrap()
            .args(["pack", "apply", "--config"])
            .arg(self.dir.path().join("site.toml"))
            .arg("--pack")
            .arg(pack)
            .args(flags)
            .output()
            .unwrap()
    }

    /// A server started on the site's folder, as it is now.
    async fn start(&self) -> Router {
        let config = Config::load(&self.dir.path().join("site.toml")).unwrap();
        build_app(config).await.unwrap().0
    }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, HeaderMap, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn packs_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

fn text_of(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn pack_dir(pack: &Value, demo: Option<&Value>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    if let Some(demo) = demo {
        std::fs::write(dir.path().join("demo.json"), demo.to_string()).unwrap();
    }
    dir
}

fn small_pack() -> Value {
    json!({
        "id": "small", "version": 1,
        "theme": {"preset": "custom", "primary": "#0F766E", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1},
        "pages": [], "posts": []
    })
}

#[test]
fn only_a_missing_file_means_no_sample() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join(sample_site::FILE);
    assert!(!sample_site::is_sample(dir.path()));
    std::fs::write(&marker, [0xff, 0xfe]).unwrap();
    assert!(sample_site::is_sample(dir.path()));
    std::fs::remove_file(&marker).unwrap();
    std::fs::create_dir(&marker).unwrap();
    assert!(sample_site::is_sample(dir.path()));
    // The folder cannot even be looked into.
    let not_a_folder = dir.path().join("f");
    std::fs::write(&not_a_folder, "").unwrap();
    assert!(sample_site::is_sample(&not_a_folder));
    #[cfg(unix)]
    {
        std::fs::remove_dir(&marker).unwrap();
        std::os::unix::fs::symlink(dir.path().join("gone"), &marker).unwrap();
        assert!(sample_site::is_sample(dir.path()));
    }
}

#[test]
fn the_first_line_is_kept_and_a_failed_write_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let day = |d: &str| d.parse::<chrono::DateTime<chrono::Utc>>().unwrap();
    sample_site::mark(dir.path(), "dental", day("2026-12-22T10:00:00Z")).unwrap();
    sample_site::mark(dir.path(), "other", day("2027-01-01T10:00:00Z")).unwrap();
    let text = std::fs::read_to_string(dir.path().join(sample_site::FILE)).unwrap();
    assert_eq!(text, "2026-12-22 dental\n");
    let err = sample_site::mark(
        &dir.path().join("missing"),
        "dental",
        day("2026-12-22T10:00:00Z"),
    )
    .unwrap_err();
    assert!(err.to_string().contains("no made-up content"), "{err}");
}

#[test]
fn the_line_has_three_languages() {
    let t = |l| karb_server::wording::t(l, "sample_site");
    assert_eq!(t(Lang::Fa), LINE);
    for l in [Lang::Ar, Lang::En] {
        assert!(t(l) != "??" && t(l) != LINE);
    }
}

#[test]
fn the_error_page_says_it_too() {
    let mut r = karb_server::render::Renderer::new(None);
    assert!(!r.render_error().contains(LINE));
    r.mark_sample();
    assert_eq!(r.render_error().matches(LINE).count(), 1);
}

/// Whatever a shipped pack says, without `--demo` there is no marker.
#[test]
fn no_shipped_pack_marks_a_site_without_demo() {
    let mut packs: Vec<PathBuf> = std::fs::read_dir(packs_root())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    packs.push("professional".into());
    assert!(packs.len() >= 10);
    let mut applied = 0;
    for pack in packs {
        let site = Site::new();
        let out = site.apply(&pack, &[]);
        applied += usize::from(out.status.success());
        assert!(!site.marker().exists(), "{}", pack.display());
    }
    // A build without a module refuses the packs that need it.
    if cfg!(all(
        feature = "leads",
        feature = "appointments",
        feature = "shop"
    )) {
        assert!(applied >= 9, "{applied} applied");
    }
}

#[test]
fn demo_marks_the_site_unless_dry_run_or_refused() {
    let plain = pack_dir(&small_pack(), None);
    let site = Site::new();
    let out = site.apply(plain.path(), &["--demo", "--dry-run"]);
    assert!(out.status.success(), "{}", text_of(&out));
    assert!(!site.marker().exists(), "dry run");

    let mut needs = small_pack();
    needs["modules"] = json!(["no-such-module"]);
    let needs = pack_dir(&needs, None);
    assert!(!site.apply(needs.path(), &["--demo"]).status.success());
    assert!(!site.marker().exists(), "refused");

    // No demo rows of its own: the flag alone says it is a sample.
    let out = site.apply(plain.path(), &["--demo"]);
    assert!(out.status.success(), "{}", text_of(&out));
    let first = std::fs::read_to_string(site.marker()).unwrap();
    assert!(first.ends_with(" small\n"), "{first:?}");
    assert!(site.apply(plain.path(), &["--demo"]).status.success());
    assert_eq!(std::fs::read_to_string(site.marker()).unwrap(), first);
}

#[test]
fn a_half_done_demo_apply_is_already_marked() {
    let demo = json!({"seed": [{"type": "faq_item", "key": "bad", "data": {}}]});
    let mut pack = small_pack();
    pack["modules"] = json!(["faq"]);
    let pack = pack_dir(&pack, Some(&demo));
    let site = Site::new();
    assert!(!site.apply(pack.path(), &["--demo"]).status.success());
    assert!(site.marker().exists());
}

/// A file of the marker's name in a pack, an upload or a subfolder is not
/// the marker.
#[tokio::test]
async fn only_the_data_folder_s_own_file_counts() {
    let pack = pack_dir(&small_pack(), None);
    std::fs::write(pack.path().join(sample_site::FILE), "x").unwrap();
    std::fs::create_dir(pack.path().join("media")).unwrap();
    std::fs::write(pack.path().join("media").join(sample_site::FILE), "x").unwrap();
    let site = Site::new();
    assert!(site.apply(pack.path(), &[]).status.success());
    for sub in ["media", "themes/active", "themes/active/static"] {
        let dir = site.data().join(sub);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(sample_site::FILE), "x").unwrap();
    }

    let config = Config::load(&site.dir.path().join("site.toml")).unwrap();
    let (app, state) = build_app(config).await.unwrap();
    let password = format!("pw-{:016x}", rand::random::<u64>());
    karb_core::auth::create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let login = app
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
    let cookie = login.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    let uploaded = app
        .clone()
        .oneshot(
            Request::post("/v1/storage/small?filename=sample-site")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("x"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(uploaded.status().is_success(), "{}", uploaded.status());

    let app = site.start().await;
    let (_, headers, body) = get(&app, "/").await;
    assert!(!body.contains(LINE));
    assert!(!headers.contains_key("x-robots-tag"));
}

#[cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
/// `body` without what a sample site adds.
fn without_additions(body: &str) -> String {
    let mut out = body.to_owned();
    for (from, to) in [
        ("\n<meta name=\"robots\" content=\"noindex\">", ""),
        ("\n<style>\n.sample-strip", "</style>"),
        ("\n<aside class=\"sample-strip\"", "</aside>"),
    ] {
        let at = out.find(from).unwrap_or_else(|| panic!("no {from:?}"));
        let end = if to.is_empty() {
            at + from.len()
        } else {
            at + out[at..].find(to).unwrap() + to.len()
        };
        out.replace_range(at..end, "");
    }
    out
}

/// The showcase pack has a public page of every kind (needs the default
/// build).
#[cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn every_public_page_carries_the_line_once_and_is_otherwise_unchanged() {
    const PAGES: [&str; 18] = [
        "/",
        "/contact",
        "/nobat",
        "/products",
        "/products/bowl-turquoise",
        "/blog",
        "/blog/site-tour",
        "/licenses",
        "/licenses/nemooneh-01",
        "/assessment?l=nemooneh-01",
        "/roadmap?l=nemooneh-01&who=person",
        "/articles/site-tour",
        "/privacy",
        "/whats-new",
        "/plans",
        "/b/done/nothing",
        "/nope",
        "/nope/deeper",
    ];
    let site = Site::new();
    let out = site.apply(&packs_root().join("showcase"), &["--demo"]);
    assert!(out.status.success(), "{}", text_of(&out));
    let mark = std::fs::read(site.marker()).unwrap();

    std::fs::remove_file(site.marker()).unwrap();
    let app = site.start().await;
    let mut before = Vec::new();
    for uri in PAGES {
        let (status, headers, body) = get(&app, uri).await;
        assert!(!status.is_server_error(), "{uri}");
        assert!(!body.contains("sample-strip"), "{uri}");
        assert!(
            !headers.contains_key("x-robots-tag") || uri.starts_with("/b/"),
            "{uri}"
        );
        before.push((status, body));
    }
    let (_, _, sitemap) = get(&app, "/sitemap.xml").await;
    assert!(sitemap.contains("<url>"));
    let (feed, _, _) = get(&app, "/rss.xml").await;
    assert_eq!(feed, StatusCode::OK);

    std::fs::write(site.marker(), mark).unwrap();
    let app = site.start().await;
    for (uri, (status, body)) in PAGES.iter().zip(before) {
        let (now, headers, marked) = get(&app, uri).await;
        assert_eq!(now, status, "{uri}");
        assert_eq!(headers["x-robots-tag"], "noindex", "{uri}");
        assert!(marked.contains("<meta name=\"robots\""), "{uri}");
        assert_eq!(marked.matches(STRIP).count(), 1, "{uri}");
        assert_eq!(marked.matches(LINE).count(), 1, "{uri}");
        let strip = marked.find(STRIP).unwrap();
        assert!(
            strip < marked.find("<nav").unwrap(),
            "{uri}: above the header"
        );
        assert_eq!(
            marked.matches("<script").count(),
            body.matches("<script").count()
        );
        assert_eq!(without_additions(&marked), body, "{uri}");
    }
    let (status, _, sitemap) = get(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    assert!(sitemap.contains("<urlset") && !sitemap.contains("<url>"));
    // What a search engine or a feed reader asks for: none offers a page.
    let (feed, headers, _) = get(&app, "/rss.xml").await;
    assert_eq!(feed, StatusCode::NOT_FOUND);
    assert_eq!(headers["x-robots-tag"], "noindex");
    let (_, headers, _) = get(&app, "/robots.txt").await;
    assert_eq!(headers["x-robots-tag"], "noindex");
}
