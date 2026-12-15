//! `karb pack apply --vars` (#201, RFC §10): the root job runner hands a
//! site's business name and city to the pack as data, never through a shell.
//! `{{business_name}}` and `{{city}}` are filled in one pass: a value is
//! never expanded again, so text that looks like a placeholder or a shell
//! substitution lands exactly as it was given.

use assert_cmd::Command;
use karb_core::{config::Config, module::Capabilities, site::SiteModule};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
use std::path::{Path, PathBuf};

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        Capabilities::default(),
    )
    .await
    .unwrap();
    (state, dir)
}

/// A directory pack whose home page and post use both placeholders.
fn vars_pack() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let pack = serde_json::json!({
        "id": "v", "version": 1,
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": [{"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "{{business_name}}", "subtitle": "در {{city}}، کنار شما"}}]}
        ]}}],
        "posts": [{"slug": "hello", "title": "سلام از {{business_name}}", "published": true, "published_at": null, "body": "{{business_name}} در {{city}} آغاز به کار کرد."}]
    });
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    dir
}

fn vars_file(dir: &Path, text: &str) -> PathBuf {
    let path = dir.join("site.vars");
    std::fs::write(&path, text).unwrap();
    path
}

async fn row(state: &AppState, table: &str, slug: &str) -> serde_json::Value {
    let data: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT data FROM {table} WHERE json_extract(data, '$.slug') = ?"
    )))
    .bind(slug)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    serde_json::from_str(&data).unwrap()
}

fn hero(page: &serde_json::Value) -> &serde_json::Value {
    &page["doc"]["sections"][0]["blocks"][0]["props"]
}

#[tokio::test]
async fn vars_fill_placeholders() {
    let (state, _d) = site().await;
    let dir = vars_pack();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let f = vars_file(dir.path(), "business_name=کلینیک تابان\ncity=شیراز\n");
    let vars = PackVars::from_file(&f).unwrap();
    pack::apply(&state, &p, &vars, false).await.unwrap();

    let home = row(&state, "site_page", "home").await;
    assert_eq!(hero(&home)["title"], "کلینیک تابان");
    assert_eq!(hero(&home)["subtitle"], "در شیراز، کنار شما");
    let post = row(&state, "site_post", "hello").await;
    assert_eq!(post["title"], "سلام از کلینیک تابان");
    assert_eq!(post["body"], "کلینیک تابان در شیراز آغاز به کار کرد.");
}

#[tokio::test]
async fn missing_vars_fill_with_nothing() {
    let (state, _d) = site().await;
    let dir = vars_pack();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let f = vars_file(dir.path(), "business_name=تابان\n");
    let vars = PackVars::from_file(&f).unwrap();
    assert_eq!(vars.city, None);
    pack::apply(&state, &p, &vars, false).await.unwrap();
    let home = row(&state, "site_page", "home").await;
    assert_eq!(hero(&home)["subtitle"], "در ، کنار شما");
    let post = row(&state, "site_post", "hello").await;
    assert!(!post.to_string().contains("{{"), "{post}");
}

#[tokio::test]
async fn vars_text_is_data() {
    let (state, _d) = site().await;
    let dir = vars_pack();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let name = r#"کلینیک 'تابان' "نو" `id` $(rm -rf x) ${HOME} {{city}} \n"#;
    let f = vars_file(
        dir.path(),
        &format!("business_name={name}\ncity={{{{business_name}}}}\n"),
    );
    let vars = PackVars::from_file(&f).unwrap();
    assert_eq!(vars.business_name.as_deref(), Some(name));
    pack::apply(&state, &p, &vars, false).await.unwrap();

    let home = row(&state, "site_page", "home").await;
    assert_eq!(
        hero(&home)["title"],
        name,
        "verbatim, `{{{{city}}}}` not expanded"
    );
    assert_eq!(hero(&home)["subtitle"], "در {{business_name}}، کنار شما");
}

#[test]
fn unknown_key_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    for text in [
        "business_name=a\nphone=0912\n",
        "business_name=a\nbusiness_name=b\n",
        "no equals sign\n",
        "city=شیراز\u{7}\n",
        "city=a\rb\n",
    ] {
        let f = vars_file(dir.path(), text);
        assert!(PackVars::from_file(&f).is_err(), "{text:?} was accepted");
    }
    let f = vars_file(dir.path(), "business_name=a=b\ncity=\n");
    let ok = PackVars::from_file(&f).unwrap();
    assert_eq!(ok.business_name.as_deref(), Some("a=b"));
}

#[test]
fn over_100_chars_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    // 100 Persian letters (200 bytes) are fine: the limit counts characters.
    let f = vars_file(dir.path(), &format!("business_name={}\n", "ب".repeat(100)));
    assert!(PackVars::from_file(&f).is_ok());
    let f = vars_file(dir.path(), &format!("business_name={}\n", "ب".repeat(101)));
    assert!(PackVars::from_file(&f).is_err());
    let f = vars_file(dir.path(), &format!("city={}\n", "x".repeat(101)));
    assert!(PackVars::from_file(&f).is_err());
}

