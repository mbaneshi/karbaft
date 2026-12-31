//! Change: one list of operations on a page tree, applied and checked on the
//! server (UI primitives stage 2b, #670;
//! `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md`).

use karb_core::command::FieldErrors;
use karb_core::sdk::{PageFuture, Read};
use karb_core::site::change::{
    ApplyRules, ChangeOp, KINDS, PageFields, TreeRules, apply, apply_tree, apply_tree_with,
    apply_with,
};
use karb_core::site::node::{self, Node, ROOT_ID};
use karb_core::site::source::{self, SourceDecl, SourceQuery};
use karb_core::site::{Page, PageDoc};
use karb_core::site::{action, composition};
use serde_json::{Value, json};
use std::path::Path;

fn fixture() -> Value {
    karb_module_blocks::install();
    hero_twin();
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/page_ops.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    for piece in f["pieces"].as_array().into_iter().flatten() {
        let piece = serde_json::from_value(piece.clone()).unwrap();
        composition::install(composition::PieceOwner::Module("t".into()), piece).unwrap();
    }
    f
}

fn page(doc: &Value) -> Page {
    serde_json::from_value(json!({"slug": "p", "title": "t", "published": true, "doc": doc}))
        .unwrap()
}

fn ops(v: Value) -> Vec<ChangeOp> {
    serde_json::from_value(v).unwrap()
}

fn codes(e: FieldErrors) -> Vec<(String, String)> {
    e.codes.into_iter().collect()
}

fn one(p: &str, code: &str) -> Vec<(String, String)> {
    vec![(p.to_owned(), code.to_owned())]
}

/// Three sections: a hero; two texts (muted band); a closing text.
fn home() -> Page {
    karb_module_blocks::install();
    page(&json!({"sections": [
        {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        {"band": "muted", "blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
            {"id": "t2", "type": "text", "props": {"markdown": "دو"}}]},
        {"blocks": [{"id": "tail", "type": "text", "props": {"markdown": "پایان"}}]}
    ]}))
}

/// A stand-in for the server's `site.posts` (same name, record, fields and
/// limits; a read that returns nothing), so the end check knows the source.
fn stand_in_posts() {
    fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
        Box::pin(async { Ok(json!([])) })
    }
    source::register(
        "site",
        SourceDecl {
            name: "site.posts",
            record: "post",
            label: "نوشته‌های وبلاگ",
            key: "posts",
            fields: &["slug", "title", "body", "published_at"],
            filters: &[],
            max_limit: 12,
            read: nothing,
        },
    )
    .unwrap();
    // And a stand-in for the leads module's intake record, so an action
    // naming `lead.intake` is known.
    let fields = ["name", "phone", "message", "consent", "page"].map(String::from);
    action::register_intake("lead", "سرنخ", &fields);
}

fn err(p: &Page, v: Value) -> Vec<(String, String)> {
    codes(apply(p, &ops(v), None).unwrap_err())
}

#[test]
fn every_shared_case_applies() {
    stand_in_posts();
    let f = fixture();
    let cases = f["cases"].as_array().unwrap();
    assert!(cases.len() >= 19, "{} cases", cases.len());
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let list: Vec<ChangeOp> = serde_json::from_value(case["ops"].clone())
            .unwrap_or_else(|e| panic!("{name}: ops do not parse: {e}"));
        // The cases are about what operations do; the switch has its own test.
        let on = ApplyRules { layout: true };
        let got = apply_with(&page(&case["before"]), &list, None, on)
            .unwrap_or_else(|e| panic!("{name}: {:?}", e.codes));
        assert_eq!(
            got.doc.to_node(),
            page(&case["after"]).doc.to_node(),
            "{name}"
        );
    }
}

#[test]
fn the_kinds_are_the_shared_kinds() {
    let kinds: Vec<String> = serde_json::from_value(fixture()["kinds"].clone()).unwrap();
    assert_eq!(kinds, KINDS);
}

#[test]
fn every_kind_has_a_case() {
    let f = fixture();
    for kind in KINDS {
        let used = f["cases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["ops"].as_array().unwrap().iter().any(|o| o["op"] == kind));
        assert!(used, "no case uses {kind}");
    }
}

#[test]
fn derived_ids_match_the_shared_cases() {
    for case in fixture()["ids"].as_array().unwrap() {
        let doc: PageDoc = serde_json::from_value(case["doc"].clone()).unwrap();
        let want: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
        assert_eq!(node::section_ids(&doc), want, "{}", case["name"]);
    }
}

#[test]
fn add_after_none_is_first() {
    let out = apply(
        &home(),
        &ops(json!([{"op": "add", "parent": "section-2", "after": null,
            "node": {"id": "n1", "type": "text", "props": {"markdown": "نو"}}}])),
        None,
    )
    .unwrap();
    let ids: Vec<&str> = out.doc.sections[1]
        .blocks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(ids, ["n1", "t1", "t2"]);
}

fn boxed(id: &str, children: Vec<Node>) -> Node {
    Node {
        id: id.into(),
        type_: "box".into(),
        variant: None,
        props: json!({}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children,
    }
}

#[test]
fn a_move_four_levels_down_works() {
    // root > a > b > c, and x at the root: four levels, built by hand
    // because page_accepts takes only today's two.
    let mut root = boxed(
        ROOT_ID,
        vec![
            boxed("a", vec![boxed("b", vec![boxed("c", vec![])])]),
            boxed("x", vec![]),
        ],
    );
    root.type_ = "page".into();
    let out = apply_tree(
        &root,
        &ops(json!([{"op": "move", "id": "x", "parent": "c", "after": null}])),
        &|_, _| true,
        &|_, _| false,
    )
    .unwrap();
    let (path, _) = out.find("x").unwrap();
    assert_eq!(path, vec![0, 0, 0, 0]);
    assert_eq!(out.children.len(), 1);
    // the input is untouched
    assert_eq!(root.children.len(), 2);
}

#[test]
fn the_errors_name_the_op() {
    let h = home();
    let set = json!({"op": "set", "id": "hero", "props": {"title": "x"}});
    assert_eq!(
        err(&h, json!([set, {"op": "remove", "id": "nope"}])),
        one("/ops/1/id", "node.not_found")
    );
    assert_eq!(
        err(&h, json!([{"op": "remove", "id": ""}])),
        one("/ops/0/id", "node.root")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "", "after": null,
                "node": {"id": "h2", "type": "hero", "props": {"title": "x"}}}])
        ),
        one("/ops/0/parent", "node.parent")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "section-1", "parent": "section-1", "after": null}])
        ),
        one("/ops/0/parent", "node.cycle")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "hero"}])
        ),
        one("/ops/0/after", "node.after")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "t1"}])
        ),
        one("/ops/0/after", "node.after")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "t1", "type": "text", "props": {"markdown": "x"}}}])
        ),
        one("/ops/0/node/id", "node.taken")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "Bad_Id", "type": "text", "props": {"markdown": "x"}}}])
        ),
        one("/ops/0/node/id", "node.id")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "variant", "id": "section-1", "variant": "x"}])
        ),
        one("/ops/0/variant", "node.variant")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "hero", "style": {"gap": "m"}}])
        ),
        one("/ops/0/style", "style.not_allowed")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"blur": "m"}}])
        ),
        one("/ops/0/style/blur", "style.unknown")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"surface": "neon"}}])
        ),
        one("/ops/0/style", "style.value")
    );
    assert_eq!(
        err(&h, json!([{"op": "set", "id": "hero", "props": "title"}])),
        one("/ops/0/props", "type")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "bind": {}}}])
        ),
        one("/ops/0/node", "node.bind")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "on": {}}}])
        ),
        one("/ops/0/node", "node.on")
    );
}

