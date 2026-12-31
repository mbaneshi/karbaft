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
    Address, Answer, Entity, ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read,
    Refuse, Request, SitemapEntry, SitemapFuture, Who, json,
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
    m.address(THINGS);
    m.address(PublicPage {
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
        vec![Box::new(SiteModule)],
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
        m.address(PublicPage {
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
        m.address(PublicPage {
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
        m.address(THINGS);
        m.templates(&[("pp/thing.html", ""), ("base.html", "")]);
    })
    .await;
    assert!(e.contains("base.html") && e.contains("pp/"), "{e}");
}

#[tokio::test]
async fn a_page_whose_template_is_missing_stops_the_boot() {
    let e = boot_error(|m| {
        m.entity::<Ask>();
        m.address(THINGS);
    })
    .await;
    assert!(e.contains("pp/thing.html"), "{e}");
}

#[tokio::test]
async fn intake_must_name_an_intake_entity_of_the_module() {
    let e = boot_error(|m| {
        m.entity::<Thing>();
        m.address(PublicPage {
            intake: Some("pp_thing"),
            ..THINGS
        });
        m.templates(&[("pp/thing.html", "")]);
    })
    .await;
    assert!(e.contains("pp_thing"), "{e}");
    let e = boot_error(|m| {
        m.address(PublicPage {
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
    let (_dir, pool, commands, r) = build(vec![module("pp", good)]).await;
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

/// A step of something begun, at the address of its page.
struct Step(PublicPage);

#[async_trait::async_trait]
impl Address for Step {
    fn path(&self) -> &'static str {
        self.0.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&self.0)
    }
    fn begun(&self) -> bool {
        true
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

/// A step takes the word it stands on, or an owner's page of that name would be
/// made and never be seen; the first word of a longer address stays free.
#[tokio::test]
async fn a_step_takes_only_the_word_it_stands_on() {
    let steps = |m: &mut ModuleBuilder| {
        for path in ["/step-here", "/step-below/{id}"] {
            m.address(Step(PublicPage {
                path,
                load: hello,
                template: "pp/thing.html",
                intake: None,
            }));
        }
        m.templates(&[("pp/thing.html", "")]);
    };
    let (_dir, pool, commands, r) = build(vec![module("pp", steps)]).await;
    r.unwrap();
    let admin = Ctx::system(create_user(&pool, "o", "pw-123456", "admin").await.unwrap());
    let make = async |slug: &str| {
        let page = json!({"slug": slug, "title": "x", "published": true, "doc": {"sections": []}});
        commands
            .run(&admin, "page.create", json!({"data": page}))
            .await
    };
    let refused = make("step-here").await.unwrap_err();
    assert!(matches!(refused, CommandError::Invalid(_)), "{refused:?}");
    make("step-below").await.unwrap();
}