fn write_config(dir: &Path) -> PathBuf {
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.join("data")
        ),
    )
    .unwrap();
    path
}

#[test]
fn dry_run_shows_filled_text() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let dir = vars_pack();
    let f = vars_file(tmp.path(), "business_name=کلینیک تابان\ncity=شیراز\n");
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .arg("--pack")
        .arg(dir.path())
        .arg("--vars")
        .arg(&f)
        .arg("--dry-run")
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("+ page home"), "{stdout}");
    assert!(stdout.contains("در شیراز، کنار شما"), "{stdout}");
    assert!(stdout.contains("سلام از کلینیک تابان"), "{stdout}");
    assert!(!stdout.contains("{{"), "{stdout}");
}

#[test]
fn a_bad_vars_file_fails_before_writing() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let dir = vars_pack();
    let f = vars_file(tmp.path(), "phone=0912\n");
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .arg("--pack")
        .arg(dir.path())
        .arg("--vars")
        .arg(&f)
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("phone"), "{stderr}");
    // Refused before the site was opened: not even a database was made.
    assert!(!tmp.path().join("data").exists());
}

/// G8 (runbook of #282): the built-in starter pack names the business and its
/// city when they are given, and reads as before when they are not.
#[test]
fn professional_pack_names_the_business() {
    let pro = pack::by_name("professional").unwrap();
    let vars = PackVars {
        business_name: Some("دفتر فنی تابان".into()),
        city: Some("شیراز".into()),
    };
    let filled = serde_json::to_string(&pack::fill(&pro, &vars).unwrap()).unwrap();
    assert!(!filled.contains("{{"), "{filled}");
    assert!(
        filled.contains(r#""title":"دفتر فنی تابان""#),
        "hero: {filled}"
    );
    assert!(
        filled.contains("پرونده‌های ملکی شیراز"),
        "subtitle: {filled}"
    );
    assert!(
        filled.contains("## درباره دفتر فنی تابان"),
        "about: {filled}"
    );
    assert!(
        filled.contains("به وب‌سایت دفتر فنی تابان خوش آمدید"),
        "post: {filled}"
    );

    let plain = serde_json::to_string(&pack::fill(&pro, &PackVars::default()).unwrap()).unwrap();
    assert!(!plain.contains("{{"), "{plain}");
    assert!(
        plain.contains(r#""title":"دفتر خدمات مهندسی""#),
        "hero: {plain}"
    );
    assert!(plain.contains("## درباره ما"), "about: {plain}");
    assert!(plain.contains("در شهر شما"), "about: {plain}");
    assert!(plain.contains("به وب‌سایت دفتر خوش آمدید"), "post: {plain}");
}

/// #336: a demo (vars from the job runner) shows the business name in the
/// header from the start, even from a pack without its own `site`; a plain
/// apply, or a blank name, leaves the site name for the owner.
#[tokio::test]
async fn a_demo_is_named_after_the_business() {
    use karb_core::settings::site::SiteSettings;
    let dir = vars_pack();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    assert!(p.site.is_none(), "the test pack has no `site` of its own");

    let (state, _d) = site().await;
    let vars = PackVars {
        business_name: Some("  کلینیک تابان ".into()),
        city: Some("شیراز".into()),
    };
    let preview = pack::apply(&state, &p, &vars, true).await.unwrap();
    assert!(
        preview.iter().any(|c| c.to_string() == "+ site site"),
        "{preview:?}"
    );
    pack::apply(&state, &p, &vars, false).await.unwrap();
    let s: SiteSettings = state.settings.get_typed().await.unwrap();
    assert_eq!(s.name, "کلینیک تابان");
    assert_eq!(s.tagline, SiteSettings::default().tagline);
    // Written by the pack, so the checklist shows it as a sample (#365).
    let kind: String = sqlx::query_scalar(
        "SELECT actor_kind FROM event_log WHERE entity_type = 'settings' AND entity_id = 'site'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(kind, "system");

    for vars in [
        PackVars::default(),
        PackVars {
            business_name: Some("   ".into()),
            city: None,
        },
    ] {
        // Without the pages, whose titles need the name.
        let mut bare = p.clone();
        bare.pages.clear();
        bare.posts.clear();
        let (state, _d) = site().await;
        pack::apply(&state, &bare, &vars, false).await.unwrap();
        let (_, version) = state.settings.get("site").await.unwrap();
        assert_eq!(version, 0, "{vars:?}: the name stays the owner's to set");
    }

    // A pack with its own `site` keeps it (its name may use the var itself).
    let (state, _d) = site().await;
    let mut own = p.clone();
    own.site = Some(SiteSettings {
        name: "{{business_name|دفتر}} و همکاران".into(),
        ..SiteSettings::default()
    });
    pack::apply(&state, &own, &vars, false).await.unwrap();
    let s: SiteSettings = state.settings.get_typed().await.unwrap();
    assert_eq!(s.name, "  کلینیک تابان  و همکاران");
}