#[test]
fn the_end_check_reports_page_pointers() {
    let h = home();
    assert_eq!(
        err(
            &h,
            json!([{"op": "set", "id": "hero", "props": {"title": ""}}])
        ),
        one("/doc/sections/0/blocks/0/props/title", "minLength")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "variant", "id": "hero", "variant": "nope"}])
        ),
        one("/doc/sections/0/blocks/0/variant", "block.variant")
    );
}

#[test]
fn a_props_change_stores_the_page_exactly_as_before() {
    karb_module_blocks::install();
    // Today's pack files, frozen before the packs moved to version 2 (stage
    // 5d-2): the stored pages this test means.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../server/tests/fixtures/packs-before-stage5/dental/pack.json");
    let pack: Value = serde_json::from_str(&std::fs::read_to_string(root).unwrap()).unwrap();
    let home: Page = serde_json::from_value(pack["pages"][0].clone()).unwrap();
    let first = home.doc.blocks().next().unwrap().id.clone();
    let before = serde_json::to_value(&home).unwrap();
    let out = apply(
        &home,
        &ops(json!([{"op": "set", "id": first, "props": {}}])),
        None,
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&out).unwrap(), before);
    assert!(
        out.doc.sections.iter().all(|s| s.id.is_none()),
        "no section id is written"
    );
}

#[test]
fn fields_change_with_the_operations() {
    let fields = PageFields {
        title: Some("عنوان نو".into()),
        slug: None,
        published: Some(false),
    };
    let out = apply(&home(), &[], Some(&fields)).unwrap();
    assert_eq!((out.title.as_str(), out.published), ("عنوان نو", false));
    assert_eq!(out.slug, "p");
    let bad = PageFields {
        slug: Some("admin".into()),
        ..PageFields::default()
    };
    assert_eq!(
        codes(apply(&home(), &[], Some(&bad)).unwrap_err()),
        one("/slug", "slug")
    );
}

#[test]
fn the_tree_is_left_unchanged_on_error() {
    let h = home();
    let copy = h.clone();
    let list = ops(json!([
        {"op": "remove", "id": "t1"},
        {"op": "remove", "id": "nope"}
    ]));
    assert!(apply(&h, &list, None).is_err());
    assert_eq!(h, copy);
}

// The command, through the module registry (as site_edit.rs sets up).

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    admin: Ctx,
    reader: Ctx,
    id: String,
}

/// A password made at run time from the process id and the clock: nothing
/// in it is a constant, so no literal reaches the password argument.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("{}{nanos}", std::process::id())
}

async fn setup() -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &password(), "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('role-viewer', 'viewer', '[\"page:read\"]')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let reader = create_user(&pool, "viewer", &password(), "viewer")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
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
    let admin = Ctx::system(admin);
    let out = commands
        .run(
            &admin,
            "page.create",
            json!({"data": serde_json::to_value(home()).unwrap()}),
        )
        .await
        .unwrap();
    T {
        _dir: dir,
        pool,
        commands,
        admin,
        reader: Ctx::system(reader),
        id: out["id"].as_str().unwrap().to_owned(),
    }
}

fn move_and_remove(id: &str, version: i64) -> Value {
    json!({"page_id": id, "version": version, "ops": [
        {"op": "move", "id": "tail", "parent": "section-1", "after": null},
        {"op": "remove", "id": "t2"}
    ]})
}

#[tokio::test]
async fn page_change_saves_one_version_and_one_revision() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "page.change", move_and_remove(&t.id, 1))
        .await
        .unwrap();
    assert_eq!(out, json!({"id": t.id, "version": 2}));
    let data: String = sqlx::query_scalar("SELECT data FROM site_page WHERE id = ?")
        .bind(&t.id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let stored: Page = serde_json::from_str(&data).unwrap();
    let ids: Vec<&str> = stored.doc.blocks().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["tail", "hero", "t1"]);
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'page' AND entity_id = ? ORDER BY seq",
    )
    .bind(&t.id)
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(events, ["page.created", "page.updated"]);
}

#[tokio::test]
async fn page_change_conflicts_on_a_stale_version() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "page.change", move_and_remove(&t.id, 1))
        .await
        .unwrap();
    let again = json!({"page_id": t.id, "version": 1, "ops": [
        {"op": "set", "id": "hero", "props": {"title": "نو"}}]});
    let err = t
        .commands
        .run(&t.admin, "page.change", again)
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.conflict", "{err:?}");
}

