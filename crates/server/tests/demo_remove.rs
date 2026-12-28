//! `karb pack demo-remove`: what `--demo` made goes, what anyone touched or
//! added stays, and only then is the site no longer a sample.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
    module::Capabilities,
    module::Module,
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_state},
    pack::{self, Pack, PackVars},
    pack_demo::{self, Demo},
    pack_demo_remove::{Options, Outcome, run},
    sample_site,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

#[path = "common/thin_packs.rs"]
mod thin_packs;

/// The site as the command opens it: with no background work, whose own
/// events (a follow-up booked for a demo lead) would count as the removal's.
async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let config = Config::minimal(dir.path());
    let state = build_state(config, modules, Capabilities::default())
        .await
        .unwrap();
    (state, dir)
}

/// A pack read from a copy with tiny pictures (no test here is about them).
struct Loaded {
    pack: Pack,
    thin: thin_packs::Thin,
}

impl std::ops::Deref for Loaded {
    type Target = Pack;

    fn deref(&self) -> &Pack {
        &self.pack
    }
}

fn load(name: &str) -> Loaded {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let thin = thin_packs::thin(&root.join(name));
    let pack = pack::from_path(thin.path()).unwrap();
    Loaded { pack, thin }
}

/// The pack `name` with other content, its pictures and demo data as they are.
fn load_as(name: &str, content: Value) -> Loaded {
    let Loaded { pack, thin } = load(name);
    let mut p: Pack = serde_json::from_value(content).unwrap();
    p.dir = pack.dir;
    Loaded { pack: p, thin }
}

async fn apply(state: &AppState, p: &Pack, demo: bool) {
    let d = demo.then(|| Demo::of(p).unwrap().unwrap());
    pack_demo::apply(state, p, &PackVars::default(), d.as_ref(), false)
        .await
        .unwrap();
}

const ACCEPT: Options = Options {
    dry_run: false,
    accept_kept: true,
    remove_unmarked: false,
};

async fn remove(state: &AppState, p: &Pack, opts: Options) -> (Outcome, Vec<String>) {
    let mut lines = vec![];
    let out = run(state, Some(p), opts, &mut |l| lines.push(l))
        .await
        .unwrap();
    (out, lines)
}

/// Rows of every entity table this build has.
async fn counts(state: &AppState) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    let list = state.modules.list();
    for module in list.as_array().unwrap() {
        for e in module["entities"].as_array().into_iter().flatten() {
            let type_ = e["type"].as_str().unwrap();
            let def = state.modules.entity(type_).unwrap();
            let sql = format!("SELECT COUNT(*) FROM {}", def.table);
            let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .fetch_one(&state.pool)
                .await
                .unwrap();
            out.insert(type_.to_owned(), n);
        }
    }
    out
}

