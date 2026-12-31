use karb_core::agent::Brain;
use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::site::theme::ThemeSettings;
use karb_core::site::{SiteModule, builtin_blocks};
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    settings: Arc<Registry>,
    admin: Ctx,
}

async fn setup() -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    settings.register::<ThemeSettings>();
    settings.register::<Brain>();
    ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut settings,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    T {
        _dir: dir,
        pool,
        commands,
        settings: Arc::new(settings),
        admin: Ctx::system(admin),
    }
}

fn page(slug: &str, blocks: Value) -> Value {
    json!({"slug": slug, "title": "صفحه", "published": true,
           "doc": {"sections": [{"blocks": blocks}]}})
}

fn hero(id: &str) -> Value {
    json!({"id": id, "type": "hero", "props": {"title": "سلام"}})
}

fn codes(r: Result<Value, CommandError>) -> std::collections::BTreeMap<String, String> {
    match r {
        Err(CommandError::Invalid(e)) => e.codes.into_iter().collect(),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn builtin_blocks_keep_the_v1_four_with_their_v1_templates() {
    karb_module_blocks::install();
    // The v1 blocks stay in the catalogue, and their default variant is
    // the v1 template, so v1 pages (no `variant`) render as before.
    for (type_, tpl) in [
        ("hero", "blocks/hero.html"),
        ("text", "blocks/text.html"),
        ("cards", "blocks/cards.html"),
        ("form", "blocks/form.html"),
    ] {
        let def = builtin_blocks()
            .into_iter()
            .find(|b| b.type_ == type_)
            .unwrap();
        assert_eq!(def.variant(None).unwrap().template, tpl);
    }
    assert!(builtin_blocks().len() >= 15);
}

#[tokio::test]
async fn page_accepts_valid_blocks() {
    let t = setup().await;
    let blocks = json!([
        hero("a"),
        {"id": "b", "type": "text", "props": {"markdown": "متن"}},
        {"id": "c", "type": "cards", "props": {"items": [{"title": "x"}]}},
        {"id": "d", "type": "form", "props": {"target": "lead"}}
    ]);
    t.commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": page("about", blocks)}),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn page_rejects_unknown_block() {
    let t = setup().await;
    let blocks = json!([{"id": "a", "type": "carousel", "props": {}}]);
    let c = codes(
        t.commands
            .run(&t.admin, "page.create", json!({"data": page("x", blocks)}))
            .await,
    );
    assert_eq!(
        c.get("/data/doc/sections/0/blocks/0/type")
            .map(String::as_str),
        Some("block.unknown")
    );
}

#[tokio::test]
async fn page_rejects_bad_props() {
    let t = setup().await;
    let blocks = json!([{"id": "a", "type": "hero", "props": {"subtitle": "x"}}]);
    let c = codes(
        t.commands
            .run(&t.admin, "page.create", json!({"data": page("x", blocks)}))
            .await,
    );
    assert_eq!(
        c.get("/data/doc/sections/0/blocks/0/props/title")
            .map(String::as_str),
        Some("required")
    );
}

#[tokio::test]
async fn page_rejects_duplicate_block_id() {
    let t = setup().await;
    let c = codes(
        t.commands
            .run(
                &t.admin,
                "page.create",
                json!({"data": page("x", json!([hero("a"), hero("a")]))}),
            )
            .await,
    );
    assert_eq!(
        c.get("/data/doc/sections/0/blocks/1/id")
            .map(String::as_str),
        Some("block.duplicate_id")
    );
}

#[tokio::test]
async fn page_rejects_block_id_outside_url_safe_charset() {
    let t = setup().await;
    // The id goes into the form action and the redirect fragment unencoded.
    for bad in ["a/b", "a b", "x#y", "q?1", "Contact", "بلوک"] {
        let c = codes(
            t.commands
                .run(
                    &t.admin,
                    "page.create",
                    json!({"data": page("x", json!([hero(bad)]))}),
                )
                .await,
        );
        assert_eq!(
            c.get("/data/doc/sections/0/blocks/0/id")
                .map(String::as_str),
            Some("block.id"),
            "{bad}"
        );
    }
    // The editor's generated ids and the pack's ids pass.
    let ok = json!([hero("b-a1b2c3d4"), hero("contact"), hero("hero-2")]);
    t.commands
        .run(&t.admin, "page.create", json!({"data": page("y", ok)}))
        .await
        .expect("url-safe ids are accepted");
}

#[tokio::test]
async fn page_rejects_reserved_and_duplicate_slug() {
    let t = setup().await;
    for bad in ["admin", "blog", "Bad Slug", "", "a_b"] {
        let c = codes(
            t.commands
                .run(
                    &t.admin,
                    "page.create",
                    json!({"data": page(bad, json!([]))}),
                )
                .await,
        );
        assert_eq!(
            c.get("/data/slug").map(String::as_str),
            Some("slug"),
            "{bad}"
        );
    }
    let a = t
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": page("one", json!([]))}),
        )
        .await
        .unwrap();
    let c = codes(
        t.commands
            .run(
                &t.admin,
                "page.create",
                json!({"data": page("one", json!([]))}),
            )
            .await,
    );
    assert_eq!(c.get("/data/slug").map(String::as_str), Some("slug.taken"));
    // update collision
    let b = t
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": page("two", json!([]))}),
        )
        .await
        .unwrap();
    let c = codes(
        t.commands
            .run(
                &t.admin,
                "page.update",
                json!({"id": b["id"], "data": page("one", json!([])), "version": 1}),
            )
            .await,
    );
    assert_eq!(c.get("/data/slug").map(String::as_str), Some("slug.taken"));
    // updating a page keeping its own slug is fine
    t.commands
        .run(
            &t.admin,
            "page.update",
            json!({"id": a["id"], "data": page("one", json!([])), "version": 1}),
        )
        .await
        .unwrap();
    // posts have their own namespace and no reserved words
    let post =
        |slug: &str| json!({"data": {"slug": slug, "title": "t", "body": "b", "published": true}});
    t.commands
        .run(&t.admin, "post.create", post("one"))
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "post.create", post("blog"))
        .await
        .unwrap();
    let c = codes(t.commands.run(&t.admin, "post.create", post("one")).await);
    assert_eq!(c.get("/data/slug").map(String::as_str), Some("slug.taken"));
}

