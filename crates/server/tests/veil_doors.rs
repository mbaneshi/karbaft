//! The three ways past the veil refusal, or into it without a reason: a piece
//! detached onto a page, a proposal, and a pack (`UI_ENGINE.md` point 11).

use karb_core::auth::create_user;
use karb_core::capability::Capabilities;
use karb_core::changeset::Op;
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_app_with};
use karb_server::pack;
use serde_json::{Value, json};

struct T {
    _dir: tempfile::TempDir,
    s: AppState,
    owner: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, s) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let password = format!(
        "pw-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
    );
    let owner = Ctx::system(
        create_user(&s.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let t = T {
        _dir: dir,
        s,
        owner,
    };
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    t.run("settings.update", on).await.unwrap();
    t
}

fn picture(id: &str, veil: &str) -> Value {
    json!({"id": id, "type": "box", "props": {"backdrop": "/media/01A"},
        "style": {"surface": "inverse", "scrim": veil}, "children": []})
}

fn doc(blocks: Value) -> Value {
    json!({"slug": "a", "title": "a", "published": false, "doc": {"sections": [{"id": "s1", "blocks": blocks}]}})
}

impl T {
    async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        self.s.commands.run(&self.owner, name, input).await
    }

    /// A page holding one use of a piece whose picture box has the soft veil,
    /// as the editor itself set it until now.
    async fn page_with_piece(&self) -> String {
        let piece = json!({
            "type": "lib_veiled_panel", "version": 1, "label": "کادر تصویر", "region": "page",
            "description": "A picture panel.",
            "schema": {"type": "object", "additionalProperties": false, "properties": {}},
            "variants": [{"id": "plain", "label": "ساده", "body": picture("picture", "soft")}],
            "slots": [], "fixtures": [{}]
        });
        self.run(
            "composition.save",
            json!({"piece": piece, "base_version": 0}),
        )
        .await
        .unwrap();
        let page =
            doc(json!([{"id": "use1", "type": "lib_veiled_panel", "version": 1, "props": {}}]));
        let out = self
            .run("page.create", json!({"data": page}))
            .await
            .unwrap();
        out["id"].as_str().unwrap().to_owned()
    }

    async fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&self.s.pool)
            .await
            .unwrap()
    }
}

fn contrast(r: Result<Value, CommandError>) -> Vec<(String, String)> {
    match r {
        Err(CommandError::Invalid(e)) => e.codes.into_iter().collect(),
        other => panic!("not refused: {other:?}"),
    }
}

#[tokio::test]
async fn a_detached_piece_keeps_the_veil_it_already_showed() {
    let t = setup().await;
    let id = t.page_with_piece().await;
    let detach = json!({"op": "detach", "id": "use1"});
    let and_a_new_one =
        json!([detach, {"op": "add", "parent": "s1", "node": picture("p2", "soft")}]);
    let codes = contrast(
        t.run(
            "page.change",
            json!({"page_id": id, "version": 1, "ops": and_a_new_one}),
        )
        .await,
    );
    assert_eq!(codes.len(), 1, "only the new box: {codes:?}");
    assert!(codes[0].0.ends_with("/blocks/1/style/scrim"), "{codes:?}");
    t.run(
        "page.change",
        json!({"page_id": id, "version": 1, "ops": [detach]}),
    )
    .await
    .expect("what the page already showed");
}

#[tokio::test]
async fn a_proposal_is_measured_when_it_is_made() {
    let t = setup().await;
    let page = doc(json!([{"id": "h", "type": "heading", "props": {"text": "t", "level": 2}}]));
    let out = t.run("page.create", json!({"data": page})).await.unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    let add = |veil: &str| Op {
        command: "page.change".into(),
        input: json!({"page_id": id, "version": 1,
            "ops": [{"op": "add", "parent": "s1", "node": picture("p", veil)}]}),
    };
    let codes = contrast(
        t.s.changesets
            .propose(&t.owner, "a picture", vec![add("soft")], None)
            .await
            .map(Value::String),
    );
    assert_eq!(codes[0].1, "contrast.use.strong", "{codes:?}");
    assert_eq!(t.count("changeset").await, 0);

    // One that was waiting before the update: the card still shows it, and
    // approving says which box.
    let waiting =
        t.s.changesets
            .propose(&t.owner, "a picture", vec![add("strong")], None)
            .await
            .unwrap();
    sqlx::query("UPDATE changeset SET ops = replace(ops, '\"strong\"', '\"soft\"') WHERE id = ?")
        .bind(&waiting)
        .execute(&t.s.pool)
        .await
        .unwrap();
    let view = t.s.changesets.get(&waiting).await.unwrap().unwrap();
    assert_eq!(view.changes.len(), 1, "the card lost its preview");
    let codes = contrast(t.run("changeset.approve", json!({"id": waiting})).await);
    assert_eq!(
        codes[0].0,
        "/ops/0/input/data/doc/sections/0/blocks/0/style/scrim"
    );
}

#[tokio::test]
async fn a_pack_with_an_unreadable_veil_writes_nothing() {
    let t = setup().await;
    let mut pro = pack::by_name("professional").unwrap();
    pro.modules = None;
    pro.pages = vec![serde_json::from_value(doc(json!([picture("p", "soft")]))).unwrap()];
    for dry_run in [true, false] {
        let err = pack::apply(&t.s, &pro, &pack::PackVars::default(), dry_run)
            .await
            .map(|_| ())
            .expect_err("applied")
            .to_string();
        assert!(err.contains("contrast.use.strong"), "{err}");
    }
    let (_, theme) = t.s.settings.get("theme").await.unwrap();
    assert_eq!(theme, 0);
    assert_eq!(t.count("site_page").await, 0);
}