async fn events(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn demo_id(state: &AppState, key: &str) -> String {
    sqlx::query_scalar("SELECT entity_id FROM pack_seed WHERE key = ?")
        .bind(key)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn exists(state: &AppState, type_: &str, id: &str) -> bool {
    let def = state.modules.entity(type_).unwrap();
    state.entities.get(&def, id).await.unwrap().is_some()
}

/// A command run by somebody other than the pack.
async fn by(state: &AppState, kind: ActorKind, command: &str, perm: &str, input: Value) -> Value {
    let mut actor = Actor::system();
    actor.kind = kind;
    actor.sub = "someone".into();
    actor.perms = vec![perm.into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    state.commands.run(&ctx, command, input).await.unwrap()
}

#[tokio::test]
async fn apply_then_remove_leaves_what_a_plain_apply_does() {
    for name in ["mobile-shop", "professional"] {
        let p = load(name);
        let (plain, _a) = site().await;
        apply(&plain, &p, false).await;
        let (state, dir) = site().await;
        apply(&state, &p, true).await;
        assert_ne!(counts(&state).await, counts(&plain).await);
        let (out, lines) = remove(&state, &p, Options::default()).await;
        assert!(out.kept.is_empty() && out.unmarked, "{name}: {lines:?}");
        assert_eq!(counts(&state).await, counts(&plain).await, "{name}");
        assert!(!sample_site::is_sample(dir.path()));
        for l in &lines {
            assert!(!l.contains("0970000") && !l.contains("نمونه"), "{l}");
        }
        // Twice: nothing more.
        let before = events(&state).await;
        let (again, _) = remove(&state, &p, Options::default()).await;
        assert_eq!((again.removed, events(&state).await), (0, before), "{name}");
        // Also without --pack, when the mark that named it is gone.
        let out = run(&state, None, Options::default(), &mut |_| {}).await;
        assert_eq!(out.unwrap(), Outcome::default(), "{name}");
    }
}

#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn the_showcase_keeps_only_the_licence_catalogue() {
    let p = load("showcase");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert_eq!(out.kept, ["import licence-catalogue"], "{lines:?}");
    assert!(!out.unmarked && sample_site::is_sample(dir.path()));
    let rows = counts(&state).await;
    assert_eq!(rows.values().sum::<i64>(), rows["page"], "{rows:?}");
    let (out, _) = remove(&state, &p, ACCEPT).await;
    assert!(out.unmarked && !sample_site::is_sample(dir.path()));
}

/// A sample deal money was recorded on cannot be deleted: the dry run says
/// the same as the real run does.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn a_dry_run_says_what_a_deal_with_a_payment_will_do() {
    let p = load("showcase");
    let (state, _dir) = site().await;
    apply(&state, &p, true).await;
    let mut deals = vec![];
    for n in 1..=3 {
        let deal = demo_id(&state, &format!("demo-opp-{n}")).await;
        by(
            &state,
            ActorKind::Human,
            "crm.payment.record",
            "crm_payment:write",
            json!({"opportunity": deal, "amount_rial": 1_000_000,
                "paid_on": state.clock.now().date_naive().to_string(),
                "reference": format!("ref-{n}")}),
        )
        .await;
        deals.push(deal);
    }
    let dry = Options {
        dry_run: true,
        ..ACCEPT
    };
    let (would, said) = remove(&state, &p, dry).await;
    let (did, lines) = remove(&state, &p, ACCEPT).await;
    assert!(
        !lines.iter().any(|l| l.starts_with("! not removed")),
        "{lines:?}"
    );
    assert_eq!(would.removed, did.removed, "{said:?} {lines:?}");
    assert_eq!(would.kept, did.kept);
    for deal in deals {
        assert!(exists(&state, "crm_opportunity", &deal).await);
    }
}

/// A deal the demo made and nobody touched, that a payment row still holds:
/// both runs keep it. Recording a payment through the command changes the
/// deal too, so the row is written directly here.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn a_dry_run_keeps_a_deal_that_only_a_payment_row_holds() {
    let p = load("showcase");
    let (state, _dir) = site().await;
    apply(&state, &p, true).await;
    let deal = demo_id(&state, "demo-opp-1").await;
    sqlx::query(
        "INSERT INTO crm_payment (opportunity_id, business_id, amount_rial, paid_on,
                                  reference, verified_by, verified_at)
         VALUES (?, 'b', 1, '2026-01-01', 'r', 'owner', '2026-01-01T00:00:00Z')",
    )
    .bind(&deal)
    .execute(&state.pool)
    .await
    .unwrap();
    let dry = Options {
        dry_run: true,
        ..ACCEPT
    };
    let (would, said) = remove(&state, &p, dry).await;
    let (did, lines) = remove(&state, &p, ACCEPT).await;
    assert!(
        said.iter()
            .any(|l| l.ends_with(&format!("{deal}: crm_payment holds it"))),
        "{said:?}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("! not removed")),
        "{lines:?}"
    );
    assert_eq!(would.removed, did.removed, "{said:?} {lines:?}");
    assert_eq!(would.kept, did.kept);
    assert!(exists(&state, "crm_opportunity", &deal).await);
}

/// A visitor's request for a sample product: both stay, both are listed.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn what_a_visitor_adds_stays_with_the_sample_row_it_points_to() {
    let p = load("showcase");
    let (state, _dir) = site().await;
    apply(&state, &p, true).await;
    let product = demo_id(&state, "bowl-turquoise").await;
    let input = json!({"data": {"name": "سارا", "phone": "09121234567",
        "product": product, "page": "products"}});
    let request = by(
        &state,
        ActorKind::Visitor,
        "shop_request.intake",
        "shop_request:intake",
        input,
    )
    .await;
    let request = request["id"].as_str().unwrap();
    let category = demo_id(&state, "pottery").await;

    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert!(exists(&state, "shop_request", request).await);
    assert!(exists(&state, "shop_product", &product).await);
    assert!(exists(&state, "shop_category", &category).await);
    assert!(out.kept.contains(&format!("shop_product {product}")));
    assert!(!out.kept.contains(&format!("shop_request {request}")));
    let listed = format!(
        "= keep shop_request {request}: added by a person, points to shop_product {product}"
    );
    assert!(lines.contains(&listed), "{lines:?}");
}