#[tokio::test]
async fn a_malformed_operation_is_named_by_its_place_in_the_list() {
    let t = setup().await;
    let run = async |ops: Value| {
        let input = json!({"page_id": t.id, "version": 1, "ops": ops});
        let err = t
            .commands
            .run(&t.admin, "page.change", input)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "validation.failed", "{err:?}");
        format!("{err:?}")
    };
    // The third operation lacks `parent`: the error says which one and what.
    let msg = run(json!([
        {"op": "remove", "id": "t2"},
        {"op": "set", "id": "hero", "props": {"title": "نو"}},
        {"op": "move", "id": "tail"}
    ]))
    .await;
    assert!(msg.contains("ops[2]") && msg.contains("parent"), "{msg}");
    let msg = run(json!([{"op": "paint", "id": "hero"}])).await;
    assert!(msg.contains("ops[0]") && msg.contains("paint"), "{msg}");
    let msg = run(json!([{"op": "remove", "id": "t2"}, "remove t1"])).await;
    assert!(msg.contains("ops[1]"), "{msg}");
    // Not a list at all.
    let msg = run(json!({"op": "remove", "id": "t2"})).await;
    assert!(msg.contains("ops: expected a list of operations"), "{msg}");
    // Nothing was saved.
    let v: i64 = sqlx::query_scalar("SELECT version FROM site_page WHERE id = ?")
        .bind(&t.id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(v, 1);
}

#[tokio::test]
async fn page_change_needs_page_write() {
    let t = setup().await;
    let err = t
        .commands
        .run(&t.reader, "page.change", move_and_remove(&t.id, 1))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
}

/// Follows a local `$ref` ("#/$defs/X") inside `root`.
fn resolve<'a>(root: &'a Value, v: &'a Value) -> &'a Value {
    match v["$ref"].as_str() {
        Some(r) => root
            .pointer(r.trim_start_matches('#'))
            .unwrap_or_else(|| panic!("no {r}")),
        None => v,
    }
}

/// The `op` tags of the ops list in a command's input schema.
pub fn op_tags(schema: &Value) -> Vec<String> {
    let ops = &schema["properties"]["ops"];
    let item = resolve(schema, &ops["items"]);
    item["oneOf"]
        .as_array()
        .unwrap_or_else(|| panic!("ops.items has no oneOf: {item}"))
        .iter()
        .map(|v| {
            resolve(schema, v)["properties"]["op"]["const"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[tokio::test]
async fn page_change_schema_lists_the_kinds_and_the_catalogue() {
    let t = setup().await;
    let list = t.commands.list_for(&t.admin.actor);
    let cmd = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "page.change")
        .expect("page.change is listed");
    let schema = &cmd["input_schema"];
    assert_eq!(op_tags(schema), KINDS);
    let types: Vec<&str> = schema["properties"]["ops"]["x-blocks"]
        .as_array()
        .expect("x-blocks on ops")
        .iter()
        .map(|b| b["type"].as_str().unwrap())
        .collect();
    // A block that is only read in this release is not offered to whoever
    // changes a page (`server/tests/only_read.rs`).
    use karb_core::site::node::{LOOK_BLOCKS, writes_look};
    for b in karb_core::site::builtin_blocks() {
        let read_only = !writes_look() && LOOK_BLOCKS.contains(&b.type_);
        if b.slot == karb_core::site::Slot::Page {
            assert_eq!(types.contains(&b.type_), !read_only, "{}", b.type_);
        }
    }
    assert!(schema["properties"]["ops"]["x-block-groups"].is_array());
}

#[test]
fn style_ops_set_and_clear_steps() {
    let h = home();
    let style = |id: &str, style: Value| ops(json!([{"op": "style", "id": id, "style": style}]));
    let set = apply(&h, &style("section-1", json!({"gap": "l"})), None).unwrap();
    assert_eq!(
        set.doc.sections[0].gap,
        Some(karb_core::theme::scale::SpaceStep::L)
    );
    let cleared = apply(&set, &style("section-1", json!({"gap": null})), None).unwrap();
    assert_eq!(cleared.doc.sections[0].gap, None);
    assert_eq!(cleared, h);

    let block = apply(&h, &style("t1", json!({"space_after": "m"})), None).unwrap();
    let v = serde_json::to_value(&block).unwrap();
    assert_eq!(
        v["doc"]["sections"][1]["blocks"][0]["style"],
        json!({"space_after": "m"})
    );
    let back = apply(&block, &style("t1", json!({"space_after": null})), None).unwrap();
    let v = serde_json::to_value(&back).unwrap();
    assert!(v["doc"]["sections"][1]["blocks"][0].get("style").is_none());
    assert_eq!(back, h);

    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"gap": "13px"}}])
        ),
        one("/ops/0/style", "style.value")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "t1", "style": {"hide_below": "desktop", "hide_from": "small"}}])
        ),
        one("/doc/sections/1/blocks/0/style/hide_from", "style.value")
    );
}

// ---- UI primitives stage 6a: motion steps ----

#[test]
fn a_motion_step_is_set_and_cleared_by_a_style_op() {
    let h = home();
    let style = |id: &str, style: Value| ops(json!([{"op": "style", "id": id, "style": style}]));
    let rise = apply(&h, &style("t1", json!({"enter": "rise"})), None).unwrap();
    let v = serde_json::to_value(&rise).unwrap();
    assert_eq!(
        v["doc"]["sections"][1]["blocks"][0]["style"],
        json!({"enter": "rise"})
    );
    let both = apply(&rise, &style("t1", json!({"hover": "lift"})), None).unwrap();
    let v = serde_json::to_value(&both).unwrap();
    assert_eq!(
        v["doc"]["sections"][1]["blocks"][0]["style"],
        json!({"enter": "rise", "hover": "lift"})
    );
    let back = apply(
        &both,
        &style("t1", json!({"enter": null, "hover": null})),
        None,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_vec(&back).unwrap(),
        serde_json::to_vec(&h).unwrap()
    );
}

#[test]
fn a_raw_motion_value_is_refused() {
    let h = home();
    for bad in [
        json!({"enter": "300ms"}),
        json!({"enter": "slide"}),
        json!({"hover": {"base": "lift"}}),
    ] {
        assert_eq!(
            err(&h, json!([{"op": "style", "id": "t1", "style": bad}])),
            one("/ops/0/style", "style.value"),
            "{bad}"
        );
    }
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"enter": "fade"}}])
        ),
        one("/ops/0/style", "style.not_allowed")
    );
}

#[test]
fn a_connector_takes_two_words_on_a_stack_or_a_grid_only() {
    let h = home();
    for id in ["t1", "section-1"] {
        assert_eq!(
            err(
                &h,
                json!([{"op": "style", "id": id, "style": {"connector": "line"}}])
            ),
            one("/ops/0/style", "style.not_allowed"),
            "{id}"
        );
    }
    let grid = json!({"id": "w", "type": "grid", "props": {}});
    let wrap = json!({"op": "wrap", "ids": ["t1", "t2"], "node": grid});
    for step in ["line", "dashed"] {
        let style = json!({"op": "style", "id": "w", "style": {"connector": step}});
        apply_with(&h, &ops(json!([wrap, style])), None, ON).unwrap();
    }
    for raw in ["2px solid red", "dotted"] {
        let style = json!({"op": "style", "id": "w", "style": {"connector": raw}});
        assert_eq!(
            codes(apply_with(&h, &ops(json!([wrap, style])), None, ON).unwrap_err()),
            one("/ops/1/style", "style.value"),
            "{raw}"
        );
    }
}

