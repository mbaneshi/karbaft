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
        "business_name=a\nfax=0912\n",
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
    let f = vars_file(tmp.path(), "fax=0912\n");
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
    assert!(stderr.contains("fax"), "{stderr}");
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
        ..Default::default()
    };
    let filled = serde_json::to_string(&pack::fill(&pro, &vars).unwrap()).unwrap();
    assert!(!filled.contains("{{"), "{filled}");
    assert!(
        filled.contains(r#""title":"دفتر فنی تابان""#),
        "hero: {filled}"
    );
    assert!(
        filled.contains("برای کسب‌وکارها و خانواده‌ها در شیراز"),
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
    assert!(plain.contains(r#""title":"دفتر مشاوره""#), "hero: {plain}");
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
        ..Default::default()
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
            ..Default::default()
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

/// Item 3 of the dentist brief: the contact keys. A vars file gives them in
/// the form a person types; the pack gets them in the form a block takes.
#[test]
fn a_vars_file_reads_the_contact_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let f = vars_file(
        tmp.path(),
        "business_name=مطب تابان\ncity=شیراز\nphone=۰۷۱-۳۲۳۴ ۵۶۷۸\nmobile=0917 000 0000\n\
         address=بلوار نمونه، کوچهٔ ۴\nmap_link=https://example.org/m/abc\ninstagram=@taban.clinic\n\
         hours=شنبه تا چهارشنبه ۹ تا ۱۷\ntagline=لبخند سالم\n",
    );
    let v = PackVars::from_file(&f).unwrap();
    assert_eq!(v.phone.as_deref(), Some("071-3234 5678"));
    assert_eq!(v.mobile.as_deref(), Some("0917 000 0000"));
    assert_eq!(v.address.as_deref(), Some("بلوار نمونه، کوچهٔ ۴"));
    assert_eq!(v.map_link.as_deref(), Some("https://example.org/m/abc"));
    assert_eq!(
        v.instagram.as_deref(),
        Some("https://instagram.com/taban.clinic")
    );
    assert_eq!(v.hours.as_deref(), Some("شنبه تا چهارشنبه ۹ تا ۱۷"));
    assert_eq!(v.tagline.as_deref(), Some("لبخند سالم"));
    // The page's own address is taken as it is.
    let f = vars_file(
        tmp.path(),
        "instagram=https://www.instagram.com/taban.clinic/\n",
    );
    assert_eq!(
        PackVars::from_file(&f).unwrap().instagram.as_deref(),
        Some("https://instagram.com/taban.clinic")
    );
}

/// A value of the wrong form refuses the file, and the refusal names the
/// line and the key, never what was typed.
#[test]
fn a_contact_key_of_the_wrong_form_is_refused_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    for (line, key) in [
        ("phone=call-me-9123", "phone"),
        ("mobile=12", "mobile"),
        ("map_link=http://example.org/secret-place", "map_link"),
        ("map_link=javascript:secret-place", "map_link"),
        ("instagram=secret place/x", "instagram"),
        ("instagram=https://example.org/secret-place", "instagram"),
    ] {
        let f = vars_file(tmp.path(), &format!("city=شیراز\n{line}\n"));
        let err = format!("{:#}", PackVars::from_file(&f).unwrap_err());
        assert!(err.contains("vars line 2") && err.contains(key), "{err}");
        let typed = line.split_once('=').unwrap().1;
        assert!(!err.contains(typed), "the refusal quotes the value: {err}");
    }
    let long = format!("hours={}\n", "۹".repeat(81));
    let f = vars_file(tmp.path(), &long);
    let err = format!("{:#}", PackVars::from_file(&f).unwrap_err());
    assert!(err.contains("hours is over 80"), "{err}");
}

fn contact_vars() -> PackVars {
    PackVars {
        business_name: Some("مطب تابان".into()),
        city: Some("شیراز".into()),
        phone: Some("071-3234 5678".into()),
        mobile: Some("0917 000 0000".into()),
        address: Some("بلوار نمونه، کوچهٔ ۴".into()),
        map_link: Some("https://example.org/m/abc".into()),
        instagram: Some("https://instagram.com/taban.clinic".into()),
        hours: Some("شنبه تا چهارشنبه ۹ تا ۱۷".into()),
        tagline: Some("لبخند سالم".into()),
        council_number: Some("12345".into()),
        ..PackVars::default()
    }
}

fn directory_pack(name: &str) -> pack::Pack {
    pack::from_path(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packs")
            .join(name),
    )
    .unwrap()
}

/// The dental and the engineering pack take every contact key, and read as
/// a sample without them.
#[test]
fn the_dental_and_engineering_packs_take_the_contact_keys() {
    for name in ["dental", "dental-leads", "engineering"] {
        let p = directory_pack(name);
        let filled = serde_json::to_string(&pack::fill(&p, &contact_vars()).unwrap()).unwrap();
        assert!(!filled.contains("{{"), "{name}: {filled}");
        for want in [
            r#""phone":"071-3234 5678""#,
            r#""mobile":"0917 000 0000""#,
            r#""address":"بلوار نمونه، کوچهٔ ۴""#,
            r#""map_href":"https://example.org/m/abc""#,
            r#""href":"https://instagram.com/taban.clinic""#,
            r#""hours":"شنبه تا چهارشنبه ۹ تا ۱۷""#,
            r#""tagline":"لبخند سالم""#,
            r#""href":"tel:09170000000""#,
            r#""href":"sms:09170000000""#,
        ] {
            assert!(filled.contains(want), "{name}: no {want}");
        }
        assert!(!filled.contains("0900-000-0000"), "{name}: a sample number");
        assert!(!filled.contains("نشانی نمونه"), "{name}: a sample address");

        let plain = serde_json::to_string(&pack::fill(&p, &PackVars::default()).unwrap()).unwrap();
        assert!(!plain.contains("{{"), "{name}: {plain}");
        // A field that may not be empty is left out, not filled with nothing.
        assert!(!plain.contains(r#""map_href""#), "{name}");
        if name == "engineering" {
            assert!(!plain.contains(r#""phone":""#), "{name}");
        } else {
            // A practice must show a landline with its code (art. 22), so the
            // sample shows one; the council line and the Instagram link stay
            // out until they are given.
            assert!(plain.contains(r#""phone":"071-00000000""#), "{name}");
            assert!(!plain.contains("instagram.com"), "{name}");
            assert!(!plain.contains("اینستاگرام"), "{name}");
            assert!(!plain.contains("نظام پزشکی:"), "{name}");
            assert!(!plain.contains(r#""footer_note":""#), "{name}");
            assert!(filled.contains("شمارهٔ نظام پزشکی: 12345"), "{name}");
        }
        assert!(plain.contains(r#""mobile":"0900-000-0000""#), "{name}");
        assert!(plain.contains("(نشانی نمونه)"), "{name}");
        assert!(plain.contains(r#""href":"tel:+989000000000""#), "{name}");
    }
}

/// `--dry-run` shows the keys where they land: the pages and the settings.
/// (The engineering pack needs the leads module.)
#[cfg(feature = "leads")]
#[test]
fn dry_run_shows_the_contact_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let f = vars_file(
        tmp.path(),
        "business_name=مطب تابان\ncity=شیراز\nmobile=0917 000 0000\n\
         address=بلوار نمونه، کوچهٔ ۴\nmap_link=https://example.org/m/abc\ninstagram=taban.clinic\n\
         hours=شنبه تا چهارشنبه ۹ تا ۱۷\ntagline=لبخند سالم\n",
    );
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .arg("--pack")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/engineering"))
        .arg("--vars")
        .arg(&f)
        .arg("--dry-run")
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    for want in [
        "  page home: 0917 000 0000",
        "  page home: بلوار نمونه، کوچهٔ ۴",
        "  page home: https://example.org/m/abc",
        "  page home: tel:09170000000",
        "  page contact: شنبه تا چهارشنبه ۹ تا ۱۷",
        "  site site: لبخند سالم",
        "  chrome chrome: https://instagram.com/taban.clinic",
        "  brain brain: شنبه تا چهارشنبه ۹ تا ۱۷",
    ] {
        assert!(stdout.contains(want), "no {want:?} in:\n{stdout}");
    }
    assert!(!stdout.contains("{{"), "{stdout}");
}

/// Item 6 of the dentist brief: `karb pack directions` lists a pack's looks,
/// `default` first, as lines or as JSON; `--direction` chooses one and an
/// unknown id is refused before the site is opened.
#[test]
fn the_cli_lists_and_takes_a_direction() {
    let dental = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental");
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "directions", "--pack"])
        .arg(&dental)
        .assert()
        .success()
        .get_output()
        .clone();
    let lines: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].starts_with("default\t"), "{lines:?}");
    assert!(lines[1].starts_with("calm\tآرام و روشن\t"), "{lines:?}");
    assert!(lines[2].starts_with("warm\tگرم و خانوادگی\t"), "{lines:?}");

    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "directions", "--json", "--pack"])
        .arg(&dental)
        .assert()
        .success()
        .get_output()
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let ids: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["default", "calm", "warm"]);
    assert!(json[1]["label"].is_string() && json[1]["about"].is_string());

    // The built-in pack lists `default` and its two looks.
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "directions", "--pack", "professional"])
        .assert()
        .success()
        .get_output()
        .clone();
    assert_eq!(String::from_utf8(out.stdout).unwrap().lines().count(), 3);

    // The dental pack needs both modules.
    #[cfg(all(feature = "appointments", feature = "leads"))]
    {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = write_config(tmp.path());
        let out = Command::cargo_bin("karb")
            .unwrap()
            .args(["pack", "apply", "--config"])
            .arg(&cfg)
            .arg("--pack")
            .arg(&dental)
            .args(["--direction", "warm", "--dry-run"])
            .assert()
            .success()
            .get_output()
            .clone();
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert!(
            stdout.starts_with("direction warm: گرم و خانوادگی\n"),
            "{stdout}"
        );
        assert!(stdout.contains("+ page home"), "{stdout}");
    }
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .arg("--pack")
        .arg(&dental)
        .args(["--direction", "loud", "--dry-run"])
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("default, calm, warm"), "{stderr}");
    assert!(!tmp.path().join("data").exists(), "the site was opened");
}

/// The pack's booking hours are sample hours: a customer's site with no hours
/// of its own gets none of them.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_customers_site_gets_no_sample_hours() {
    async fn rules(dir: &Path) -> i64 {
        let pool =
            sqlx::SqlitePool::connect(&format!("sqlite:{}", dir.join("data/karb.db").display()))
                .await
                .unwrap();
        sqlx::query_scalar("SELECT COUNT(*) FROM appointments_availability_rule")
            .fetch_one(&pool)
            .await
            .unwrap()
    }
    for (vars, demo, expect_rules) in [
        (true, false, false),
        (true, true, true),
        (false, false, true),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = write_config(tmp.path());
        let mut cmd = Command::cargo_bin("karb").unwrap();
        cmd.args([
            "pack",
            "apply",
            "--pack",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental"),
            "--config",
        ])
        .arg(&cfg);
        if vars {
            cmd.arg("--vars")
                .arg(vars_file(tmp.path(), "business_name=کلینیک تابان\n"));
        }
        if demo {
            cmd.arg("--demo");
        }
        let out = cmd.assert().success().get_output().clone();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let said = stdout.contains("sample hours are not added");
        assert_eq!(said, !expect_rules, "{stdout}");
        assert_eq!(
            rules(tmp.path()).await > 0,
            expect_rules,
            "vars={vars} demo={demo}"
        );
    }
}

/// The file's hours and people are what a visitor can book.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn the_files_hours_and_people_become_the_booking_setup() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let file = vars_file(
        tmp.path(),
        "business_name=کلینیک تابان\nopen=sat-wed 09:00-13:00; thu 09:00-12:00\n\
         provider_1=دکتر نمونهٔ آزمایشی\n",
    );
    let apply = || {
        let out = Command::cargo_bin("karb")
            .unwrap()
            .args([
                "pack",
                "apply",
                "--pack",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental"),
                "--config",
            ])
            .arg(&cfg)
            .arg("--vars")
            .arg(&file)
            .assert()
            .success()
            .get_output()
            .clone();
        String::from_utf8(out.stdout).unwrap()
    };
    let first = apply();
    assert!(first.contains("درمان ریشه: nobody offers it"), "{first}");
    assert!(first.contains("sample text still on the site:"), "{first}");
    assert!(first.contains("page home: "), "{first}");
    let db = format!("sqlite:{}", tmp.path().join("data/karb.db").display());
    let pool = sqlx::SqlitePool::connect(&db).await.unwrap();
    let count = async |sql: &'static str| -> i64 {
        sqlx::query_scalar(sql).fetch_one(&pool).await.unwrap()
    };
    let rules = "SELECT COUNT(*) FROM appointments_availability_rule";
    assert_eq!(count(rules).await, 6);
    assert_eq!(count("SELECT COUNT(*) FROM appointments_provider").await, 1);
    let again = apply();
    assert!(again.contains("left as they are"), "{again}");
    assert_eq!(count(rules).await, 6);
}