#[tokio::test]
async fn edited_rows_stay_and_so_does_the_owners_own() {
    let p = load("mobile-shop");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    sample_site::close_forms(&state).await.unwrap();
    // The owner edits one demo FAQ and adds one of their own.
    let edited = demo_id(&state, &Demo::of(&p).unwrap().unwrap().seed[0].key).await;
    let def = state.modules.entity("faq_item").unwrap();
    let row = state.entities.get(&def, &edited).await.unwrap().unwrap();
    let mut data = row["data"].clone();
    data["answer"] = json!("پاسخ خود مالک");
    let input = json!({"id": edited, "version": row["version"], "data": data});
    let human = ActorKind::Human;
    by(&state, human, "faq_item.update", "faq_item:write", input).await;
    let input = json!({"data": {"question": "پرسش مالک", "answer": "بله",
        "position": 9, "published": true}});
    let own = by(&state, human, "faq_item.create", "faq_item:write", input).await;

    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert_eq!(out.kept, [format!("faq_item {edited}")], "{lines:?}");
    assert!(!out.unmarked && sample_site::is_sample(dir.path()));
    assert!(
        lines
            .iter()
            .any(|l| l.contains("public_sample is still ON"))
    );
    assert_eq!(counts(&state).await["faq_item"], 2);
    for id in [edited.as_str(), own["id"].as_str().unwrap()] {
        assert!(exists(&state, "faq_item", id).await);
    }
    let (out, lines) = remove(&state, &p, ACCEPT).await;
    assert!(out.unmarked, "{lines:?}");
    assert!(!sample_site::is_sample(dir.path()));
    let (value, _) = state.settings.get("public_sample").await.unwrap();
    assert_eq!(value["forms_closed"], false);
}

#[tokio::test]
async fn a_dry_run_changes_nothing_and_a_site_without_demo_is_untouched() {
    let p = load("mobile-shop");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    let (rows, log) = (counts(&state).await, events(&state).await);
    let dry = Options {
        dry_run: true,
        ..Default::default()
    };
    let (would, _) = remove(&state, &p, dry).await;
    assert!(would.removed > 0 && would.unmarked);
    assert_eq!((counts(&state).await, events(&state).await), (rows, log));
    assert!(sample_site::is_sample(dir.path()));

    let (plain, _b) = site().await;
    apply(&plain, &p, false).await;
    let (rows, log) = (counts(&plain).await, events(&plain).await);
    let (out, _) = remove(&plain, &p, Options::default()).await;
    assert_eq!(out, Outcome::default());
    assert_eq!((counts(&plain).await, events(&plain).await), (rows, log));
}

/// A client's database in an old demo's folder: only the mark is there.
#[tokio::test]
async fn a_mark_without_demo_rows_is_just_taken_away() {
    let p = load("mobile-shop");
    let (state, dir) = site().await;
    apply(&state, &p, false).await;
    sample_site::mark(dir.path(), &p.id, state.clock.now()).unwrap();
    let rows = counts(&state).await;
    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert!(out.removed == 0 && out.unmarked, "{lines:?}");
    assert_eq!(counts(&state).await, rows);
    assert!(!sample_site::is_sample(dir.path()));
}

/// A real shop seeded when `pack.json` still held the goods, and a newer pack
/// that calls the same keys demo: with no mark, nothing is deleted.
#[tokio::test]
async fn an_unmarked_site_is_only_listed() {
    let newer = load("handicrafts");
    let root = newer.dir.clone().unwrap();
    let read = |file: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(root.join(file)).unwrap()).unwrap()
    };
    let (mut pack, demo) = (read("pack.json"), read("demo.json"));
    let goods = demo["seed"].as_array().unwrap().iter();
    let goods = goods.filter(|row| row["type"] == "shop_product").cloned();
    pack["seed"].as_array_mut().unwrap().extend(goods);
    let old = load_as("handicrafts", pack);
    let (state, dir) = site().await;
    apply(&state, &old, false).await;

    let (rows, log) = (counts(&state).await, events(&state).await);
    assert!(rows["shop_product"] > 0);
    let (out, lines) = remove(&state, &newer, Options::default()).await;
    assert_eq!((out.removed, out.unmarked), (0, false), "{lines:?}");
    assert_eq!((counts(&state).await, events(&state).await), (rows, log));
    assert!(!sample_site::is_sample(dir.path()));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("= would remove shop_product ")),
        "{lines:?}"
    );
    assert!(lines.iter().any(|l| l.contains("--remove-unmarked")));
    assert!(!lines.iter().any(|l| l.starts_with("- remove")));
    let explicit = Options {
        remove_unmarked: true,
        ..Default::default()
    };
    let (out, _) = remove(&state, &newer, explicit).await;
    assert!(out.removed > 0);
    assert_eq!(counts(&state).await["shop_product"], 0);
}

