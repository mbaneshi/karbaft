//! Public pages from a module (ADR 0026): what a module declares, the boot
//! checks on it, what the registry hands the server, and the addresses it
//! takes away from the owner's pages.

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    Address, AddressRequest, Answer, Entity, ModuleBuilder, PageError, PageFuture, PageInput,
    PublicPage, Read, SitemapEntry, SitemapFuture, json,
};
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Ask {
    name: String,
}

impl Entity for Ask {
    const TYPE: &'static str = "pp_ask";
    const LABEL: &'static str = "پرسش";
    const LABEL_PLURAL: &'static str = "پرسش‌ها";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name"];
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Thing {
    name: String,
}

impl Entity for Thing {
    const TYPE: &'static str = "pp_thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "name";
}

fn hello(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let n: i64 = karb_core::sdk::sqlx::query_scalar("SELECT 41 + 1")
            .fetch_one(read.conn())
            .await
            .map_err(|e| PageError::Failed(e.into()))?;
        match input.params.get("slug").map(String::as_str) {
            Some("missing") => Err(PageError::NotFound),
            slug => Ok(json!({"n": n, "slug": slug})),
        }
    })
}

fn addresses(_read: &mut Read) -> SitemapFuture<'_> {
    Box::pin(async {
        Ok(vec![SitemapEntry {
            path: "/things".into(),
            lastmod: "2026-12-13T00:00:00Z".into(),
        }])
    })
}

/// A module with id `id` whose `register` is `f`.
struct M {
    manifest: String,
    f: fn(&mut ModuleBuilder),
}

impl Module for M {
    fn manifest(&self) -> &'static str {
        Box::leak(self.manifest.clone().into_boxed_str())
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.f)(m)
    }
}

fn module(id: &str, f: fn(&mut ModuleBuilder)) -> Box<dyn Module> {
    Box::new(M {
        manifest: format!(
            "id = \"{id}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
        ),
        f,
    })
}

const THINGS: PublicPage = PublicPage {
    path: "/things/{slug}",
    load: hello,
    template: "pp/thing.html",
    intake: Some("pp_ask"),
};

fn good(m: &mut ModuleBuilder) {
    m.entity::<Ask>();
    m.entity::<Thing>();
    m.public_page(THINGS);
    m.public_page(PublicPage {
        path: "/things",
        intake: None,
        ..THINGS
    });
    m.templates(&[("pp/thing.html", "{{ data.n }}")]);
    m.sitemap(addresses);
}

async fn build(
    modules: Vec<Box<dyn Module>>,
) -> (
    tempfile::TempDir,
    sqlx::SqlitePool,
    Commands,
    anyhow::Result<ModuleRegistry>,
) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let r = ModuleRegistry::build(
        modules,
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await;
    (dir, pool, commands, r)
}

async fn boot_error(f: fn(&mut ModuleBuilder)) -> String {
    let (_d, _p, _c, r) = build(vec![module("pp", f)]).await;
    match r {
        Ok(_) => panic!("boot should fail"),
        Err(e) => format!("{e:#}"),
    }
}

#[tokio::test]
async fn the_registry_hands_the_server_pages_templates_and_sitemaps() {
    let (_d, pool, _c, r) = build(vec![module("pp", good)]).await;
    let r = r.unwrap();
    let pages = r.public_pages();
    let paths: Vec<_> = pages.iter().map(|(m, p)| (m.as_str(), p.path)).collect();
    assert_eq!(paths, [("pp", "/things/{slug}"), ("pp", "/things")]);
    assert_eq!(pages[0].1.intake, Some("pp_ask"));
    assert_eq!(r.templates(), [("pp/thing.html", "{{ data.n }}")]);
    // A loader runs on a read snapshot.
    let mut read = Read::begin(&pool).await.unwrap();
    let mut input = PageInput::default();
    input.params.insert("slug".into(), "a".into());
    let out = (pages[0].1.load)(&mut read, input.clone()).await.unwrap();
    assert_eq!(out, json!({"n": 42, "slug": "a"}));
    input.params.insert("slug".into(), "missing".into());
    assert!(matches!(
        (pages[0].1.load)(&mut read, input).await,
        Err(PageError::NotFound)
    ));
    let maps = r.sitemaps();
    assert_eq!(maps.len(), 1);
    assert_eq!(maps[0](&mut read).await.unwrap()[0].path, "/things");
}

#[tokio::test]
async fn a_disabled_module_has_no_sitemap() {
    let (_d, pool, commands, r) = build(vec![module("pp", good)]).await;
    let r = r.unwrap();
    let admin = Ctx::system(create_user(&pool, "o", "pw-123456", "admin").await.unwrap());
    commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "pp", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(r.sitemaps().is_empty());
    // The pages stay declared (the server answers not-found for them).
    assert_eq!(r.public_pages().len(), 2);
}

