//! A site recipe (`karb pack apply --recipe`): two recipes for one industry
//! with another look, direction and language give two sites whose home page
//! differs in the theme and the reading direction; one recipe applied to two
//! fresh sites gives the same site twice.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use assert_cmd::Command;
use axum::{Router, body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use karb_core::{
    config::Config,
    module::{Capabilities, Module},
};
use karb_server::{
    app::{AppState, build_app_with},
    recipe::Recipe,
};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::path::Path;
use tower::ServiceExt;

fn dental() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental");
    dir.to_string_lossy().into_owned()
}

fn calm() -> Value {
    json!({
        "recipe": 1, "pack": dental(), "direction": "calm",
        "theme": {"look": "minimal"},
        "business": {"business_name": "دندان‌پزشکی نمونه", "city": "شیراز", "phone": "071-1234567"}
    })
}

fn warm_english() -> Value {
    json!({
        "recipe": 1, "pack": dental(), "direction": "warm",
        "theme": {"look": "bento", "primary": "#7A1F3D"},
        "languages": {"base": "en", "enabled": []},
        "business": {"business_name": "Sample Dental", "city": "Shiraz", "phone": "071-1234567"}
    })
}

async fn site() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    (app, state, dir)
}

/// A fresh site with the recipe applied: its home page and its theme.
async fn built(recipe: &Value) -> (String, Value) {
    let (app, state, _dir) = site().await;
    let recipe = Recipe::from_json(&recipe.to_string()).unwrap();
    recipe.apply(&state, false).await.unwrap();
    let res = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let (theme, _) = state.settings.get("theme").await.unwrap();
    (String::from_utf8(bytes.to_vec()).unwrap(), theme)
}

/// The opening `<html ...>` tag.
fn html_tag(page: &str) -> &str {
    let at = page.find("<html").expect("an html tag");
    &page[at..at + page[at..].find('>').unwrap()]
}