// ---- UI primitives, gap G1: a full-width section ----

#[test]
fn a_full_width_is_set_and_cleared_by_a_style_op() {
    let h = home();
    let style = |id: &str, style: Value| ops(json!([{"op": "style", "id": id, "style": style}]));
    let full = apply(&h, &style("section-1", json!({"width": "full"})), None).unwrap();
    assert_eq!(
        full.doc.sections[0].width,
        Some(karb_core::theme::scale::WidthStep::Full)
    );
    let v = serde_json::to_value(&full).unwrap();
    assert_eq!(v["doc"]["sections"][0]["width"], "full");
    let back = apply(&full, &style("section-1", json!({"width": null})), None).unwrap();
    assert_eq!(
        serde_json::to_vec(&back).unwrap(),
        serde_json::to_vec(&h).unwrap()
    );
    // Not on a block, and never a raw value.
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "t1", "style": {"width": "full"}}])
        ),
        one("/ops/0/style", "style.not_allowed")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"width": "100%"}}])
        ),
        one("/ops/0/style", "style.value")
    );
}

// ---- UI primitives stage 4a: bind ----

#[test]
fn bind_ops_set_and_clear() {
    karb_module_blocks::install();
    stand_in_posts();
    let p = page(&json!({"sections": [
        {"blocks": [{"id": "news", "type": "posts", "props": {}}]}
    ]}));
    let bound = apply(
        &p,
        &ops(json!([{"op": "bind", "id": "news", "bind": {"from": "site.posts", "limit": 2}}])),
        None,
    )
    .unwrap();
    assert_eq!(
        bound.doc.sections[0].blocks[0].bind,
        Some(json!({"from": "site.posts", "limit": 2}))
    );
    let cleared = apply(
        &bound,
        &ops(json!([{"op": "bind", "id": "news", "bind": null}])),
        None,
    )
    .unwrap();
    assert_eq!(cleared.doc.sections[0].blocks[0].bind, None);
    // A node that does not read, the root and a section cannot bind.
    let h = home();
    for id in ["hero", "", "section-1"] {
        assert_eq!(
            err(
                &h,
                json!([{"op": "bind", "id": id, "bind": {"from": "site.posts"}}])
            ),
            one("/ops/0/bind", "node.bind"),
            "{id}"
        );
    }
    // What the binding says is checked once, at the end.
    assert_eq!(
        err(
            &p,
            json!([{"op": "bind", "id": "news", "bind": {"from": "site.posts", "limit": 13}}])
        ),
        one("/doc/sections/0/blocks/0/bind/limit", "bind.limit")
    );
}

// ---- UI primitives stage 4b: on ----

#[test]
fn on_ops_set_and_clear() {
    karb_module_blocks::install();
    stand_in_posts();
    let p = page(&json!({"sections": [
        {"blocks": [{"id": "f", "type": "form", "props": {"target": "lead"}}]}
    ]}));
    let on = json!({"submit": {"command": "lead.intake", "input": {"name": "{{form.name}}"}}});
    let set = apply(&p, &ops(json!([{"op": "on", "id": "f", "on": on}])), None).unwrap();
    assert_eq!(set.doc.sections[0].blocks[0].on, Some(on));
    let cleared = apply(
        &set,
        &ops(json!([{"op": "on", "id": "f", "on": null}])),
        None,
    )
    .unwrap();
    assert_eq!(cleared.doc.sections[0].blocks[0].on, None);
    // A node that does not act, the root and a section cannot carry on.
    let h = home();
    for id in ["hero", "", "section-1"] {
        assert_eq!(
            err(&h, json!([{"op": "on", "id": id, "on": {}}])),
            one("/ops/0/on", "node.on"),
            "{id}"
        );
    }
    // What the action says is checked once, at the end.
    assert_eq!(
        err(
            &p,
            json!([{"op": "on", "id": "f", "on": {"submit": {"command": "lead.delete"}}}])
        ),
        one("/doc/sections/0/blocks/0/on/submit/command", "on.command")
    );
}

// ---- unwrap (UI primitives stage 5b, #670) ----

fn nested_doc() -> Value {
    json!({"sections": [{"blocks": [
        {"id": "a", "type": "text", "props": {"markdown": "الف"}},
        {"id": "s", "type": "stack", "props": {}, "style": {"gap": "m"}, "children": [
            {"id": "h", "type": "heading", "props": {"text": "تیتر"}},
            {"id": "b", "type": "button", "props": {"label": "برو", "href": "/x"}}
        ]},
        {"id": "c", "type": "text", "props": {"markdown": "پ"}}
    ]}]})
}

fn ids_of(p: &Page) -> Vec<String> {
    p.doc.sections[0]
        .blocks
        .iter()
        .map(|b| b.id.clone())
        .collect()
}

#[test]
fn unwrap_puts_the_children_in_place() {
    karb_module_blocks::install();
    let before = page(&nested_doc());
    let op = ops(json!([{"op": "unwrap", "id": "s"}]));
    let after = apply(&before, &op, None).unwrap();
    assert_eq!(ids_of(&after), ["a", "h", "b", "c"]);
    assert!(after.doc.blocks().all(|b| b.children.is_empty()));
    assert!(
        after.doc.blocks().all(|b| b.style.is_none()),
        "the stack's style left with it"
    );
}

#[test]
fn unwrap_refuses_children_the_parent_does_not_accept() {
    karb_module_blocks::install();
    let doc = json!({"sections": [{"blocks": [
        {"id": "x", "type": "box", "props": {}, "children": [
            {"id": "b", "type": "button", "props": {"label": "برو", "href": "/x"}}
        ]}
    ]}]});
    let root = page(&doc).doc.to_node();
    let accepts = |p: &str, c: &str| match p {
        node::PAGE => c == node::SECTION,
        node::SECTION => c == "text" || c == "box",
        _ => node::page_accepts(p, c),
    };
    let e = apply_tree(
        &root,
        &ops(json!([{"op": "unwrap", "id": "x"}])),
        &accepts,
        &node::style_allowed,
    )
    .unwrap_err();
    assert_eq!(
        codes(e),
        [("/ops/0/id".to_owned(), "node.parent".to_owned())]
    );
}