/// The sample rows are checked against the providers that are left.
#[cfg(feature = "appointments")]
#[test]
fn names_and_sample_data_go_together() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let file = vars_file(tmp.path(), "provider_1=دکتر نمونهٔ آزمایشی\n");
    Command::cargo_bin("karb")
        .unwrap()
        .args([
            "pack",
            "apply",
            "--pack",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental"),
            "--config",
        ])
        .arg(&cfg)
        .arg("--vars")
        .arg(&file)
        .arg("--demo")
        .assert()
        .success();
}

#[test]
fn a_name_for_a_provider_the_pack_does_not_have_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let file = vars_file(tmp.path(), "provider_3=کسی\n");
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args([
            "pack",
            "apply",
            "--pack",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental"),
            "--config",
        ])
        .arg(&cfg)
        .arg("--vars")
        .arg(&file)
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("only 2 providers"), "{stderr}");
    assert!(!tmp.path().join("data").exists());
}

/// A footer link and a note that exist only where the file gives their value.
#[test]
fn a_link_or_a_note_without_its_value_is_not_there() {
    let doc = serde_json::json!({"links": [
        {"label": "تماس", "href": "/contact"},
        {"label": "بله", "href": "{{bale?}}"}
    ], "note": "{{holidays?}}"});
    let pack = |text: &str| {
        let dir = vars_pack();
        let path = dir.path().join("pack.json");
        let mut pack: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        pack["pages"][0]["doc"]["sections"][0]["blocks"][0]["props"]["extra"] = doc.clone();
        std::fs::write(&path, pack.to_string()).unwrap();
        let loaded = pack::load(dir.path().to_str().unwrap()).unwrap();
        let filled = pack::fill(&loaded, &PackVars::from_text(text).unwrap()).unwrap();
        let v = serde_json::to_value(&filled).unwrap();
        v["pages"][0]["doc"]["sections"][0]["blocks"][0]["props"]["extra"].clone()
    };
    let none = pack("");
    assert_eq!(none["links"].as_array().unwrap().len(), 1, "{none}");
    assert!(none.get("note").is_none(), "{none}");

    let given = pack("bale=@clinic_test\nholidays=جمعه‌ها تعطیل است\n");
    assert_eq!(given["links"][1]["href"], "https://ble.ir/clinic_test");
    assert_eq!(given["note"], "جمعه‌ها تعطیل است");

    let refused = PackVars::from_text("bale=کلینیک\n")
        .unwrap_err()
        .to_string();
    assert!(refused.contains("@name"), "{refused}");
}

