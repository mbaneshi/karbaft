//! While the public sample's forms are closed, every form that posts says so
//! above its button. Needs the default build.
#![cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]

use assert_cmd::Command;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    sample_site::{close_forms, closed_forms},
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;

const FA: &str = "این سایت نمونه است؛ فرم‌ها بسته‌اند و چیزی ثبت نمی‌شود.";
const AR: &str = "هذا موقع تجريبي؛ النماذج مغلقة ولا يُسجَّل أي شيء.";
const EN: &str = "This is a sample site; the forms are closed and nothing is recorded.";

fn element(text: &str) -> String {
    format!(
        "<p class=\"note muted sample-closed\" role=\"note\" style=\"grid-column:1/-1;margin:0\">{text}</p>"
    )
}

fn folder(pack: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let toml = format!(
        "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n\n[end_users]\n",
        dir.path().join("data")
    );
    std::fs::write(dir.path().join("site.toml"), toml).unwrap();
    if pack {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/showcase");
        Command::cargo_bin("karb")
            .unwrap()
            .args(["pack", "apply", "--demo", "--config"])
            .arg(dir.path().join("site.toml"))
            .arg("--pack")
            .arg(pack)
            .assert()
            .success();
    }
    dir
}

/// Sign-in shows its form only where a code can be sent.
struct Sms;

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
        Ok("m".into())
    }
}

async fn start(dir: &Path) -> (Router, AppState) {
    let config = Config::load(&dir.join("site.toml")).unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    build_app_with(
        config,
        modules,
        Capabilities::default().with_sms(Arc::new(Sms)),
    )
    .await
    .unwrap()
}

async fn get(app: &Router, uri: &str) -> String {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{uri}");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn value(body: &str, name: &str) -> String {
    let at = body
        .split(&format!("name=\"{name}\" value=\""))
        .nth(1)
        .unwrap_or_else(|| panic!("no {name}"));
    at.split('"').next().unwrap().to_owned()
}

/// The address of the booking step that has the form that posts.
async fn booking_uri(app: &Router) -> String {
    let s = value(&get(app, "/nobat").await, "s");
    let p = value(&get(app, &format!("/nobat?s={s}")).await, "p");
    let days = get(app, &format!("/nobat?s={s}&p={p}")).await;
    for d in days.split("name=\"d\" value=\"").skip(1) {
        let d = d.split('"').next().unwrap();
        let uri = format!("/nobat?s={s}&p={p}&d={d}");
        if get(app, &uri).await.contains("name=\"token\"") {
            return uri;
        }
    }
    panic!("no free slot");
}

/// The page without what differs on every request (the booking's signed
/// times).
fn steady(body: &str) -> String {
    let mut out = String::new();
    for (i, part) in body.split("value=\"").enumerate() {
        if i == 0 {
            out += part;
            continue;
        }
        let (v, rest) = part.split_once('"').unwrap();
        out += "value=\"";
        if v.len() < 16 {
            out += v;
        }
        out += "\"";
        out += rest;
    }
    out
}

/// Contact, booking, product order and sign-in: nothing with the switch off,
/// and with it on the line directly above the button and nothing else.
#[tokio::test]
async fn each_form_says_it_only_while_closed() {
    let dir = folder(true);
    let (app, state) = start(dir.path()).await;
    let forms = [
        ("/contact".to_owned(), "<button type=\"submit\""),
        (booking_uri(&app).await, "<div class=\"buttons\">"),
        (
            "/products/bowl-turquoise".to_owned(),
            "<button type=\"submit\"",
        ),
        ("/u/sign-in".to_owned(), "<button type=\"submit\""),
    ];
    let mut off = vec![];
    for (uri, _) in &forms {
        let page = get(&app, uri).await;
        assert!(!page.contains("sample-closed"), "{uri}");
        off.push(steady(&page));
    }
    assert!(close_forms(&state).await.unwrap());
    let line = element(FA);
    for ((uri, next), off) in forms.iter().zip(&off) {
        let on = steady(&get(&app, uri).await);
        assert_eq!(on.matches(&line).count(), 1, "{uri}: {on}");
        assert!(on.contains(&format!("{line}{next}")), "{uri}: {on}");
        assert_eq!(&on.replace(&line, ""), off, "{uri}");
    }
    // A search sends with GET and works as before.
    assert!(!get(&app, "/licenses").await.contains("sample-closed"));
}

async fn second_language(lang: &str, line: &str) {
    let dir = folder(false);
    let (app, state) = start(dir.path()).await;
    let ctx = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let run = async |command: &str, input: Value| {
        let done = state.commands.run(&ctx, command, input).await;
        done.unwrap_or_else(|e| panic!("{command}: {e:?}"));
    };
    let on = json!({"group": "languages", "version": 0,
        "value": {"base": "fa", "enabled": [lang]}});
    run("settings.update", on).await;
    let site = json!({"group": "site", "version": 0, "value": {"name": "نمونه", "tagline": "",
        "primary_color": "#16235A", "show_tagline": true}});
    run("settings.update", site).await;
    let page = json!({"data": {"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "f1", "type": "form", "props": {"target": "lead"}}]}]}}});
    run("page.create", page).await;
    let home: String = sqlx::query_scalar("SELECT id FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    for (type_, id, fields) in [
        ("settings", "site", json!({"name": "Sample"})),
        ("settings", "chrome", json!({})),
        ("page", home.as_str(), json!({"title": "Home"})),
    ] {
        let input = json!({"target_type": type_, "target_id": id, "lang": lang,
            "fields": fields, "published": true});
        run("translation.set", input).await;
    }
    assert!(close_forms(&state).await.unwrap());
    let page = get(&app, &format!("/{lang}")).await;
    assert!(page.contains(&element(line)), "{page}");
    assert!(get(&app, "/").await.contains(&element(FA)));
}

#[tokio::test]
async fn arabic_and_english_pages_say_it_in_their_language() {
    second_language("ar", AR).await;
    second_language("en", EN).await;
}

fn templates(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            templates(&path, out);
        } else if path.extension().is_some_and(|x| x == "html") {
            out.push(path);
        }
    }
}

/// A new form that posts, in any theme or module, must have a button the line
/// can sit above.
#[test]
fn every_form_template_that_posts_gets_the_line() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![];
    templates(&root.join("themes"), &mut files);
    for m in std::fs::read_dir(root.join("crates/modules")).unwrap() {
        let dir = m.unwrap().path().join("templates");
        if dir.is_dir() {
            templates(&dir, &mut files);
        }
    }
    let mut forms = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let posts = text.matches("method=\"post\"").count();
        let marked = closed_forms(&text, "X");
        let line = element("X");
        let above = [
            "<button",
            "<div class=\"buttons\">",
            "<input type=\"submit\"",
        ]
        .iter()
        .map(|next| marked.matches(&format!("{line}{next}")).count())
        .sum::<usize>();
        assert_eq!(above, posts, "{}", file.display());
        forms += posts;
    }
    assert!(forms >= 10, "{forms} forms found");
}