#[test]
fn unwrap_refuses_a_leaf_and_a_section() {
    karb_module_blocks::install();
    let before = page(&nested_doc());
    for (id, code) in [
        ("a", "unwrap.container"),
        ("section-1", "unwrap.container"),
        (ROOT_ID, "node.root"),
        ("nope", "node.not_found"),
    ] {
        let e = apply(&before, &ops(json!([{"op": "unwrap", "id": id}])), None).unwrap_err();
        assert_eq!(
            codes(e),
            [("/ops/0/id".to_owned(), code.to_owned())],
            "{id}"
        );
    }
}

// ---- wrap (UI primitives stage 5b-2, #670) ----

const ON: ApplyRules = ApplyRules { layout: true };

fn three_texts() -> Page {
    karb_module_blocks::install();
    page(&json!({"sections": [
        {"blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
            {"id": "t2", "type": "text", "props": {"markdown": "دو"}},
            {"id": "t3", "type": "text", "props": {"markdown": "سه"}}]},
        {"blocks": [{"id": "u1", "type": "text", "props": {"markdown": "چهار"}}]}
    ]}))
}

fn wrap_err(p: &Page, v: Value) -> Vec<(String, String)> {
    codes(apply_with(p, &ops(v), None, ON).unwrap_err())
}

#[test]
fn wrap_and_unwrap_round_trip() {
    let start = three_texts();
    let list = ops(json!([
        {"op": "wrap", "ids": ["t1", "t2"], "node": {"id": "b", "type": "box", "props": {}}}
    ]));
    let wrapped = apply_with(&start, &list, None, ON).unwrap();
    assert_eq!(ids_of(&wrapped), ["b", "t3"]);
    let inside: Vec<&str> = wrapped.doc.sections[0].blocks[0]
        .children
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(inside, ["t1", "t2"]);
    let back = apply(&wrapped, &ops(json!([{"op": "unwrap", "id": "b"}])), None).unwrap();
    assert_eq!(back.doc.to_node(), start.doc.to_node());
}

#[test]
fn wrap_needs_contiguous_siblings() {
    let p = three_texts();
    let stack = json!({"id": "s", "type": "stack", "props": {}});
    for ids in [
        json!(["t1", "t3"]),
        json!(["t2", "t1"]),
        json!(["t3", "u1"]),
        json!([]),
    ] {
        assert_eq!(
            wrap_err(&p, json!([{"op": "wrap", "ids": ids, "node": stack}])),
            one("/ops/0/ids", "wrap.siblings"),
            "{ids}"
        );
    }
    assert_eq!(
        wrap_err(
            &p,
            json!([{"op": "wrap", "ids": ["t1", "nope"], "node": stack}])
        ),
        one("/ops/0/ids/1", "node.not_found")
    );
}

#[test]
fn wrap_needs_an_empty_container() {
    let p = three_texts();
    let wrap = |node: Value| json!([{"op": "wrap", "ids": ["t1"], "node": node}]);
    assert_eq!(
        wrap_err(
            &p,
            wrap(json!({"id": "x", "type": "text", "props": {"markdown": "x"}}))
        ),
        one("/ops/0/node/type", "wrap.container")
    );
    let full = json!({"id": "s", "type": "stack", "props": {}, "children": [
        {"id": "h", "type": "heading", "props": {"text": "تیتر"}}]});
    assert_eq!(
        wrap_err(&p, wrap(full)),
        one("/ops/0/node/children", "wrap.container")
    );
    assert_eq!(
        wrap_err(&p, wrap(json!({"id": "t2", "type": "stack", "props": {}}))),
        one("/ops/0/node/id", "node.taken")
    );
}

#[test]
fn a_move_into_and_out_of_a_container_works() {
    karb_module_blocks::install();
    let p = page(&json!({"sections": [{"blocks": [
        {"id": "g1", "type": "grid", "props": {}, "children": [
            {"id": "t1", "type": "text", "props": {"markdown": "یک"}}]},
        {"id": "t2", "type": "text", "props": {"markdown": "دو"}}
    ]}]}));
    let into = apply(
        &p,
        &ops(json!([{"op": "move", "id": "t2", "parent": "g1", "after": "t1"}])),
        None,
    )
    .unwrap();
    assert_eq!(ids_of(&into), ["g1"]);
    assert_eq!(into.doc.sections[0].blocks[0].children.len(), 2);
    let out = apply(
        &into,
        &ops(json!([{"op": "move", "id": "t1", "parent": "section-1", "after": "g1"}])),
        None,
    )
    .unwrap();
    assert_eq!(ids_of(&out), ["g1", "t1"]);
    // An error inside a container keeps the whole-page pointer.
    let bad = apply(
        &into,
        &ops(json!([{"op": "set", "id": "t2", "props": {"markdown": 5}}])),
        None,
    )
    .unwrap_err();
    assert!(
        bad.codes
            .keys()
            .any(|k| k.starts_with("/doc/sections/0/blocks/0/children/1/props")),
        "{:?}",
        bad.codes
    );
}

// --- pieces (UI primitives stage 5c, #670) -----------------------------------

/// The shared case's page: a text, then `lib_case_row` v1 placed as pr1.
fn placed() -> Page {
    let f = fixture();
    let case = f["cases"].as_array().unwrap().iter();
    let case = case
        .clone()
        .find(|c| c["name"] == "detach an instance")
        .unwrap();
    page(&case["before"])
}

fn on(p: &Page, v: Value) -> Result<Page, FieldErrors> {
    apply_with(p, &ops(v), None, ApplyRules { layout: true })
}