#[tokio::test]
async fn a_page_on_a_kernel_address_stops_the_boot() {
    let e = boot_error(|m| {
        m.entity::<Ask>();
        m.public_page(PublicPage {
            path: "/blog/{slug}",
            ..THINGS
        });
        m.templates(&[("pp/thing.html", "")]);
    })
    .await;
    assert!(e.contains("/blog/{slug}") && e.contains("reserved"), "{e}");
}

#[tokio::test]
async fn a_prefix_claimed_by_another_module_stops_the_boot() {
    let other = |m: &mut ModuleBuilder| {
        m.public_page(PublicPage {
            path: "/things",
            load: hello,
            template: "qq/x.html",
            intake: None,
        });
        m.templates(&[("qq/x.html", "")]);
    };
    let (_d, _p, _c, r) = build(vec![module("pp", good), module("qq", other)]).await;
    let e = format!("{:#}", r.err().expect("boot should fail"));
    assert!(e.contains("things") && e.contains("pp"), "{e}");
}

#[tokio::test]
async fn a_template_outside_the_module_folder_stops_the_boot() {
    let e = boot_error(|m| {
        m.entity::<Ask>();
        m.public_page(THINGS);
        m.templates(&[("pp/thing.html", ""), ("base.html", "")]);
    })
    .await;
    assert!(e.contains("base.html") && e.contains("pp/"), "{e}");
}

#[tokio::test]
async fn a_page_whose_template_is_missing_stops_the_boot() {
    let e = boot_error(|m| {
        m.entity::<Ask>();
        m.public_page(THINGS);
    })
    .await;
    assert!(e.contains("pp/thing.html"), "{e}");
}

#[tokio::test]
async fn intake_must_name_an_intake_entity_of_the_module() {
    let e = boot_error(|m| {
        m.entity::<Thing>();
        m.public_page(PublicPage {
            intake: Some("pp_thing"),
            ..THINGS
        });
        m.templates(&[("pp/thing.html", "")]);
    })
    .await;
    assert!(e.contains("pp_thing"), "{e}");
    let e = boot_error(|m| {
        m.public_page(PublicPage {
            intake: Some("lead"),
            ..THINGS
        });
        m.templates(&[("pp/thing.html", "")]);
    })
    .await;
    assert!(e.contains("lead"), "{e}");
}

#[tokio::test]
async fn a_module_prefix_is_refused_as_a_page_address_even_when_disabled() {
    let (_dir, pool, commands, r) = build(vec![Box::new(SiteModule), module("pp", good)]).await;
    r.unwrap();
    let admin = Ctx::system(create_user(&pool, "o", "pw-123456", "admin").await.unwrap());
    commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "pp", "enabled": false}),
        )
        .await
        .unwrap();
    let page = |slug: &str| {
        json!({"data": {"slug": slug, "title": "x", "published": true,
            "doc": {"sections": []}}})
    };
    let err = commands
        .run(&admin, "page.create", page("things"))
        .await
        .unwrap_err();
    match err {
        CommandError::Invalid(f) => assert!(
            f.codes
                .iter()
                .any(|(p, c)| p == "/data/slug" && c == "slug"),
            "{f:?}"
        ),
        other => panic!("{other:?}"),
    }
    commands
        .run(&admin, "page.create", page("things-else"))
        .await
        .unwrap();
}

fn nothing(_: &mut Read, _: AddressRequest) -> PageFuture<'_, Answer> {
    Box::pin(async { Err(PageError::NotFound) })
}

fn link(path: &'static str, away: (&'static str, &'static str, &'static str)) -> Address {
    Address::Visitor {
        path,
        headers: &[],
        template: "",
        away: Some(away),
        answer: nothing,
    }
}

#[tokio::test]
async fn away_must_name_a_field_of_the_modules_own_record() {
    let e = boot_error(|m| {
        m.public_page(link("/go/{key}", ("lead", "name", "name")));
    })
    .await;
    assert!(e.contains("lead"), "{e}");
    let e = boot_error(|m| {
        m.entity::<Thing>();
        m.public_page(link("/go/{key}", ("pp_thing", "name", "url")));
    })
    .await;
    assert!(e.contains("away"), "{e}");
    let e = boot_error(|m| {
        m.entity::<Thing>();
        m.public_page(link("/go/{key}", ("pp_thing", "code", "name")));
    })
    .await;
    assert!(e.contains("away"), "{e}");
}

#[tokio::test]
async fn a_visitors_address_without_a_parameter_stops_the_boot() {
    let e = boot_error(|m| {
        m.entity::<Thing>();
        m.public_page(link("/go", ("pp_thing", "name", "name")));
    })
    .await;
    assert!(e.contains("/go"), "{e}");
}
