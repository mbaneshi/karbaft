use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use karb_core::{db, eventlog};
use karb_site::changeset::{Changesets, Op};
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Arc<Commands>,
    changesets: Changesets,
    human: Ctx,
    agent: Ctx,
    page_id: String,
}

fn home() -> Value {
    karb_module_blocks::install();
    json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
            {"blocks": [{"id": "services", "type": "text", "props": {"markdown": "خدمات"}}]},
        ]}
    })
}

async fn setup() -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let changesets = Changesets::new(
        EntityStore::new(pool.clone(), Bus::new()),
        modules.entity("page"),
    );
    changesets.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    let agent = Actor {
        sub: format!("agent:{}", admin.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    let human = Ctx::system(admin);
    let out = commands
        .run(&human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    T {
        _dir: dir,
        pool,
        commands,
        changesets,
        human,
        agent: Ctx::system(agent),
        page_id: out["id"].as_str().unwrap().to_owned(),
    }
}

fn set_title(page_id: &str, version: i64, title: &str) -> Op {
    Op {
        command: "page.set_block".into(),
        input: json!({"page_id": page_id, "version": version, "block_id": "hero",
                      "props": {"title": title}}),
    }
}

async fn page_data(t: &T) -> (i64, Value) {
    let (v, d): (i64, String) = sqlx::query_as("SELECT version, data FROM site_page WHERE id = ?")
        .bind(&t.page_id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    (v, serde_json::from_str(&d).unwrap())
}

async fn status(t: &T, id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM changeset WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn approve(t: &T, ctx: &Ctx, id: &str) -> Result<Value, CommandError> {
    t.commands
        .run(ctx, "changeset.approve", json!({"id": id}))
        .await
}

#[tokio::test]
async fn propose_then_approve_applies_and_logs() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(
            &t.agent,
            "تیتر تازه",
            vec![set_title(&t.page_id, 1, "تیتر تازه")],
            None,
        )
        .await
        .unwrap();
    assert_eq!(status(&t, &id).await, "proposed");
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.changes.len(), 1);
    assert_eq!(view.changes[0].base_version, 1);
    assert_eq!(
        view.changes[0].after.doc.sections[0].blocks[0].props["title"],
        "تیتر تازه"
    );
    // Proposing changes nothing yet.
    assert_eq!(page_data(&t).await.0, 1);

    let out = approve(&t, &t.human, &id).await.unwrap();
    assert_eq!(out["status"], "applied");
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(
        data["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "تیتر تازه"
    );
    assert_eq!(status(&t, &id).await, "applied");
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert!(view.changes.is_empty());
    assert_eq!(view.decided_by.as_deref(), Some(t.human.actor.sub.as_str()));

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, actor_kind FROM event_log
         WHERE event IN ('changeset.proposed', 'page.updated', 'changeset.applied') ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    let rows: Vec<(&str, &str)> = rows.iter().map(|(e, k)| (e.as_str(), k.as_str())).collect();
    assert_eq!(
        rows,
        [
            ("changeset.proposed", "agent"),
            ("page.updated", "human"),
            ("changeset.applied", "human"),
        ]
    );
    let cause: Option<String> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'page.updated'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(
        cause,
        Some(format!("changeset:{id}")),
        "H0-3: why the approver's op ran"
    );
    let after: String =
        sqlx::query_scalar("SELECT after FROM event_log WHERE event = 'changeset.applied'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    let after: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(after["id"], id);
    assert_eq!(after["proposed_by"], t.agent.actor.sub);
    assert_eq!(after["results"][0]["version"], 2);
    let v = eventlog::verify(&t.pool).await.unwrap();
    assert_eq!(v.first_bad_seq, None);
}

#[tokio::test]
async fn approve_stale_applies_nothing() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(
            &t.agent,
            "s",
            vec![set_title(&t.page_id, 1, "از دستیار")],
            None,
        )
        .await
        .unwrap();
    let mut edited = home();
    edited["title"] = json!("ویرایش انسان");
    t.commands
        .run(
            &t.human,
            "page.update",
            json!({"id": t.page_id, "version": 1, "data": edited}),
        )
        .await
        .unwrap();
    let err = approve(&t, &t.human, &id).await.unwrap_err();
    assert_eq!(err.code(), "changeset.stale");
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(data["title"], "ویرایش انسان");
    assert_eq!(
        data["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "سلام"
    );
    assert_eq!(status(&t, &id).await, "proposed");
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert!(view.stale);
}

#[tokio::test]
async fn approve_twice_is_decided() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(&t.agent, "s", vec![set_title(&t.page_id, 1, "نو")], None)
        .await
        .unwrap();
    approve(&t, &t.human, &id).await.unwrap();
    let err = approve(&t, &t.human, &id).await.unwrap_err();
    assert_eq!(err.code(), "changeset.decided");
    let err = t
        .commands
        .run(&t.human, "changeset.reject", json!({"id": id}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "changeset.decided");
    let err = approve(&t, &t.human, "nope").await.unwrap_err();
    assert_eq!(err.code(), "changeset.not_found");
}

#[tokio::test]
async fn reject_marks_rejected_and_logs() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(&t.agent, "s", vec![set_title(&t.page_id, 1, "نو")], None)
        .await
        .unwrap();
    t.commands
        .run(&t.human, "changeset.reject", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(status(&t, &id).await, "rejected");
    assert_eq!(page_data(&t).await.0, 1);
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event_log WHERE event = 'changeset.rejected'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(n, 1);
    let listed = t.changesets.list(Some("proposed")).await.unwrap();
    assert!(listed.is_empty());
    let listed = t.changesets.list(None).await.unwrap();
    assert_eq!(listed.len(), 1);
}

#[tokio::test]
async fn agent_cannot_approve() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(&t.agent, "s", vec![set_title(&t.page_id, 1, "نو")], None)
        .await
        .unwrap();
    for name in ["changeset.approve", "changeset.reject"] {
        let err = t
            .commands
            .run(&t.agent, name, json!({"id": id}))
            .await
            .unwrap_err();
        assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
    }
    assert_eq!(status(&t, &id).await, "proposed");
}

#[tokio::test]
async fn propose_rejects_invalid_op() {
    let t = setup().await;
    let mut op = set_title(&t.page_id, 1, "نو");
    op.input["block_id"] = json!("nope");
    let err = t
        .changesets
        .simulate(std::slice::from_ref(&op))
        .await
        .unwrap_err();
    assert_eq!(err.op, 0);
    assert_eq!(
        err.errors.codes.get("/block_id").map(String::as_str),
        Some("block.not_found")
    );
    let err = t
        .changesets
        .propose(&t.agent, "s", vec![op], None)
        .await
        .unwrap_err();
    let CommandError::Invalid(errors) = err else {
        panic!("{err:?}")
    };
    assert_eq!(
        errors
            .codes
            .get("/ops/0/input/block_id")
            .map(String::as_str),
        Some("block.not_found")
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM changeset")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn simulate_chains_ops_on_same_page() {
    let t = setup().await;
    let ops = vec![
        Op {
            command: "page.add_block".into(),
            input: json!({"page_id": t.page_id, "version": 1, "after": "services",
                          "block": {"id": "contact", "type": "form", "props": {"target": "lead"}}}),
        },
        Op {
            command: "page.set_block".into(),
            input: json!({"page_id": t.page_id, "version": 2, "block_id": "contact",
                          "props": {"title": "تماس با ما"}}),
        },
    ];
    let sim = t.changesets.simulate(&ops).await.unwrap();
    assert_eq!(sim.pages.len(), 1);
    let change = &sim.pages[0];
    assert_eq!(change.base_version, 1);
    assert_eq!(change.slug, "home");
    assert_eq!(change.before.as_ref().unwrap().doc.sections.len(), 2);
    let added = &change.after.doc.sections[2].blocks[0];
    assert_eq!(added.id, "contact");
    assert_eq!(added.props["title"], "تماس با ما");

    // A second op carrying the first op's version would conflict on approval.
    let mut stale = ops.clone();
    stale[1].input["version"] = json!(1);
    let err = t.changesets.simulate(&stale).await.unwrap_err();
    assert_eq!(err.op, 1);
    assert_eq!(
        err.errors.codes.get("/version").map(String::as_str),
        Some("entity.conflict")
    );

    // The whole chain applies on approval.
    let id = t
        .changesets
        .propose(&t.agent, "s", ops, None)
        .await
        .unwrap();
    approve(&t, &t.human, &id).await.unwrap();
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 3);
    assert_eq!(
        data["doc"]["sections"][2]["blocks"][0]["props"]["title"],
        "تماس با ما"
    );
}

#[tokio::test]
async fn simulate_refuses_ops_it_cannot_preview() {
    let t = setup().await;
    // Only the page ops the preview replays can be queued: anything else
    // would be approved unseen.
    for (command, input) in [
        (
            "post.create",
            json!({"data": {"slug": "x", "title": "نوشته", "body": "متن", "published": false}}),
        ),
        (
            "settings.update",
            json!({"group": "site", "version": 0, "value": {}}),
        ),
        ("page.delete", json!({"id": "x", "version": 1})),
        (
            "modules.set_enabled",
            json!({"module": "faq", "enabled": false}),
        ),
        ("no.such", json!({})),
        ("changeset.approve", json!({})),
    ] {
        let op = Op {
            command: command.into(),
            input,
        };
        let err = t
            .changesets
            .simulate(std::slice::from_ref(&op))
            .await
            .unwrap_err();
        assert_eq!(err.op, 0);
        assert_eq!(
            err.errors.codes.get("/command").map(String::as_str),
            Some("command.forbidden"),
            "{command}: {err:?}"
        );
        assert!(
            t.changesets
                .propose(&t.agent, "s", vec![op], None)
                .await
                .is_err(),
            "{command}"
        );
    }
}

// Change (UI primitives stage 2b, #670): a page change is one op.

fn change(page_id: &str, version: i64, ops: Value) -> Op {
    Op {
        command: "page.change".into(),
        input: json!({"page_id": page_id, "version": version, "ops": ops}),
    }
}

fn block_ids(page: &Value) -> Vec<String> {
    let doc = page["doc"]["sections"].as_array().unwrap();
    doc.iter()
        .flat_map(|s| s["blocks"].as_array().unwrap())
        .map(|b| b["id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_page_change_previews_and_applies_as_one_op() {
    let t = setup().await;
    let op = change(
        &t.page_id,
        1,
        json!([
            {"op": "add", "parent": "section-2", "after": "services",
             "node": {"id": "footer", "type": "text", "props": {"markdown": "پایان"}}},
            {"op": "move", "id": "hero", "parent": "section-2", "after": "services"},
            {"op": "remove", "id": "footer"}
        ]),
    );
    let id = t
        .changesets
        .propose(&t.agent, "جابه‌جایی", vec![op], None)
        .await
        .unwrap();
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.changes.len(), 1);
    let after = serde_json::to_value(&view.changes[0].after).unwrap();
    assert_eq!(block_ids(&after), ["services", "hero"]);
    approve(&t, &t.human, &id).await.unwrap();
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(data["doc"], after["doc"], "stored == simulated after");
    let applied: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'changeset.applied'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(applied, 1);
}

#[tokio::test]
async fn a_stored_set_block_changeset_still_previews_and_applies() {
    let t = setup().await;
    // A row as a changeset made before this stage stored it.
    let ops = json!([{"command": "page.set_block", "input": {"page_id": t.page_id,
        "version": 1, "block_id": "hero", "props": {"title": "قدیمی"}}}]);
    sqlx::query(
        "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, created_at)
         VALUES ('old-1', 'proposed', 'قدیمی', ?, ?, ?, '2026-12-01T00:00:00Z')",
    )
    .bind(ops.to_string())
    .bind(json!({&t.page_id: 1}).to_string())
    .bind(&t.agent.actor.sub)
    .execute(&t.pool)
    .await
    .unwrap();
    let view = t.changesets.get("old-1").await.unwrap().unwrap();
    assert_eq!(
        view.changes[0].after.doc.sections[0].blocks[0].props["title"],
        "قدیمی"
    );
    approve(&t, &t.human, "old-1").await.unwrap();
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(
        data["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "قدیمی"
    );
}

#[tokio::test]
async fn a_page_change_that_takes_a_used_slug_is_refused() {
    let t = setup().await;
    let mut about = home();
    about["slug"] = json!("about");
    t.commands
        .run(&t.human, "page.create", json!({"data": about}))
        .await
        .unwrap();
    let op = Op {
        command: "page.change".into(),
        input: json!({"page_id": t.page_id, "version": 1, "ops": [],
                      "page": {"slug": "about"}}),
    };
    let err = t
        .changesets
        .simulate(std::slice::from_ref(&op))
        .await
        .unwrap_err();
    assert_eq!(err.op, 0);
    assert_eq!(
        err.errors.codes.get("/page/slug").map(String::as_str),
        Some("slug.taken"),
        "{err:?}"
    );
}

// The page builder's switch (UI primitives stage 5b-2, #670).

async fn layout_switch(t: &T, on: bool) {
    // As `settings.update` of the `layout` group stores it.
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('layout', ?, 1)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(json!({"enabled": on}).to_string())
    .execute(&t.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn a_changeset_with_a_container_is_refused_while_the_switch_is_off() {
    let t = setup().await;
    let op = change(
        &t.page_id,
        1,
        json!([{"op": "add", "parent": "section-2", "after": "services",
                "node": {"id": "b1", "type": "box", "props": {}, "children": [
                    {"id": "h1", "type": "heading", "props": {"text": "تیتر"}}]}}]),
    );
    let err = t
        .changesets
        .propose(&t.agent, "کادر", vec![op.clone()], None)
        .await
        .unwrap_err();
    let CommandError::Invalid(errors) = err else {
        panic!("{err:?}")
    };
    assert_eq!(
        errors
            .codes
            .get("/ops/0/input/ops/0/node/type")
            .map(String::as_str),
        Some("layout.off"),
        "{errors:?}"
    );
    layout_switch(&t, true).await;
    let id = t
        .changesets
        .propose(&t.agent, "کادر", vec![op], None)
        .await
        .unwrap();
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    let after = serde_json::to_value(&view.changes[0].after).unwrap();
    assert_eq!(block_ids(&after), ["hero", "services", "b1"]);
    approve(&t, &t.human, &id).await.unwrap();
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(data["doc"], after["doc"], "stored == simulated after");
}

#[tokio::test]
async fn approval_reads_the_switch_again() {
    // Proposed while on, approved after it was turned off: refused, nothing written.
    let t = setup().await;
    layout_switch(&t, true).await;
    let op = change(
        &t.page_id,
        1,
        json!([{"op": "wrap", "ids": ["services"],
                "node": {"id": "s1", "type": "stack", "props": {}}}]),
    );
    let id = t
        .changesets
        .propose(&t.agent, "پشته", vec![op], None)
        .await
        .unwrap();
    layout_switch(&t, false).await;
    assert!(approve(&t, &t.human, &id).await.is_err());
    assert_eq!(page_data(&t).await.0, 1);
}

// Pieces in a changeset (UI primitives stage 5c-2, #670).

/// The piece tests replace the process-wide library from their own
/// database, so they run one at a time; each uses its own type name.
static LIB: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn piece(type_: &str) -> Value {
    json!({
        "type": type_, "version": 1, "label": "کادر تیتر", "region": "page",
        "schema": {"type": "object", "additionalProperties": false, "required": ["title"],
            "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "عنوان"}}},
        "variants": [{"id": "plain", "label": "ساده", "body":
            {"id": "box", "type": "box", "props": {}, "children": [
                {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 3}}]}}],
        "fixtures": [{"title": "نمونه"}]
    })
}

fn save_op(piece: Value, base: u32) -> Op {
    Op {
        command: "composition.save".into(),
        input: json!({"piece": piece, "base_version": base}),
    }
}

fn place_op(page_id: &str, version: i64, type_: &str) -> Op {
    change(
        page_id,
        version,
        json!([{"op": "add", "parent": "section-2", "after": "services",
                "node": {"id": "pc1", "type": type_, "version": 1,
                         "props": {"title": "قیمت"}}}]),
    )
}

async fn rows(t: &T, type_: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM site_composition WHERE json_extract(data, '$.type') = ?",
    )
    .bind(type_)
    .fetch_one(&t.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_changeset_saves_a_piece_and_places_it() {
    let _one = LIB.lock().await;
    let t = setup().await;
    karb_core::site::library::load(&t.pool).await.unwrap();
    layout_switch(&t, true).await;
    let ty = "lib_cs_saved";
    let ops = vec![save_op(piece(ty), 0), place_op(&t.page_id, 1, ty)];
    let id = t
        .changesets
        .propose(&t.agent, "قطعهٔ تازه", ops, None)
        .await
        .unwrap();
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.pieces.len(), 1, "the card sees the piece");
    assert_eq!(
        (view.pieces[0].type_.as_str(), view.pieces[0].version),
        (ty, 1)
    );
    let after = serde_json::to_value(&view.changes[0].after).unwrap();
    assert_eq!(block_ids(&after), ["hero", "services", "pc1"]);
    assert_eq!(rows(&t, ty).await, 0, "nothing written before approval");
    assert!(karb_core::site::composition::piece(ty, 1).is_none());
    approve(&t, &t.human, &id).await.unwrap();
    assert_eq!(rows(&t, ty).await, 1);
    assert!(karb_core::site::composition::piece(ty, 1).is_some());
    let (version, data) = page_data(&t).await;
    assert_eq!(version, 2);
    assert_eq!(data["doc"]["sections"][1]["blocks"][1]["version"], 1);
}

#[tokio::test]
async fn a_changeset_with_a_bad_piece_is_refused_at_its_op() {
    let _one = LIB.lock().await;
    let t = setup().await;
    karb_core::site::library::load(&t.pool).await.unwrap();
    layout_switch(&t, true).await;
    let mut bad = piece("lib_cs_bad");
    bad["variants"][0]["body"]["type"] = json!("marquee");
    let err = t.changesets.simulate(&[save_op(bad, 0)]).await.unwrap_err();
    assert_eq!(err.op, 0);
    assert!(
        err.errors
            .codes
            .iter()
            .any(|(p, c)| p.starts_with("/piece/variants/0/body") && c == "block.unknown"),
        "{err:?}"
    );
    // A stale base and the switch off are refused at the op too.
    let err = t
        .changesets
        .simulate(&[save_op(piece("lib_cs_bad"), 3)])
        .await
        .unwrap_err();
    assert_eq!(
        err.errors.codes.get("/base_version").map(String::as_str),
        Some("entity.conflict")
    );
    layout_switch(&t, false).await;
    let err = t
        .changesets
        .simulate(&[save_op(piece("lib_cs_bad"), 0)])
        .await
        .unwrap_err();
    assert_eq!(
        err.errors.codes.get("/piece").map(String::as_str),
        Some("layout.off")
    );
}

#[tokio::test]
async fn the_overlay_never_outlives_its_call() {
    let _one = LIB.lock().await;
    let t = setup().await;
    karb_core::site::library::load(&t.pool).await.unwrap();
    layout_switch(&t, true).await;
    let ty = "lib_cs_overlay";
    let ops = vec![save_op(piece(ty), 0), place_op(&t.page_id, 1, ty)];
    let id = t
        .changesets
        .propose(&t.agent, "قطعه", ops, None)
        .await
        .unwrap();
    assert!(karb_core::site::composition::piece(ty, 1).is_none());
    t.changesets.get(&id).await.unwrap().unwrap();
    assert!(karb_core::site::composition::piece(ty, 1).is_none());
    // The page moves on: the approval fails as stale; nothing is left behind.
    t.commands
        .run(
            &t.human,
            "page.set_block",
            json!({"page_id": t.page_id, "version": 1, "block_id": "hero",
                   "props": {"title": "دیگر"}}),
        )
        .await
        .unwrap();
    assert!(approve(&t, &t.human, &id).await.is_err());
    assert!(karb_core::site::composition::piece(ty, 1).is_none());
    assert_eq!(rows(&t, ty).await, 0);
    // Refused at approval (the switch was turned off since): the registry
    // does not keep the piece.
    let ops = vec![save_op(piece(ty), 0), place_op(&t.page_id, 2, ty)];
    let id = t
        .changesets
        .propose(&t.agent, "قطعه", ops, None)
        .await
        .unwrap();
    layout_switch(&t, false).await;
    assert!(approve(&t, &t.human, &id).await.is_err());
    assert!(karb_core::site::composition::piece(ty, 1).is_none());
    assert_eq!(rows(&t, ty).await, 0);
}

#[tokio::test]
async fn approval_reads_the_library_again() {
    let _one = LIB.lock().await;
    let t = setup().await;
    karb_core::site::library::load(&t.pool).await.unwrap();
    layout_switch(&t, true).await;
    let ty = "lib_cs_removed";
    t.commands
        .run(
            &t.human,
            "composition.save",
            json!({"piece": piece(ty), "base_version": 0}),
        )
        .await
        .unwrap();
    let id = t
        .changesets
        .propose(&t.agent, "قطعه", vec![place_op(&t.page_id, 1, ty)], None)
        .await
        .unwrap();
    t.commands
        .run(
            &t.human,
            "composition.remove",
            json!({"type": ty, "version": 1}),
        )
        .await
        .unwrap();
    assert!(approve(&t, &t.human, &id).await.is_err());
    assert_eq!(page_data(&t).await.0, 1);
}