#[test]
fn pin_moves_to_an_existing_version_only() {
    stand_in_posts();
    let p = placed();
    let out = on(&p, json!([{"op": "pin", "id": "pr1", "version": 2}])).unwrap();
    assert_eq!(out.doc.block("pr1").unwrap().version, Some(2));
    let e = on(&p, json!([{"op": "pin", "id": "pr1", "version": 9}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/version", "composition.version"));
    let e = on(&p, json!([{"op": "pin", "id": "t1", "version": 2}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/id", "pin.instance"));
    // Version 3 asks for a prop the instance does not have.
    let mut v3: composition::PieceDef =
        serde_json::from_value(fixture()["pieces"][1].clone()).unwrap();
    v3.version = 3;
    v3.schema["required"] = json!(["title", "body"]);
    composition::install(composition::PieceOwner::Module("t".into()), v3).unwrap();
    let e = on(&p, json!([{"op": "pin", "id": "pr1", "version": 3}])).unwrap_err();
    let got = codes(e);
    assert!(
        got.contains(&(
            "/doc/sections/0/blocks/1/props/body".into(),
            "required".into()
        )),
        "{got:?}"
    );
}

#[test]
fn detach_replaces_the_instance_by_its_expansion() {
    stand_in_posts();
    let p = placed();
    let out = on(&p, json!([{"op": "detach", "id": "pr1"}])).unwrap();
    let types: Vec<&str> = out.doc.blocks().map(|b| b.type_.as_str()).collect();
    assert_eq!(types, ["text", "box", "heading", "image"]);
    assert!(
        out.doc
            .blocks()
            .all(|b| b.version.is_none() && b.type_ != "slot")
    );
    assert_eq!(
        out.doc.block("title").unwrap().props,
        json!({"text": "یک", "level": 3})
    );
    let e = on(&p, json!([{"op": "detach", "id": "t1"}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/id", "detach.instance"));
}

#[test]
fn a_piece_is_placed_with_add() {
    stand_in_posts();
    let f = fixture();
    let case = f["cases"].as_array().unwrap().iter();
    let case = case
        .clone()
        .find(|c| c["name"] == "place a piece with a slot fill")
        .unwrap();
    let mut list = case["ops"].clone();
    list[0]["node"].as_object_mut().unwrap().remove("version");
    let e = on(&page(&case["before"]), list).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/node/version", "composition.version"));
    let mut list = case["ops"].clone();
    list[0]["node"]["children"][0]["children"][0]["version"] = json!(1);
    let e = on(&page(&case["before"]), list).unwrap_err();
    let path = "/ops/0/node/children/0/children/0/version";
    assert_eq!(codes(e), one(path, "composition.version"));
}

// --- twins (UI primitives stage 5d, #670) -------------------------------------

/// The `hero` twin (version 2): the blocks crate installs it with the
/// base catalogue (UI primitives stage 5d).
fn hero_twin() {
    karb_module_blocks::install();
    assert!(composition::piece("hero", 2).is_some());
}

#[test]
fn pin_converts_a_template_to_its_twin_and_back() {
    stand_in_posts();
    fixture();
    let doc = json!({"sections": [{"blocks": [
        {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
        {"id": "h1", "type": "hero", "variant": "split", "props": {"title": "سلام", "subtitle": "زیر"}}
    ]}]});
    let p = page(&doc);
    let twin = on(&p, json!([{"op": "pin", "id": "h1", "version": 2}])).unwrap();
    let h = twin.doc.block("h1").unwrap();
    assert_eq!(h.version, Some(2));
    assert_eq!(h.variant.as_deref(), Some("split"));
    assert_eq!(h.props, p.doc.block("h1").unwrap().props);
    let back = on(&twin, json!([{"op": "pin", "id": "h1", "version": 1}])).unwrap();
    assert_eq!(
        serde_json::to_value(&back.doc).unwrap(),
        serde_json::to_value(&p.doc).unwrap()
    );
    assert!(
        serde_json::to_value(&back.doc).unwrap()["sections"][0]["blocks"][1]
            .get("version")
            .is_none()
    );
    let e = on(&p, json!([{"op": "pin", "id": "h1", "version": 3}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/version", "composition.version"));
    let e = on(&p, json!([{"op": "pin", "id": "t1", "version": 2}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/id", "pin.instance"));
    // The switch off: converting is a new piece; going back is not.
    let off = |p: &Page, v: Value| apply(p, &ops(v), None);
    let e = off(&p, json!([{"op": "pin", "id": "h1", "version": 2}])).unwrap_err();
    assert_eq!(codes(e), one("/ops/0/version", "layout.off"));
    assert!(off(&twin, json!([{"op": "pin", "id": "h1", "version": 1}])).is_ok());
}

/// Both answers of one op list on one tree: `apply_tree` and
/// `apply_tree_with` under the page's rules.
fn same_answer(name: &str, root: &Node, list: &[ChangeOp]) {
    let rules = TreeRules::page(&node::page_accepts, &node::style_allowed);
    let old = apply_tree(root, list, &node::page_accepts, &node::style_allowed);
    let new = apply_tree_with(root, list, &rules);
    match (old, new) {
        (Ok(a), Ok(b)) => assert_eq!(a, b, "{name}"),
        (Err(a), Err(b)) => assert_eq!(codes(a), codes(b), "{name}"),
        (a, b) => panic!("{name}: {a:?} against {b:?}"),
    }
}

#[test]
fn the_page_rules_answer_as_apply_tree_did() {
    stand_in_posts();
    let f = fixture();
    for case in f["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let list: Vec<ChangeOp> = serde_json::from_value(case["ops"].clone()).unwrap();
        same_answer(name, &page(&case["before"]).doc.to_node(), &list);
    }
    let text = |id: &str| json!({"id": id, "type": "text", "props": {"markdown": "x"}});
    let table = [
        json!([{"op": "remove", "id": "nope"}]),
        json!([{"op": "remove", "id": ""}]),
        json!([{"op": "add", "parent": "", "after": null,
            "node": {"id": "h2", "type": "hero", "props": {"title": "x"}}}]),
        json!([{"op": "move", "id": "section-1", "parent": "section-1", "after": null}]),
        json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "hero"}]),
        json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "t1"}]),
        json!([{"op": "add", "parent": "section-2", "after": null, "node": text("t1")}]),
        json!([{"op": "add", "parent": "section-2", "after": null, "node": text("Bad_Id")}]),
        json!([{"op": "variant", "id": "section-1", "variant": "x"}]),
        json!([{"op": "style", "id": "hero", "style": {"gap": "m"}}]),
        json!([{"op": "style", "id": "section-1", "style": {"blur": "m"}}]),
        json!([{"op": "style", "id": "section-1", "style": {"surface": "neon"}}]),
        json!([{"op": "set", "id": "hero", "props": "title"}]),
        json!([{"op": "add", "parent": "section-2", "after": null,
            "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "bind": {}}}]),
        json!([{"op": "add", "parent": "section-2", "after": null,
            "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "on": {}}}]),
        json!([{"op": "add", "parent": "section-2", "after": null,
            "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "version": 2}}]),
        json!([{"op": "unwrap", "id": "hero"}]),
        json!([{"op": "unwrap", "id": "section-1"}]),
        json!([{"op": "wrap", "ids": ["t1", "tail"], "node": {"id": "w", "type": "stack"}}]),
        json!([{"op": "wrap", "ids": ["t1"], "node": {"id": "w", "type": "text"}}]),
        json!([{"op": "wrap", "ids": ["t1", "t2"], "node": {"id": "w", "type": "stack"}}]),
        json!([{"op": "pin", "id": "hero", "version": 2}]),
        json!([{"op": "pin", "id": "t1", "version": 1}]),
        json!([{"op": "detach", "id": "t1"}]),
        json!([{"op": "variant", "id": "hero", "variant": "split"}]),
    ];
    let trees = [
        home().doc.to_node(),
        page(&nested_doc()).doc.to_node(),
        three_texts().doc.to_node(),
        placed().doc.to_node(),
    ];
    for (k, tree) in trees.iter().enumerate() {
        for (n, list) in table.iter().enumerate() {
            same_answer(&format!("tree {k}, list {n}"), tree, &ops(list.clone()));
        }
        let mut nodes = vec![];
        for (_, n) in tree.walk() {
            nodes.push(n.id.clone());
        }
        for id in nodes {
            for list in [
                json!([{"op": "pin", "id": id, "version": 1}]),
                json!([{"op": "pin", "id": id, "version": 2}]),
                json!([{"op": "detach", "id": id}]),
                json!([{"op": "unwrap", "id": id}]),
            ] {
                same_answer(&format!("tree {k}, {list}"), tree, &ops(list));
            }
        }
    }
}

/// The view tree's test views (owner "pc"): a leaf `pc-card` that reads
/// `pc.totals` and a layout `pc-pile`.
fn pc_views() {
    use karb_core::view::{self, ReadDecl, Shape, ViewAccepts, ViewDecl, ViewFixture, ViewVariant};
    let variant = |id: &str| ViewVariant {
        id: id.into(),
        label: id.into(),
        hint: String::new(),
        description: String::new(),
    };
    let fixture = |n: Value| ViewFixture {
        id: "one".into(),
        label: "یک".into(),
        node: serde_json::from_value(n).unwrap(),
    };
    let read = ReadDecl {
        name: "pc.totals",
        label: "شمار",
        shape: Shape::Scalar,
        filters: &["days"],
        fields: &["count"],
        route: "GET /v1/pc/totals",
        permission: "signed in",
    };
    view::register_read("pc", read).unwrap();
    let card = ViewDecl {
        type_: "pc-card".into(),
        label: "کارت".into(),
        hint: String::new(),
        description: "یک عدد".into(),
        group: "data".into(),
        schema: json!({"type": "object", "required": ["label"], "properties": {
            "label": {"type": "string"}, "value": {"type": "number", "x-fact": true}}}),
        variants: vec![variant("plain"), variant("trend")],
        accepts: ViewAccepts::Nothing,
        reads: Some("pc.totals".into()),
        fixtures: vec![fixture(
            json!({"id": "c", "type": "pc-card", "props": {"label": "x"}}),
        )],
    };
    view::register("pc", card).unwrap();
    let pile = ViewDecl {
        type_: "pc-pile".into(),
        label: "پشته".into(),
        hint: String::new(),
        description: "زیر هم".into(),
        group: "layout".into(),
        schema: json!({"type": "object", "properties": {"gap": {"type": "string"}}}),
        variants: vec![variant("stack")],
        accepts: ViewAccepts::Views,
        reads: None,
        fixtures: vec![fixture(json!({"id": "p", "type": "pc-pile", "props": {}}))],
    };
    view::register("pc", pile).unwrap();
}

#[test]
fn the_operations_apply_to_a_view_tree_too() {
    use karb_core::view::{Writer, apply};
    karb_module_blocks::install();
    pc_views();
    let tree = |v: Value| -> Node { serde_json::from_value(v).unwrap() };
    let card =
        |id: &str, label: &str| json!({"id": id, "type": "pc-card", "props": {"label": label}});
    let start = tree(json!({"id": "", "type": "view", "props": {}, "children": [
        {"id": "p", "type": "pc-pile", "props": {}, "children": [card("a", "الف")]}
    ]}));
    let run = |t: &Node, v: Value| apply(t, &ops(v), Writer::Person);
    let ok = |t: &Node, v: Value| run(t, v).unwrap_or_else(|e| panic!("{:?}", e.codes));
    let err = |t: &Node, v: Value| codes(run(t, v).unwrap_err());
    let pile = |kids: Vec<Value>| {
        tree(json!({"id": "", "type": "view", "props": {}, "children": [
            {"id": "p", "type": "pc-pile", "props": {}, "children": kids}
        ]}))
    };

    let added = ok(
        &start,
        json!([{"op": "add", "parent": "p", "after": "a", "node": card("b", "ب")}]),
    );
    assert_eq!(added, pile(vec![card("a", "الف"), card("b", "ب")]));
    let moved = ok(
        &added,
        json!([{"op": "move", "id": "b", "parent": "p", "after": null}]),
    );
    assert_eq!(moved, pile(vec![card("b", "ب"), card("a", "الف")]));
    let set = ok(
        &start,
        json!([{"op": "set", "id": "a", "props": {"label": "تازه"}}]),
    );
    assert_eq!(set, pile(vec![card("a", "تازه")]));
    let varied = ok(
        &start,
        json!([{"op": "variant", "id": "a", "variant": "trend"}]),
    );
    assert_eq!(
        varied,
        pile(vec![
            json!({"id": "a", "type": "pc-card", "variant": "trend", "props": {"label": "الف"}})
        ])
    );
    let bind = json!({"from": "pc.totals", "where": {"days": 7}});
    let bound = ok(&start, json!([{"op": "bind", "id": "a", "bind": bind}]));
    assert_eq!(
        bound,
        pile(vec![
            json!({"id": "a", "type": "pc-card", "props": {"label": "الف"}, "bind": bind})
        ])
    );
    let removed = ok(&added, json!([{"op": "remove", "id": "b"}]));
    assert_eq!(removed, start);
    let wrapped = ok(
        &start,
        json!([{"op": "wrap", "ids": ["a"], "node": {"id": "w", "type": "pc-pile"}}]),
    );
    assert_eq!(
        wrapped,
        pile(vec![
            json!({"id": "w", "type": "pc-pile", "props": {}, "children": [card("a", "الف")]})
        ])
    );
    let unwrapped = ok(&wrapped, json!([{"op": "unwrap", "id": "w"}]));
    assert_eq!(unwrapped, start);

    let one = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    assert_eq!(
        err(
            &start,
            json!([{"op": "style", "id": "a", "style": {"gap": "m"}}])
        ),
        one("/ops/0/style", "style.not_allowed")
    );
    assert_eq!(
        err(&start, json!([{"op": "on", "id": "a", "on": {}}])),
        one("/ops/0/on", "node.on")
    );
    assert_eq!(
        err(&start, json!([{"op": "pin", "id": "a", "version": 2}])),
        one("/ops/0/id", "pin.instance")
    );
    assert_eq!(
        err(&start, json!([{"op": "detach", "id": "a"}])),
        one("/ops/0/id", "detach.instance")
    );
    let text = json!({"id": "t", "type": "text", "props": {"markdown": "x"}});
    assert_eq!(
        err(
            &start,
            json!([{"op": "add", "parent": "p", "after": null, "node": text}])
        ),
        one("/view/children/0/children/0/type", "block.unknown")
    );
    let versioned = json!({"id": "b", "type": "pc-card", "props": {"label": "x"}, "version": 2});
    assert_eq!(
        err(
            &start,
            json!([{"op": "add", "parent": "p", "after": null, "node": versioned}])
        ),
        one("/ops/0/node/version", "composition.version")
    );
    assert_eq!(
        err(&start, json!([{"op": "remove", "id": ""}])),
        one("/ops/0/id", "node.root")
    );
    assert_eq!(
        err(
            &start,
            json!([{"op": "variant", "id": "a", "variant": "nope"}])
        ),
        one("/view/children/0/children/0/variant", "view.variant")
    );
}

// ---- Steps on a node (#670 package 1): size and the site's palette ----

/// A heading, a paragraph, a button and a box holding a text.
fn texts() -> Page {
    karb_module_blocks::install();
    page(&json!({"sections": [{"blocks": [
        {"id": "h", "type": "heading", "props": {"text": "تیتر", "level": 2}},
        {"id": "p", "type": "paragraph", "props": {"text": "متن"}},
        {"id": "b", "type": "button", "props": {"label": "دکمه", "href": "/"}},
        {"id": "bx", "type": "box", "props": {}, "children": [
            {"id": "t", "type": "text", "props": {"markdown": "یک"}}]}]}]}))
}

fn layout_on() -> ApplyRules {
    ApplyRules { layout: true }
}

#[test]
fn a_size_is_set_and_cleared_by_a_style_op() {
    let h = texts();
    let style = |id: &str, style: Value| ops(json!([{"op": "style", "id": id, "style": style}]));
    for id in ["h", "p", "b"] {
        let big = apply_with(&h, &style(id, json!({"size": "2xl"})), None, layout_on()).unwrap();
        let v = serde_json::to_value(&big).unwrap();
        let i = ["h", "p", "b"].iter().position(|x| *x == id).unwrap();
        assert_eq!(
            v["doc"]["sections"][0]["blocks"][i]["style"],
            json!({"size": "2xl"})
        );
        let back = apply_with(&big, &style(id, json!({"size": null})), None, layout_on()).unwrap();
        assert_eq!(
            serde_json::to_vec(&back).unwrap(),
            serde_json::to_vec(&h).unwrap()
        );
    }
    // A text block, a container and a section do not take it.
    for id in ["t", "bx", "section-1"] {
        let e = apply_with(&h, &style(id, json!({"size": "lg"})), None, layout_on());
        assert_eq!(
            codes(e.unwrap_err()),
            one("/ops/0/style", "style.not_allowed"),
            "{id}"
        );
    }
}

#[test]
fn a_raw_size_is_refused() {
    let h = texts();
    for bad in [
        json!("2rem"),
        json!("32px"),
        json!(2),
        json!("3xl"),
        json!({"base": "lg"}),
    ] {
        let op = ops(json!([{"op": "style", "id": "h", "style": {"size": bad}}]));
        let e = apply_with(&h, &op, None, layout_on()).unwrap_err();
        assert_eq!(codes(e), one("/ops/0/style", "style.value"), "{bad}");
    }
}

#[test]
fn a_palette_surface_is_set_and_cleared_by_a_style_op() {
    let h = texts();
    let style = |id: &str, style: Value| ops(json!([{"op": "style", "id": id, "style": style}]));
    for (id, step) in [
        ("section-1", "blend-2"),
        ("bx", "tone-4"),
        ("bx", "inverse"),
    ] {
        let on = apply_with(&h, &style(id, json!({"surface": step})), None, layout_on()).unwrap();
        let v = serde_json::to_value(&on).unwrap();
        let s = &v["doc"]["sections"][0];
        if id == "bx" {
            assert_eq!(s["blocks"][3]["style"], json!({"surface": step}));
        } else {
            assert_eq!(s["band"], json!(step));
        }
        let off = apply_with(&on, &style(id, json!({"surface": null})), None, layout_on()).unwrap();
        assert_eq!(
            serde_json::to_vec(&off).unwrap(),
            serde_json::to_vec(&h).unwrap()
        );
    }
    // A leaf paints no ground.
    let e = apply_with(
        &h,
        &style("h", json!({"surface": "tone-1"})),
        None,
        layout_on(),
    );
    assert_eq!(
        codes(e.unwrap_err()),
        one("/ops/0/style", "style.not_allowed")
    );
}

#[test]
fn a_colour_is_never_a_style_value() {
    let h = texts();
    for bad in [
        "#F2B84B",
        "red",
        "tone-7",
        "blend-4",
        "linear-gradient(#fff,#000)",
        "var(--color-accent-default)",
        "tone-1;background:red",
    ] {
        for id in ["section-1", "bx"] {
            let op = ops(json!([{"op": "style", "id": id, "style": {"surface": bad}}]));
            let e = apply_with(&h, &op, None, layout_on()).unwrap_err();
            assert_eq!(
                codes(e),
                one("/ops/0/style", "style.value"),
                "{bad} on {id}"
            );
        }
    }
}