/// The Medical Council's directive on medical advertising (28 Dey 1402), for
/// the two dentist packs: what a practice's site may not say (arts. 14 to 16,
/// 22), at most five services (22), no link off its own pages (35).
#[test]
fn a_dentist_pack_keeps_the_advertising_directive() {
    // Incentives (art. 15), superlatives (art. 16), the names and titles a
    // practice may not use (art. 22), and before/after pictures (art. 24).
    const REFUSED: &[&str] = &[
        "تخفیف",
        "رایگان",
        "اقساط",
        "تضمین",
        "جایزه",
        "هدیه",
        "قرعه",
        "پورسانت",
        "بهترین",
        "برترین",
        "اولین",
        "مجهزترین",
        "کلینیک",
        "مرکز",
        "زیبایی",
        "قبل و بعد",
    ];
    for name in ["dental", "dental-leads"] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packs")
            .join(name);
        let text = std::fs::read_to_string(dir.join("pack.json")).unwrap();
        let demo = std::fs::read_to_string(dir.join("demo.json")).unwrap();
        for word in REFUSED {
            assert!(!text.contains(word), "{name}: the pack says {word}");
            // A blog post may be about a child's *first* examination.
            if *word != "اولین" {
                assert!(!demo.contains(word), "{name}: the demo content says {word}");
            }
        }
        let pack: serde_json::Value = serde_json::from_str(&text).unwrap();
        let services = pack["brain"]["services"].as_array().unwrap().len();
        assert!(services <= 5, "{name}: {services} services");
        if let Some(seed) = pack["seed"].as_array() {
            let listed = seed.iter().filter(|r| r["type"] == "service").count();
            assert!(listed <= 5, "{name}: {listed} bookable services");
        }
        assert_eq!(pack["chrome"]["footer_credit_hidden"], true, "{name}");
    }
}