#[tokio::test]
async fn post_round_trips_zwnj() {
    let t = setup().await;
    let body = "می‌خواهم بنویسم";
    let out = t
        .commands
        .run(
            &t.admin,
            "post.create",
            json!({"data": {"slug": "p", "title": "t", "body": body, "published": false}}),
        )
        .await
        .unwrap();
    let stored: String = sqlx::query_scalar("SELECT data FROM site_post WHERE id = ?")
        .bind(out["id"].as_str().unwrap())
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(data["body"].as_str().unwrap().as_bytes(), body.as_bytes());
}

#[tokio::test]
async fn theme_rejects_bad_color() {
    let t = setup().await;
    let d = ThemeSettings::default();
    assert_eq!(
        (d.primary.as_str(), d.accent.as_str(), d.derivation_version),
        ("#16235A", "#C8553D", 1)
    );
    let store = SettingsStore::new(t.pool.clone(), t.settings.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store.clone()));
    let run = |primary: &str, version: i64| {
        let v = json!({"preset": "custom", "primary": primary, "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1});
        commands.run(
            &t.admin,
            "settings.update",
            json!({"group": "theme", "value": v, "version": version}),
        )
    };
    match run("red", 0).await {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(e.codes.get("/primary").map(String::as_str), Some("pattern"))
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
    run("#112233", 0).await.unwrap();
    // A v1 value (an old client or pack) is upgraded before validation.
    let v1 = json!({"primary": "#445566", "accent": "#C8553D", "radius": 2, "scale": 1.0});
    commands
        .run(
            &t.admin,
            "settings.update",
            json!({"group": "theme", "value": v1, "version": 1}),
        )
        .await
        .unwrap();
    let got: ThemeSettings = store.get_typed().await.unwrap();
    assert_eq!(got.primary, "#445566");
    assert_eq!(got.roundness, karb_core::theme::Roundness::Sharp);
}

#[tokio::test]
async fn brain_rejects_31_services() {
    let t = setup().await;
    let store = SettingsStore::new(t.pool.clone(), t.settings.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store));
    let services: Vec<Value> = (0..31).map(|i| json!({"name": format!("s{i}")})).collect();
    let v = json!({"name": "", "industry": "", "services": services, "area": "",
        "hours": "", "tone": "", "audience": "", "faqs": []});
    match commands
        .run(
            &t.admin,
            "settings.update",
            json!({"group": "brain", "value": v, "version": 0}),
        )
        .await
    {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(
                e.codes.get("/services").map(String::as_str),
                Some("maxItems")
            )
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[tokio::test]
async fn page_schema_enumerates_blocks_for_the_editor() {
    let t = setup().await;
    let list = t.commands.list();
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "page.create")
    );
    let def = karb_core::entity::EntityDef::of::<karb_core::site::Page>("site");
    let doc = &def.schema["properties"]["doc"];
    assert_eq!(doc["x-widget"], "blocks");
    let types: Vec<_> = doc["x-blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["type"].as_str().unwrap())
        .collect();
    // The offered blocks, and apart from them the ones a stored page may
    // hold while they are only read (`server/tests/only_read.rs`).
    let kept: Vec<_> = doc["x-blocks-kept"].as_array().unwrap().iter().collect();
    let kept: Vec<_> = kept.iter().map(|b| b["type"].as_str().unwrap()).collect();
    assert_eq!(kept, karb_core::site::node::LOOK_BLOCKS);
    let want: Vec<_> = builtin_blocks().iter().map(|b| b.type_).collect();
    let both: Vec<_> = types.iter().chain(&kept).copied().collect();
    assert_eq!(both, want);
    assert!(
        !types.contains(&"header"),
        "chrome blocks are not page blocks"
    );
    assert_eq!(doc["x-blocks"][0]["schema"]["required"][0], "title");
    // Contract v2: variants (first = default), icon, group, description.
    let hero = &doc["x-blocks"][0];
    assert_eq!(hero["variants"][0]["id"], "centered");
    assert!(hero["description"].as_str().unwrap().len() > 20);
    assert_eq!(hero["group"], "intro");
    assert!(doc["x-block-groups"].as_array().unwrap().len() >= 5);
}

/// The codes and pointers of `Page::check`, written from a run on the
/// commit before UI stage 2a moved it onto the node helpers (#670).
#[test]
fn page_check_codes_are_unchanged() {
    karb_module_blocks::install();
    use karb_core::entity::Entity;
    use karb_core::site::Page;
    let page = json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": [
        {"blocks": [
            {"id": "u", "type": "no_such_block", "props": {}},
            {"id": "v", "type": "text", "variant": "nope", "props": {"markdown": "x"}},
            {"id": "u", "type": "text", "props": {"markdown": "x"}}
        ]},
        {"anchor": "Bad Anchor", "blocks": [
            {"id": "Bad_Id", "type": "text", "props": {"markdown": "x"}},
            {"id": "h", "type": "hero", "props": {}},
            "not a block"
        ]}
    ]}});
    let want = [
        ("/doc/sections/0/blocks/0/type", "block.unknown"),
        ("/doc/sections/0/blocks/1/variant", "block.variant"),
        ("/doc/sections/0/blocks/2/id", "block.duplicate_id"),
        ("/doc/sections/1/anchor", "slug"),
        ("/doc/sections/1/blocks/0/id", "block.id"),
        ("/doc/sections/1/blocks/1/props/title", "required"),
        ("/doc/sections/1/blocks/2/type", "block.unknown"),
    ];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(p, c)| (p.to_string(), c.to_string()))
        .collect();
    assert_eq!(Page::check(&page), want);
}
