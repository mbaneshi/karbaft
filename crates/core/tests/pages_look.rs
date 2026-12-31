//! The program's groups are its own: two are read by the name `pages.look`,
//! and none is ever closed.

use karb_core::auth::create_user;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{Lang, Module, ModuleBuilder, SettingsGroup, sqlx};
use karb_core::settings::{Registry, SettingsStore};
use karb_core::site::SiteModule;
use karb_pages::Pages;
use karb_pages::settings::chrome::ChromeSettings;
use karb_pages::settings::header::HeaderSettings;
use karb_pages::settings::phone::PhoneSettings;
use karb_pages::settings::site::SiteSettings;
use karb_pages::settings::theme::ThemeGroup;
use karb_public::{Frame, Look, Phone, frame, look};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

/// Another program's group under the name of the program's own.
#[derive(Serialize, Deserialize, JsonSchema, Default)]
struct OtherTheme {
    footer: String,
}

impl SettingsGroup for OtherTheme {
    const GROUP: &'static str = "theme";
    const LABEL: &'static str = "دیگری";
}

struct Other(&'static str, bool);

impl Module for Other {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        if self.1 {
            m.settings::<OtherTheme>();
        }
    }
}

const OTHER: &str = "id = 'other'\nversion = '0.1.0'\nlabel = 'x'\nkernel = '>=0.0.1'";
const NAMED_THEME: &str = "id = 'theme'\nversion = '0.1.0'\nlabel = 'x'\nkernel = '>=0.0.1'";

struct Site {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    registry: Arc<Registry>,
    commands: Commands,
    admin: Ctx,
    modules: ModuleRegistry,
}