/// An order's mobile is told of requests, once: a number the owner saved
/// is never replaced, and a landline is left out.
#[tokio::test]
async fn an_order_s_mobile_is_told_of_requests_until_the_owner_says_otherwise() {
    let (state, _d) = site().await;
    let with = |m: &str| PackVars::from_text(&format!("mobile={m}\n")).unwrap();
    assert_eq!(
        pack::owner_alerts(&state, &with("07100000000"))
            .await
            .unwrap(),
        None
    );
    let line = pack::owner_alerts(&state, &with("09120000007"))
        .await
        .unwrap()
        .unwrap();
    assert!(
        line.contains("0912...007") && !line.contains("09120000007"),
        "{line}"
    );
    assert_eq!(
        pack::owner_alerts(&state, &with("09120000008"))
            .await
            .unwrap(),
        None
    );
    let (value, _) = state.settings.get("notify").await.unwrap();
    assert_eq!(value["sms_phone"], "09120000007");
}

/// The shop's own number takes the owner's place on the pages.
#[test]
fn with_a_shop_number_the_pages_do_not_print_the_owner_s() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/salon");
    let loaded = pack::load(dir.to_str().unwrap()).unwrap();
    let text = "owner_mobile=09120000007\nmobile=07100000000\nphone=07100000000\n";
    let vars = PackVars::from_text(text).unwrap();
    let pages = serde_json::to_string(&pack::fill(&loaded, &vars).unwrap().pages).unwrap();
    assert!(pages.contains("07100000000"));
    assert!(!pages.contains("09120000007") && !pages.contains("989120000007"));
}