/// A template's staff who say «نمونه» hold the mark, as on the sites made when
/// the dental template named two; its other rows are only counted. No name is
/// printed.
#[tokio::test]
async fn the_templates_placeholders_are_listed_and_its_other_rows_counted() {
    let dental = load("dental");
    let file = dental.dir.as_ref().unwrap().join("pack.json");
    let mut pack: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    for row in pack["seed"].as_array_mut().unwrap() {
        if row["type"] == "provider" {
            row["data"]["name"] = json!(format!("دکتر {} نمونه", row["key"]));
        }
    }
    let p = load_as("dental", pack);
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    let doctors = [demo_id(&state, "dr1").await, demo_id(&state, "dr2").await];
    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert_eq!(
        out.kept,
        doctors.map(|id| format!("provider {id}")),
        "{lines:?}"
    );
    assert!(!out.unmarked && sample_site::is_sample(dir.path()));
    assert_eq!(counts(&state).await["provider"], 2);
    let last = lines
        .iter()
        .find(|l| l.starts_with("these rows came with the template, check their names"))
        .unwrap();
    assert!(
        last.contains("availability_rule 11") && last.contains(", service 5"),
        "{last}"
    );
    assert!(!last.contains("provider 2"), "{last}");
    assert!(lines.iter().all(|l| !l.contains("نمونه")));
    // The mark goes: the template's line has been said by then.
    let accept = Options {
        accept_kept: true,
        ..Options::default()
    };
    let (out, lines) = remove(&state, &p, accept).await;
    assert!(out.unmarked);
    let at = |start: &str| lines.iter().position(|l| l.starts_with(start)).unwrap();
    assert!(at("these rows came with the template") < at("- remove marker"));
}

#[tokio::test]
async fn another_packs_demo_rows_hold_the_mark() {
    let (first, mut second) = (load("mobile-shop"), load("professional"));
    // Removal looks for the other pack in the folder beside the first.
    let beside = first.thin.path().with_file_name("professional");
    std::fs::rename(second.thin.path(), &beside).unwrap();
    second.pack.dir = Some(beside);
    let (state, dir) = site().await;
    apply(&state, &first, true).await;
    apply(&state, &second, true).await;
    let (out, lines) = remove(&state, &first, Options::default()).await;
    assert!(
        !out.unmarked && sample_site::is_sample(dir.path()),
        "{lines:?}"
    );
    assert!(
        out.kept.iter().any(|k| k.starts_with("faq_item ")),
        "{lines:?}"
    );
    assert!(
        out.kept.contains(&"post how-we-work".to_owned()),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("demo data of pack professional"))
    );
    let (out, lines) = remove(&state, &second, Options::default()).await;
    assert!(out.kept.is_empty() && out.unmarked, "{lines:?}");
}

#[tokio::test]
async fn a_dry_run_says_what_a_switched_off_module_will_refuse() {
    let p = load("mobile-shop");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    let input = json!({"module": "faq", "enabled": false});
    let perm = "modules:write";
    by(&state, ActorKind::Human, "modules.set_enabled", perm, input).await;
    let dry = Options {
        dry_run: true,
        ..Default::default()
    };
    let (would, lines) = remove(&state, &p, dry).await;
    assert!(!would.unmarked && !would.kept.is_empty(), "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("refused: module faq is off"))
    );
    let (did, _) = remove(&state, &p, Options::default()).await;
    assert_eq!(did, would);
    assert!(sample_site::is_sample(dir.path()));
}

#[tokio::test]
async fn a_row_of_a_type_this_program_lacks_is_listed() {
    let p = load("mobile-shop");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    sqlx::query("INSERT INTO pack_seed VALUES ('mobile-shop', 'x', 'gone_type', 'row-1')")
        .execute(&state.pool)
        .await
        .unwrap();
    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert_eq!(out.kept, ["gone_type row-1"], "{lines:?}");
    assert!(!out.unmarked && sample_site::is_sample(dir.path()));
}

/// Staff the template leaves for the owner to name are said among the rows to
/// check, and hold no mark.
#[tokio::test]
async fn staff_still_to_be_named_are_said_to_the_operator() {
    let p = load("dental");
    let (state, dir) = site().await;
    apply(&state, &p, true).await;
    let (out, lines) = remove(&state, &p, Options::default()).await;
    assert!(out.kept.is_empty(), "{lines:?}");
    assert!(!sample_site::is_sample(dir.path()));
    let said = "these rows came with the template, check their names";
    let last = lines.iter().find(|l| l.starts_with(said)).unwrap();
    assert!(last.contains("provider 2"), "{last}");
}