impl Site {
    async fn row(&self, group: &str, value: &str) {
        sqlx::query(
            r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES (?, ?, 1)"#,
        )
        .bind(group)
        .bind(value)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn frame(&self) -> Frame {
        self.frame_in(None).await
    }

    async fn frame_in(&self, lang: Option<Lang>) -> Frame {
        let mut read = self.modules.read("public", &self.pool).await.unwrap();
        frame(&mut read, lang).await
    }

    async fn page(&self, id: &str, data: &str) {
        sqlx::query(
            "INSERT INTO site_page (id, version, data, search_key, created_at, updated_at)
             VALUES (?, 1, ?, '', ?, '')",
        )
        .bind(id)
        .bind(data)
        .bind(id)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn look(&self) -> Look {
        let mut read = self.modules.read("public", &self.pool).await.unwrap();
        look(&mut read).await
    }
}

/// `held`: the host keeps the places, as the server does.
async fn site(
    built_in: Vec<Box<dyn Module>>,
    others: Vec<Box<dyn Module>>,
    held: bool,
) -> karb_core::sdk::anyhow::Result<Site> {
    let dir = tempfile::tempdir()?;
    let pool = karb_core::db::open(dir.path()).await?;
    let admin = Ctx::system(create_user(&pool, "admin", "pw-123456", "admin").await?);
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    if held {
        registry.keep_place::<ThemeGroup>();
        registry.register::<karb_pages::settings::layout::LayoutSettings>();
        registry.keep_place::<HeaderSettings>();
        registry.keep_place::<SiteSettings>();
        registry.keep_place::<ChromeSettings>();
        registry.keep_place::<PhoneSettings>();
    }
    let modules = ModuleRegistry::build(
        built_in,
        others,
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await?;
    let registry = Arc::new(registry);
    let bus = karb_core::events::Bus::new();
    SettingsStore::new(pool.clone(), registry.clone(), bus).register_commands(&mut commands);
    Ok(Site {
        _dir: dir,
        pool,
        registry,
        commands,
        admin,
        modules,
    })
}

/// The part for the public addresses; it says no release note here.
fn public() -> Box<dyn Module> {
    Box::new(karb_public::Public { notes: |_| None })
}

fn both() -> Vec<Box<dyn Module>> {
    vec![Box::new(Pages), public()]
}

#[tokio::test]
async fn the_look_is_asked_by_name() {
    let site = site(both(), vec![], true).await.unwrap();
    assert_eq!(site.look().await, Look::default());

    let mut chosen = ThemeGroup::default();
    chosen.0.primary = "#17323A".into();
    let theme = serde_json::to_string(&chosen).unwrap();
    site.row("theme", &theme).await;
    site.row("header", r#"{"stay":true}"#).await;
    let got = site.look().await;
    assert_eq!((got.theme, got.stay), (chosen.0.clone(), true));

    // One group that cannot be read leaves the other alone.
    site.row("theme", "not json").await;
    let got = site.look().await;
    assert_eq!((got.theme, got.stay), (Default::default(), true));
    site.row("theme", &theme).await;
    site.row("header", "not json").await;
    let got = site.look().await;
    assert_eq!((got.theme, got.stay), (chosen.0, false));
}

#[tokio::test]
async fn the_frame_of_a_page_is_asked_by_name() {
    let site = site(
        vec![Box::new(Pages), Box::new(SiteModule), public()],
        vec![],
        true,
    )
    .await
    .unwrap();
    site.row(
        "site",
        r##"{"name":"Shop","tagline":"t","show_tagline":true,"primary_color":"#000000"}"##,
    )
    .await;
    site.row("phone", r#"{"fold_menu":true,"bar_phone":"02100000000"}"#)
        .await;
    site.page("1", r#"{"slug":"about","title":"About","published":true}"#)
        .await;
    site.page("2", r#"{"slug":"draft","title":"Draft","published":false}"#)
        .await;
    site.page("3", r#"{"slug":"privacy","published":true}"#)
        .await;

    site.page("4", r#"{"slug":"home","published":true}"#).await;
    // A large page: only its slug and title leave the row.
    let long = "x".repeat(8 << 20);
    let long = json!({"slug": "long", "title": "Long", "published": true, "doc": long});
    site.page("6", &long.to_string()).await;

    let got = site.frame().await;
    assert_eq!(got.site.as_ref().unwrap()["name"], "Shop");
    let titles: Vec<&str> = got.pages.iter().map(|p| p.1.as_str()).collect();
    assert_eq!(titles, ["About", "Long"]);
    assert!(got.privacy && !got.posts);
    // The bar is off: its number does not leave.
    let off = Phone {
        fold_menu: true,
        ..Default::default()
    };
    assert_eq!(got.phone, off);

    site.row("phone", r#"{"action_bar":true,"bar_phone":"02100000000"}"#)
        .await;
    assert_eq!(
        site.frame().await.phone.bar_phone.as_deref(),
        Some("02100000000")
    );

    // A second language lists what it has, under its own titles.
    sqlx::query(
        "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
         VALUES ('page', '1', 'en', ?, 1, '', '')",
    )
    .bind(r#"{"title":{"text":"Our story","source_hash":"old"}}"#)
    .execute(&site.pool)
    .await
    .unwrap();
    let english = site.frame_in(Some(Lang::En)).await;
    assert_eq!(english.pages, [("about".into(), "Our story".into())]);
    assert!(english.privacy && !english.posts);

    // A row that cannot be read leaves the others alone.
    site.row("site", "not json").await;
    let got = site.frame().await;
    assert!(got.site.is_none() && got.chrome.is_some());
}

#[tokio::test]
async fn without_the_program_the_look_is_the_default() {
    let site = site(vec![public()], vec![], false).await.unwrap();
    site.row("header", r#"{"stay":true}"#).await;
    assert_eq!(site.look().await, Look::default());
}

#[tokio::test]
async fn a_kept_place_that_nobody_fills_stops_the_start() {
    let refused = site(vec![public()], vec![], true).await;
    let said = format!("{:#}", refused.err().expect("must fail"));
    assert!(said.contains("its place is kept"), "{said}");
}

#[tokio::test]
async fn the_theme_is_never_closed_and_keeps_its_place() {
    let site = site(both(), vec![], true).await.unwrap();
    let listed: Vec<String> = site.registry.schemas()["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["group"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        listed,
        ["theme", "layout", "header", "site", "chrome", "phone"]
    );
    let off = json!({"module": "pages", "enabled": false});
    let refused = site.commands.run(&site.admin, "modules.set_enabled", off);
    assert!(refused.await.is_err(), "the program has no switch");
    let save = serde_json::to_value(ThemeGroup::default()).unwrap();
    let save = json!({"group": "theme", "version": 0, "value": save});
    let saved = site.commands.run(&site.admin, "settings.update", save);
    saved.await.unwrap();
}

#[tokio::test]
async fn another_module_cannot_take_or_read_the_theme() {
    let other = |declares| -> Vec<Box<dyn Module>> { vec![Box::new(Other(OTHER, declares))] };
    let refused = site(both(), other(true), true).await;
    let said = format!("{:#}", refused.err().expect("must fail"));
    assert!(said.contains("not named for its module"), "{said}");

    let site = site(both(), other(false), true).await.unwrap();
    let mut read = site.modules.read("other", &site.pool).await.unwrap();
    assert!(read.settings::<OtherTheme>().await.is_err());
    assert!(read.settings::<ThemeGroup>().await.is_err());
}

#[tokio::test]
#[should_panic(expected = "two settings groups named theme")]
async fn a_module_named_as_the_group_cannot_take_its_place() {
    let other: Vec<Box<dyn Module>> = vec![Box::new(Other(NAMED_THEME, true))];
    let _ = site(both(), other, true).await;
}
