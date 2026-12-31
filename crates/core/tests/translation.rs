use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::settings::SettingsStore;
use karb_core::site::SiteModule;
use karb_core::translation::{DeleteTranslation, SetTranslation, Store};
use karb_pages::settings::chrome::ChromeSettings;
use karb_pages::settings::site::SiteSettings;
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    ctx: Ctx,
    page_id: String,
}

async fn setup(enabled: &str) -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(
        &pool,
        "admin",
        &format!(
            "pw-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ),
        "admin",
    )
    .await
    .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<ChromeSettings>();
    ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let store = Store::default();
    let _ = store.set(SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        Bus::new(),
    ));
    commands.register(SetTranslation::new(pool.clone(), store));
    commands.register(DeleteTranslation::new(pool.clone()));
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('languages', ?, 1, 'test', '2026-12-17T00:00:00.000Z')"#,
    )
    .bind(format!(r#"{{"base":"fa","enabled":{enabled}}}"#))
    .execute(&pool)
    .await
    .unwrap();
    let ctx = Ctx::system(admin);
    let page = json!({"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "h1", "type": "hero", "props": {"title": "سلام", "subtitle": "دنیا"}}]}
    ]}});
    let out = commands
        .run(&ctx, "page.create", json!({"data": page}))
        .await
        .unwrap();
    let page_id = out["id"].as_str().unwrap().to_owned();
    T {
        _dir: dir,
        pool,
        commands,
        ctx,
        page_id,
    }
}

impl T {
    async fn set(&self, lang: &str, fields: Value, published: bool) -> Result<Value, CommandError> {
        self.commands
            .run(
                &self.ctx,
                "translation.set",
                json!({"target_type": "page", "target_id": self.page_id, "lang": lang,
                       "fields": fields, "published": published}),
            )
            .await
    }
}