#[tokio::test]
async fn two_recipes_for_one_industry_give_two_different_sites() {
    let (a, theme_a) = built(&calm()).await;
    let (b, theme_b) = built(&warm_english()).await;

    // The theme each recipe asked for landed: the direction's, then the recipe's own keys.
    assert_eq!(theme_a["look"], "minimal");
    assert_eq!(theme_a["primary"], "#2B5F8A", "the calm direction's colour");
    assert_eq!(theme_a["type_pair"], "estedad");
    assert_eq!(theme_b["look"], "bento");
    assert_eq!(theme_b["primary"], "#7A1F3D", "the recipe's own colour");
    assert_eq!(theme_b["accent"], "#2F7F79", "the warm direction's accent");
    assert_eq!(theme_b["type_pair"], "lalezar-vazirmatn");

    // The rendered home page shows it: look, reading direction, language.
    let (tag_a, tag_b) = (html_tag(&a), html_tag(&b));
    assert!(tag_a.contains(r#"data-look="minimal""#), "{tag_a}");
    assert!(tag_b.contains(r#"data-look="bento""#), "{tag_b}");
    assert!(
        tag_a.contains(r#"lang="fa""#) && tag_a.contains(r#"dir="rtl""#),
        "{tag_a}"
    );
    assert!(
        tag_b.contains(r#"lang="en""#) && tag_b.contains(r#"dir="ltr""#),
        "{tag_b}"
    );

    // Each carries its own business, and neither the other's.
    assert!(a.contains("دندان‌پزشکی نمونه") && !a.contains("Sample Dental"));
    assert!(b.contains("Sample Dental") && !b.contains("دندان‌پزشکی نمونه"));
    assert_ne!(a, b);
}

#[tokio::test]
async fn one_recipe_gives_the_same_site_twice() {
    let (first, theme_first) = built(&calm()).await;
    let (second, theme_second) = built(&calm()).await;
    assert_eq!(theme_first, theme_second);
    // A pack's pictures are stored per site under a new id each time; every
    // other byte of the page is the same.
    assert_eq!(
        without_media_ids(&first),
        without_media_ids(&second),
        "the same home page"
    );
    assert_ne!(without_media_ids(&first), "");
}

/// The page with each `/media/<id>` address cut down to `/media/`.
fn without_media_ids(page: &str) -> String {
    let mut out = String::new();
    let mut rest = page;
    while let Some(at) = rest.find("/media/") {
        let (head, tail) = rest.split_at(at + "/media/".len());
        out.push_str(head);
        let id = tail
            .find(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
            .unwrap_or(tail.len());
        rest = &tail[id..];
    }
    out + rest
}

#[tokio::test]
async fn applying_a_recipe_again_adds_nothing() {
    let (_app, state, _dir) = site().await;
    let recipe = Recipe::from_json(&calm().to_string()).unwrap();
    recipe.apply(&state, false).await.unwrap();
    let again = recipe.apply(&state, false).await.unwrap();
    let added: Vec<String> = again
        .iter()
        .map(ToString::to_string)
        .filter(|line| line.starts_with('+'))
        .collect();
    assert!(added.is_empty(), "a second apply added: {added:?}");
}

#[test]
fn the_cli_takes_a_recipe_and_refuses_a_bad_one_before_opening_the_site() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("site.toml");
    std::fs::write(
        &config,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.path().join("data")
        ),
    )
    .unwrap();
    let karb = |file: &Path, dry: bool| {
        let mut c = Command::cargo_bin("karb").unwrap();
        c.args(["pack", "apply", "--config"]).arg(&config);
        c.arg("--recipe").arg(file);
        if dry {
            c.arg("--dry-run");
        }
        c.output().unwrap()
    };

    let bad = dir.path().join("bad.json");
    let mut wrong = calm();
    wrong["theme"]["look"] = json!("no-such-look");
    std::fs::write(&bad, wrong.to_string()).unwrap();
    let out = karb(&bad, false);
    assert!(!out.status.success());
    assert!(!dir.path().join("data").exists(), "no site was opened");

    let good = dir.path().join("good.json");
    std::fs::write(&good, calm().to_string()).unwrap();
    let out = karb(&good, true);
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.starts_with("direction calm\n"), "{stdout}");
    assert!(stdout.contains("+ page home"), "{stdout}");

    // `--recipe` stands in place of `--pack`, never beside it.
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--pack", "professional", "--config"])
        .arg(&config)
        .arg("--recipe")
        .arg(&good)
        .output()
        .unwrap();
    assert!(!out.status.success());
}

/// `--recipe` with `--demo` adds the named pack's sample data; without it
/// the same recipe adds none.
#[test]
fn a_recipe_with_the_demo_flag_adds_the_packs_sample_data() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("site.toml");
    std::fs::write(
        &config,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.path().join("data")
        ),
    )
    .unwrap();
    let recipe = dir.path().join("recipe.json");
    std::fs::write(&recipe, r#"{"recipe": 1, "pack": "professional"}"#).unwrap();
    let apply = |demo: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_karb"))
            .args(["pack", "apply", "--dry-run", "--config"])
            .arg(&config)
            .arg("--recipe")
            .arg(&recipe)
            .args(demo)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(!apply(&[]).contains("+ demo "));
    assert!(apply(&["--demo"]).contains("+ demo "));
}

/// `--recipe --demo` marks the site a sample, as `--pack --demo` does;
/// without the flag or on a dry run there is no mark.
#[test]
fn a_recipe_with_the_demo_flag_marks_the_site_a_sample() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let config = dir.path().join("site.toml");
    std::fs::write(
        &config,
        format!("data_dir = {data:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n"),
    )
    .unwrap();
    let recipe = dir.path().join("recipe.json");
    std::fs::write(&recipe, r#"{"recipe": 1, "pack": "professional"}"#).unwrap();
    let apply = |flags: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_karb"))
            .args(["pack", "apply", "--config"])
            .arg(&config)
            .arg("--recipe")
            .arg(&recipe)
            .args(flags)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    apply(&["--demo", "--dry-run"]);
    assert!(!data.join("sample-site").exists());
    apply(&[]);
    assert!(!data.join("sample-site").exists());
    apply(&["--demo"]);
    assert!(data.join("sample-site").exists());
}