fn invalid(e: CommandError) -> (String, String) {
    match e {
        CommandError::Invalid(f) => {
            let (p, _) = f.messages.iter().next().expect("one error");
            (p.clone(), f.codes[p].clone())
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[tokio::test]
async fn set_stores_text_by_the_languages_rule() {
    let t = setup(r#"["ar"]"#).await;
    t.set("ar", json!({"title": "علي ك"}), false).await.unwrap();
    let data: String = sqlx::query_scalar("SELECT data FROM translation WHERE target_id = ?")
        .bind(&t.page_id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let v: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(v["title"]["text"], "علي ك", "Arabic letters stay as typed");
}

#[tokio::test]
async fn set_refuses_a_language_that_is_not_enabled() {
    let t = setup("[]").await;
    let e = t
        .set("en", json!({"title": "Home"}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/lang");
}

#[tokio::test]
async fn set_refuses_an_unknown_field_path() {
    let t = setup(r#"["en"]"#).await;
    let e = t
        .set("en", json!({"block:nope/title": "x"}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/fields");
}

#[tokio::test]
async fn publishing_needs_every_field_filled() {
    let t = setup(r#"["en"]"#).await;
    let e = t
        .set(
            "en",
            json!({"title": "Home", "block:h1/title": "Hello"}),
            true,
        )
        .await
        .unwrap_err();
    let (pointer, code) = invalid(e);
    assert_eq!(code, "translation.incomplete");
    assert_eq!(pointer, "/published");
    let all = json!({"title": "Home", "block:h1/title": "Hello", "block:h1/subtitle": "World"});
    t.set("en", all, true).await.unwrap();
}

#[tokio::test]
async fn deleting_the_page_deletes_its_translations() {
    let t = setup(r#"["en"]"#).await;
    t.set("en", json!({"title": "Home"}), false).await.unwrap();
    t.commands
        .run(
            &t.ctx,
            "page.delete",
            json!({"id": t.page_id, "version": 1}),
        )
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translation")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn a_change_is_in_the_event_log() {
    let t = setup(r#"["en"]"#).await;
    t.set("en", json!({"title": "Home"}), false).await.unwrap();
    t.commands
        .run(
            &t.ctx,
            "translation.delete",
            json!({"target_type": "page", "target_id": t.page_id, "lang": "en"}),
        )
        .await
        .unwrap();
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'translation' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(events, ["translation.set", "translation.delete"]);
    let after: Option<String> =
        sqlx::query_scalar("SELECT after FROM event_log WHERE event = 'translation.set'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert!(
        !after.unwrap_or_default().contains("Home"),
        "no text in the log"
    );
}

#[tokio::test]
async fn a_page_with_list_items_is_published_once_every_item_is_translated() {
    let t = setup(r#"["en"]"#).await;
    let page = json!({"slug": "services", "title": "خدمات", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "c1", "type": "cards", "props": {"title": "کارت",
            "items": [{"title": "الف", "body": "ب"}]}}]}
    ]}});
    let out = t
        .commands
        .run(&t.ctx, "page.create", json!({"data": page}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap();
    let run = |fields: Value, published: bool| {
        t.commands.run(
            &t.ctx,
            "translation.set",
            json!({"target_type": "page", "target_id": id, "lang": "en",
                   "fields": fields, "published": published}),
        )
    };
    let h = |s: &str| karb_core::translation::source_hash(s);
    // Only the title: the list items are still in Persian, so not publishable.
    let e = run(json!({"title": "Services"}), true).await.unwrap_err();
    assert_eq!(
        invalid(e),
        ("/published".to_owned(), "translation.incomplete".to_owned())
    );
    // A path whose hash matches no current item text is refused.
    let e = run(json!({"block:c1/items/title#0000000000000000": "x"}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/fields");
    let all = json!({
        "title": "Services", "block:c1/title": "Cards",
        format!("block:c1/items/title#{}", h("الف")): "A",
        format!("block:c1/items/body#{}", h("ب")): "B",
    });
    run(all, true).await.unwrap();
}

#[tokio::test]
async fn translated_text_must_fit_the_block_it_goes_into() {
    let t = setup(r#"["en"]"#).await;
    let long = "x".repeat(135);
    let e = t
        .set("en", json!({"block:h1/title": long}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/fields");
}

#[tokio::test]
async fn leaving_published_out_keeps_it() {
    let t = setup(r#"["en"]"#).await;
    let all = json!({"title": "Home", "block:h1/title": "Hello", "block:h1/subtitle": "World"});
    t.set("en", all, true).await.unwrap();
    t.commands
        .run(
            &t.ctx,
            "translation.set",
            json!({"target_type": "page", "target_id": t.page_id, "lang": "en",
                   "fields": {"title": "Home 2"}}),
        )
        .await
        .unwrap();
    let published: i64 =
        sqlx::query_scalar("SELECT published FROM translation WHERE target_id = ?")
            .bind(&t.page_id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(published, 1);
}

async fn make_post(t: &T, title: &str) -> String {
    let out = t
        .commands
        .run(
            &t.ctx,
            "post.create",
            json!({"data": {"slug": "first", "title": title, "body": "متن **نوشته**",
                   "published": true, "published_at": "2026-12-01T08:00:00.000Z"}}),
        )
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn set_post(t: &T, id: &str, fields: Value, published: bool) -> Result<Value, CommandError> {
    t.commands
        .run(
            &t.ctx,
            "translation.set",
            json!({"target_type": "post", "target_id": id, "lang": "en",
                   "fields": fields, "published": published}),
        )
        .await
}

#[tokio::test]
async fn a_post_is_translated_by_title_and_body() {
    let t = setup(r#"["en"]"#).await;
    let id = make_post(&t, "نخستین نوشته").await;
    // Title only: a draft is fine, publishing is not.
    set_post(&t, &id, json!({"title": "First post"}), false)
        .await
        .unwrap();
    let e = set_post(&t, &id, json!({}), true).await.unwrap_err();
    assert_eq!(
        invalid(e),
        ("/published".to_owned(), "translation.incomplete".to_owned())
    );
    set_post(&t, &id, json!({"body": "Text with **bold**"}), true)
        .await
        .unwrap();
    // A path that is not a field of a post is refused.
    let e = set_post(&t, &id, json!({"block:h1/title": "x"}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/fields");
}

#[tokio::test]
async fn a_post_title_must_fit_the_post() {
    let t = setup(r#"["en"]"#).await;
    let id = make_post(&t, "نوشته").await;
    let e = set_post(&t, &id, json!({"title": "x".repeat(201)}), false)
        .await
        .unwrap_err();
    assert_eq!(invalid(e).0, "/fields");
}

#[tokio::test]
async fn deleting_a_post_deletes_its_translations() {
    let t = setup(r#"["en"]"#).await;
    let id = make_post(&t, "نوشته").await;
    set_post(&t, &id, json!({"title": "Post"}), false)
        .await
        .unwrap();
    t.commands
        .run(&t.ctx, "post.delete", json!({"id": id, "version": 1}))
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM translation WHERE target_id = ?")
        .bind(&id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}
