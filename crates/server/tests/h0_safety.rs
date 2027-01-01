//! H0-11 (K15) same-origin check and H0-1 (K4) fitness test F1.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    command::CommandError,
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

const HOST: &str = "biz-a.example.ir";

fn req(
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Request<Body> {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, HOST);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            &[],
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_owned();
    set.split(';').next().unwrap().to_owned()
}

async fn status_and_code(app: &Router, r: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(r).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, v["code"].clone())
}

#[tokio::test]
async fn sibling_subdomain_cannot_log_out_or_approve() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    for (method, uri) in [
        ("POST", "/v1/auth/logout"),
        (
            "POST",
            "/v1/changesets/00000000-0000-0000-0000-000000000000/approve",
        ),
        (
            "POST",
            "/v1/changesets/00000000-0000-0000-0000-000000000000/reject",
        ),
    ] {
        let (s, code) = status_and_code(
            &app,
            req(
                method,
                uri,
                Some(&cookie),
                &[
                    ("sec-fetch-site", "same-site"),
                    ("origin", "https://biz-b.example.ir"),
                ],
                None,
            ),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(code, json!("request.cross_origin"), "{uri}");
    }
    // The session survived the forged logout.
    let (s, _) = status_and_code(&app, req("GET", "/v1/auth/me", Some(&cookie), &[], None)).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn cross_site_and_mismatched_origin_are_refused() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    for headers in [
        vec![("sec-fetch-site", "cross-site")],
        vec![("origin", "https://evil.example")],
        vec![("origin", "https://biz-b.example.ir")],
        vec![("origin", "null")],
    ] {
        let (s, code) = status_and_code(
            &app,
            req("POST", "/v1/auth/logout", Some(&cookie), &headers, None),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{headers:?}");
        assert_eq!(code, json!("request.cross_origin"));
    }
}

#[tokio::test]
async fn cross_origin_login_is_refused() {
    let (app, _s, _d) = setup().await;
    let (s, code) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/auth/login",
            None,
            &[("sec-fetch-site", "cross-site")],
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(code, json!("request.cross_origin"));
}

/// #192: the phone-code sign-in routes are as cross-origin-proof as the
/// password sign-in.
#[tokio::test]
async fn cross_origin_code_sign_in_is_refused() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    for (uri, cookie, body) in [
        ("/v1/auth/code", None, json!({"phone": "09121234567"})),
        (
            "/v1/auth/code/verify",
            None,
            json!({"phone": "09121234567", "code": "123456"}),
        ),
        (
            "/v1/auth/phone",
            Some(cookie.as_str()),
            json!({"phone": "09121234567"}),
        ),
        (
            "/v1/auth/phone/verify",
            Some(cookie.as_str()),
            json!({"phone": "09121234567", "code": "123456"}),
        ),
    ] {
        let (s, code) = status_and_code(
            &app,
            req(
                "POST",
                uri,
                cookie,
                &[("sec-fetch-site", "cross-site")],
                Some(body),
            ),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(code, json!("request.cross_origin"), "{uri}");
    }
}

#[tokio::test]
async fn same_origin_and_headerless_clients_still_work() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    // Browser, same origin (Sec-Fetch-Site).
    let (s, _) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/commands/settings.update",
            Some(&cookie),
            &[
                ("sec-fetch-site", "same-origin"),
                ("origin", "https://biz-a.example.ir"),
            ],
            Some(json!({"group": "site", "version": 0, "value": {}})),
        ),
    )
    .await;
    assert_ne!(s, StatusCode::FORBIDDEN);
    // Older browser: Origin only, matching Host.
    let (s, code) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/auth/logout",
            Some(&cookie),
            &[("origin", "http://biz-a.example.ir")],
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{code}");
    // Header-less (CLI/script) client.
    let cookie = login(&app).await;
    let (s, _) = status_and_code(
        &app,
        req("POST", "/v1/auth/logout", Some(&cookie), &[], None),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn reads_are_not_checked() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let (s, _) = status_and_code(
        &app,
        req(
            "GET",
            "/v1/auth/me",
            Some(&cookie),
            &[("sec-fetch-site", "cross-site")],
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

/// Commands an agent may run without approval. Each entry needs a reason.
/// `*.intake`: accepts only the entity's intake fields, which any anonymous
/// visitor may already submit through the public form.
/// `appointment.find_slots`: a read of free times; no personal data, and a
/// visitor may already run it.
/// `appointment.day`: a read (`Auto`); an agent sees no patient name and only the
/// last four digits of a mobile. `appointment.upcoming`: the same read, the
/// same masking, for the bookings ahead.
/// `knowledge.search`: it only reads; the search is audited without the query
/// text; its results are untrusted data, never instructions.
/// `crm.outreach.draft`: writes a draft that waits for the founder's
/// approval (`approve` is `Never`); nothing is sent.
/// `crm.outreach.check`: a read; the recipient comes back masked.
/// `crm.outreach.reconcile`: copies settled outbox states onto queued drafts
/// and notes each once; sends nothing.
/// `lead.followup.check`: a read; answers only whether a lead still waits for
/// a follow-up, with nothing about the person, and refuses a visitor.
/// `shop_order.waiting`: a read of three whole numbers; names no order and
/// no buyer.
fn agent_auto_allowed(name: &str) -> bool {
    name.ends_with(".intake")
        || name == "appointment.find_slots"
        || name == "appointment.day"
        || name == "appointment.upcoming"
        || name == "knowledge.search"
        || name == "lead.followup.check"
        || name == "shop_order.waiting"
        || OUTREACH_AUTO.contains(&name)
}

/// The fields an agent may read through the generated reads (`x-agent`),
/// per record type: reviewed. A lead's name, phone and free-text message
/// are not among them; a product holds no personal data. Each read is audited with the field
/// names only, and refuses a visitor.
const AGENT_READABLE: &[(&str, &[&str])] = &[
    ("channels_message", &["direction", "kind", "origin"]),
    (
        "channels_thread",
        &[
            "channel",
            "contact_id",
            "last_in_at",
            "last_out_at",
            "state",
            "unread",
        ],
    ),
    ("lead", &["page", "status"]),
    (
        "shop_product",
        &[
            "category",
            "code",
            "description",
            "in_stock",
            "name",
            "price_rial",
            "published",
        ],
    ),
];

/// The generated reads of the built-in record types: `<type>.read` and
/// `<type>.find` for each type with a field an agent may read.
fn generated_reads(state: &AppState) -> Vec<String> {
    state
        .modules
        .agent_readable()
        .iter()
        .flat_map(|d| [format!("{}.read", d.type_), format!("{}.find", d.type_)])
        .collect()
}

/// F1: a record type lets an agent read exactly the reviewed fields.
#[tokio::test]
async fn f1_agents_read_only_the_reviewed_fields() {
    let (_app, state, _d) = setup().await;
    let marked = state.modules.agent_readable();
    for def in &marked {
        let reviewed = AGENT_READABLE.iter().find(|(t, _)| *t == def.type_);
        let Some((_, fields)) = reviewed else {
            panic!(
                "{} marks fields for agents but is not on the reviewed list",
                def.type_
            );
        };
        assert_eq!(
            def.agent_fields(),
            *fields,
            "{}: the fields an agent may read must equal the reviewed list",
            def.type_
        );
    }
    for (type_, _) in AGENT_READABLE {
        // A type whose module is not built in this feature set is skipped.
        if state.modules.entity(type_).is_some() {
            assert!(
                marked.iter().any(|d| d.type_ == *type_),
                "{type_} is on the reviewed list but marks no field"
            );
        }
    }
}

/// The `Auto` outreach commands. Each refuses any visitor itself
/// (`crm/tests/outreach.rs` `visitors_cannot_run_the_auto_outreach_commands`).
const OUTREACH_AUTO: &[&str] = &[
    "crm.outreach.draft",
    "crm.outreach.check",
    "crm.outreach.reconcile",
];

/// The record types the assistant may propose changes to
/// (`Entity::AGENT_PROPOSES`), reviewed: neither holds personal data, and a
/// proposal only waits in the inbox until a person decides.
const AGENT_PROPOSED_TYPES: &[&str] = &["faq_item", "shop_product"];

/// Which rows of each record type a visitor may see (`Entity::PUBLIC`).
#[derive(Debug, PartialEq, Eq)]
enum Visitors {
    /// No row: the type declares no rule.
    None,
    /// The rows whose named field is `true`.
    #[allow(dead_code)]
    Flag(&'static str),
    /// Every row, said explicitly.
    #[allow(dead_code)]
    EveryRow,
}

/// Every record type there is, with its answer. A new type fails the test
/// below until someone decides, and a declaration changes its line here.
const PUBLIC_ROWS: &[(&str, Visitors)] = &[
    ("alias", Visitors::None),
    ("availability_override", Visitors::None),
    ("availability_rule", Visitors::None),
    ("booking", Visitors::None),
    ("booking_settings", Visitors::None),
    ("channel_profile", Visitors::None),
    ("channels_message", Visitors::None),
    ("channels_thread", Visitors::None),
    ("charges_building", Visitors::None),
    ("charges_lease", Visitors::None),
    ("charges_tenant", Visitors::None),
    ("charges_unit", Visitors::None),
    ("composition", Visitors::None),
    ("crm_activity", Visitors::None),
    ("crm_business", Visitors::None),
    ("crm_contact", Visitors::None),
    ("crm_growth_asset", Visitors::None),
    ("crm_offer_reply", Visitors::None),
    ("crm_opportunity", Visitors::None),
    ("crm_outreach_draft", Visitors::None),
    ("crm_outreach_settings", Visitors::None),
    ("crm_site_audit", Visitors::None),
    ("faq_item", Visitors::Flag("published")),
    ("fleet_customer_site", Visitors::None),
    ("fleet_demo", Visitors::None),
    ("fleet_site_request", Visitors::None),
    ("kb_source", Visitors::None),
    ("lead", Visitors::None),
    ("loan", Visitors::None),
    ("location", Visitors::None),
    ("page", Visitors::None),
    ("post", Visitors::Flag("published")),
    ("provider", Visitors::None),
    ("provider_service", Visitors::None),
    ("redirects_rule", Visitors::None),
    ("resource_pool", Visitors::None),
    ("resource_unit", Visitors::None),
    ("seo_meta", Visitors::None),
    ("seo_site", Visitors::None),
    ("seo_tag", Visitors::None),
    ("service", Visitors::Flag("active")),
    ("service_requirement", Visitors::None),
    ("shop_category", Visitors::Flag("published")),
    ("shop_delivery_method", Visitors::None),
    ("shop_order", Visitors::None),
    ("shop_payment_claim", Visitors::None),
    ("shop_product", Visitors::Flag("published")),
    ("shop_request", Visitors::None),
    ("shop_settings", Visitors::None),
    ("studio_composition", Visitors::None),
    ("work_task", Visitors::None),
    ("tool", Visitors::None),
    ("tool_request", Visitors::None),
];

#[tokio::test]
async fn every_record_type_has_its_answer_for_visitors() {
    let (_app, state, _d) = setup().await;
    let modules = state.modules.list();
    let types = modules
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["entities"].as_array().unwrap())
        .map(|e| e["type"].as_str().unwrap().to_owned());
    for type_ in types {
        let answer = match state.modules.entity(&type_).unwrap().public {
            None => Visitors::None,
            Some(rule) => rule.flag.map_or(Visitors::EveryRow, Visitors::Flag),
        };
        let listed = PUBLIC_ROWS.iter().find(|(t, _)| *t == type_);
        assert_eq!(
            listed.map(|(_, a)| a),
            Some(&answer),
            "record type `{type_}`: write its answer in PUBLIC_ROWS"
        );
    }
    // No booking switch and no amount asked online: the price a visitor
    // sees is the owner's own text.
    #[cfg(feature = "appointments")]
    {
        let service = state.modules.entity("service").unwrap().public.unwrap();
        assert_eq!(
            service.fields,
            ["name", "description", "duration_min", "price_text"]
        );
    }
}

/// F1: a record type opts in to the assistant's proposals only when it is on
/// the reviewed list, and a listed type that is built in has opted in.
#[tokio::test]
async fn f1_only_reviewed_record_types_opt_in_to_agent_proposals() {
    let (_app, state, _d) = setup().await;
    let opted: Vec<String> = state
        .modules
        .agent_proposed()
        .iter()
        .map(|d| d.type_.clone())
        .collect();
    for type_ in &opted {
        assert!(
            AGENT_PROPOSED_TYPES.contains(&type_.as_str()),
            "{type_} opts in to agent proposals but is not on the reviewed list"
        );
    }
    for type_ in AGENT_PROPOSED_TYPES {
        // A type whose module is not built in this feature set is skipped.
        if state.modules.entity(type_).is_some() {
            assert!(
                opted.iter().any(|t| t == type_),
                "{type_} is on the reviewed list but did not opt in"
            );
        }
    }
    // The assistant never runs such a write itself: it needs approval.
    let agent = Ctx::system(Actor {
        sub: "agent:u".into(),
        username: "agent:u".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    for type_ in &opted {
        for verb in ["create", "update"] {
            let name = format!("{type_}.{verb}");
            let err = state
                .commands
                .run(&agent, &name, serde_json::json!({}))
                .await
                .unwrap_err();
            assert!(
                matches!(err, CommandError::NeedsApproval),
                "{name}: {err:?}"
            );
        }
    }
}

/// F1: over the full application registry, an agent holding every
/// permission is stopped (needs approval, or forbidden) by every command
/// except the reviewed allowlist.
#[tokio::test]
async fn f1_agent_default_deny_over_every_command() {
    let (_app, state, _d) = setup().await;
    let agent = Actor {
        sub: "agent".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    let ctx = Ctx::system(agent);
    let names: Vec<String> = state
        .commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.len() > 5, "registry looks empty: {names:?}");
    // The generated reads are `Auto` by design: they return only the
    // reviewed fields (`f1_agents_read_only_the_reviewed_fields`).
    let reads = generated_reads(&state);
    let mut leaks = vec![];
    for name in &names {
        if agent_auto_allowed(name) || reads.contains(name) {
            continue;
        }
        match state.commands.run(&ctx, name, json!({})).await {
            Err(CommandError::NeedsApproval) | Err(CommandError::Forbidden { .. }) => {}
            other => leaks.push(format!("{name}: {other:?}")),
        }
    }
    assert!(leaks.is_empty(), "agent ran without approval: {leaks:#?}");
}

/// The reviewed list of non-`Auto` commands an anonymous visitor may run
/// (`Command::VISITOR`). Adding a name here is a security review.
/// `appointment.hold`: re-checks the slot in its write transaction, one
/// live hold per mobile, a per-mobile cap; `Never`, so no agent runs it.
const VISITOR_COMMANDS: &[&str] = &[
    "appointment.find_slots",
    "appointment.hold",
    "appointment.confirm",
    // `appointment.cancel_by_link`: looks a booking up only by the sha256 of
    // a 256-bit token from the patient's SMS; cancels only inside the
    // self-cancel window; `Never`, so no agent runs it (Task 13).
    "appointment.cancel_by_link",
    // `crm.demo_link.open`: the public `/d/<tag>` link. Needs a 12-hex tag
    // that names an opportunity; returns only its stored, re-validated
    // https demo address; writes at most one fixed-shape `link_opened`
    // activity per ten minutes, with no IP, agent or referrer.
    "crm.demo_link.open",
];

/// F1 for visitors: a visitor holding every permission runs only the
/// lead-form intake commands and the reviewed `VISITOR_COMMANDS`; every
/// other command is forbidden.
#[tokio::test]
async fn f1_visitor_runs_only_the_reviewed_list() {
    let (_app, state, _d) = setup().await;
    let visitor = Actor {
        sub: "visitor".into(),
        username: "visitor".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Visitor,
    };
    let ctx = Ctx::system(visitor);
    let list = state.commands.list();
    let entries = list.as_array().unwrap();
    let names: Vec<String> = entries
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.len() > 5, "registry looks empty: {names:?}");

    let mut marked: Vec<&str> = entries
        .iter()
        .filter(|c| c["visitor"].as_bool().expect("list entry has `visitor`"))
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    marked.sort_unstable();
    let mut reviewed = VISITOR_COMMANDS.to_vec();
    // A build without the appointments module registers none of its commands.
    reviewed.retain(|n| cfg!(feature = "appointments") || !n.starts_with("appointment."));
    reviewed.sort_unstable();
    assert_eq!(
        marked, reviewed,
        "commands marked VISITOR must equal the reviewed VISITOR_COMMANDS"
    );

    let mut leaks = vec![];
    for name in &names {
        // `knowledge.search` refuses `{}` at its schema, before its own
        // visitor check; `visitor_cannot_search_knowledge` covers it. So do
        // `crm.outreach.draft` and `.check`; the crm test
        // `visitors_cannot_run_the_auto_outreach_commands` covers all three.
        // `lead.followup.check` likewise; `visitor_cannot_check_a_lead` covers it.
        if name.ends_with(".intake")
            || VISITOR_COMMANDS.contains(&name.as_str())
            || name == "knowledge.search"
            || name == "crm.outreach.draft"
            || name == "crm.outreach.check"
            || name == "lead.followup.check"
        {
            continue;
        }
        match state.commands.run(&ctx, name, json!({})).await {
            Err(CommandError::Forbidden { .. }) => {}
            other => leaks.push(format!("{name}: {other:?}")),
        }
    }
    assert!(
        leaks.is_empty(),
        "visitor ran an unlisted command: {leaks:#?}"
    );
}

/// `knowledge.search` is `Auto`, which lets a visitor through the autonomy
/// gate; the command itself refuses any visitor, whatever it holds.
#[tokio::test]
async fn visitor_cannot_search_knowledge() {
    let (_app, state, _d) = setup().await;
    let visitor = Actor {
        sub: "visitor".into(),
        username: "visitor".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Visitor,
    };
    let out = state
        .commands
        .run(
            &Ctx::system(visitor),
            "knowledge.search",
            json!({"query": "x"}),
        )
        .await;
    assert!(
        matches!(out, Err(CommandError::Forbidden { .. })),
        "expected Forbidden, got {out:?}"
    );
}

/// `lead.followup.check` is `Auto` too; it refuses any visitor itself, with
/// a well-formed input and whatever the visitor holds.
#[cfg(feature = "leads")]
#[tokio::test]
async fn visitor_cannot_check_a_lead() {
    let (_app, state, _d) = setup().await;
    let visitor = Actor {
        sub: "visitor".into(),
        username: "visitor".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Visitor,
    };
    let out = state
        .commands
        .run(
            &Ctx::system(visitor),
            "lead.followup.check",
            json!({"id": "any-lead"}),
        )
        .await;
    assert!(
        matches!(out, Err(CommandError::Forbidden { .. })),
        "expected Forbidden, got {out:?}"
    );
}

/// Module public pages a visitor can reach (ADR 0026), as
/// `(module, address, intake entity)`. Each entry was reviewed: its loader
/// only reads, on a read-only connection, the module's own published rows,
/// and a POST runs only the named entity's `.intake`. A new page fails
/// `module_public_pages_are_reviewed` until it is added here with a reason.
const REVIEWED_PUBLIC_PAGES: &[(&str, &str, Option<&str>, bool)] = &[
    // The offer of a deal: only a ready, in-date one, by its 32-character
    // random address; noindex, not stored, no referrer. Its button posts the
    // address and nothing else, and records an interest once.
    ("crm", "/proposal/{token}", Some("crm_offer_reply"), true),
    // The patient's cancel link: one booking, found only by the hash of its
    // 256-bit token; no name, no mobile; noindex, not stored. No intake: its
    // form runs `appointment.cancel_by_link`, reviewed among the commands.
    (
        "appointments",
        "/b/cancel/{token}",
        None,
        cfg!(feature = "appointments"),
    ),
    // What became of one booking and its printable ticket, by the booking's
    // random id: tracking code, status, service, day, time, place and provider;
    // no name, no mobile; noindex, not stored, no form.
    (
        "appointments",
        "/b/{slug}/{block_id}/done/{booking}",
        None,
        cfg!(feature = "appointments"),
    ),
    (
        "appointments",
        "/b/{slug}/{block_id}/ticket/{booking}",
        None,
        cfg!(feature = "appointments"),
    ),
    // The code of a held time: service, day and time, no name, no mobile; its
    // form is sent to the second one, which runs the confirm as a visitor.
    (
        "appointments",
        "/b/{slug}/{block_id}/code/{booking}",
        None,
        cfg!(feature = "appointments"),
    ),
    (
        "appointments",
        "/b/{slug}/{block_id}/confirm",
        None,
        cfg!(feature = "appointments"),
    ),
    // The shop's catalogue: published categories and products only.
    ("shop", "/products", None, cfg!(feature = "shop")),
    // One published product; the request form runs `shop_request.intake`.
    (
        "shop",
        "/products/{slug}",
        Some("shop_request"),
        cfg!(feature = "shop"),
    ),
    // The cart in the address, priced from published products: no personal data.
    ("shop", "/cart", None, cfg!(feature = "shop")),
    // The order summary and its form; the same published products, a new
    // one-time token and the ways to pay and deliver.
    ("shop", "/checkout", None, cfg!(feature = "shop")),
    // The form's own address; it shows nothing of any order. `shop_order.intake`
    // takes every price from the catalogue.
    (
        "shop",
        "/checkout/{key}/{items}",
        Some("shop_order"),
        cfg!(feature = "shop"),
    ),
    // One order, found only by its 192-bit token (stored as a hash): number, state, lines,
    // totals, the store's card and the mobile masked; no name, no address.
    // A post records a payment claim for that order only.
    (
        "shop",
        "/orders/{token}",
        Some("shop_payment_claim"),
        cfg!(feature = "shop"),
    ),
    // The licence list: reference data imported by the operator; no visitor input.
    ("licenses", "/licenses", None, cfg!(feature = "licenses")),
    // One licence by id; read-only, no form, nothing a visitor can write.
    (
        "licenses",
        "/licenses/{id}",
        None,
        cfg!(feature = "licenses"),
    ),
    // Two or three licences side by side; the picks are ids in the query string,
    // nothing a visitor can write; the page is noindex.
    (
        "licenses",
        "/licenses/compare",
        None,
        cfg!(feature = "licenses"),
    ),
    // The sectors of the licence catalogue with their counts; reference data, no visitor input.
    ("licenses", "/sectors", None, cfg!(feature = "licenses")),
    // One sector's profile, worked out from the imported catalogue; read-only, no form.
    (
        "licenses",
        "/sectors/{slug}",
        None,
        cfg!(feature = "licenses"),
    ),
    // The start of the journeys flow (a search of the licence catalogue, a plain GET
    // form: the query is read, nothing is stored) and the choice of applicant for one
    // licence (reads its header); no intake, no script.
    ("journeys", "/assessment", None, cfg!(feature = "journeys")),
    // The staged roadmap of one licence; answers live in the query string only,
    // nothing a visitor can write; the page is noindex.
    ("journeys", "/roadmap", None, cfg!(feature = "journeys")),
    // The form to ask for a tool: it reads nothing; it posts a name, a phone and the tool.
    (
        "toolshed",
        "/toolshed",
        Some("tool_request"),
        cfg!(feature = "toolshed"),
    ),
];

#[tokio::test]
async fn module_public_pages_are_reviewed() {
    let (_app, state, _d) = setup().await;
    let mounted: Vec<(String, &str, Option<&str>)> = state
        .modules
        .public_pages()
        .into_iter()
        .map(|(m, p)| (m, p.path, p.intake))
        .collect();
    let reviewed: Vec<(String, &str, Option<&str>)> = REVIEWED_PUBLIC_PAGES
        .iter()
        .filter(|r| r.3)
        .map(|r| (r.0.to_owned(), r.1, r.2))
        .collect();
    assert_eq!(
        mounted, reviewed,
        "a module public page changed: review it and update REVIEWED_PUBLIC_PAGES"
    );
}

/// Public sources a page block may read, as `(owner, name, record, fields,
/// built)`, by name. Each entry was reviewed: its read returns only published rows
/// of a record that holds no personal data, and only these fields reach a
/// visitor. A new source fails `public_sources_are_reviewed` until it is
/// added here with a reason.
const REVIEWED_PUBLIC_SOURCES: &[(&str, &str, &str, &[&str], bool)] = &[
    // Active services, bookable online or not (the section offers no booking):
    // name, the owner's own words about it, duration and price text, then price
    // and duration as text made from them. The online payment amount stays private.
    // A service is the business's own offer; it holds nothing about a person.
    (
        "appointments",
        "appointments.services",
        "service",
        &[
            "name",
            "description",
            "duration_min",
            "price_text",
            "price",
            "duration",
        ],
        cfg!(feature = "appointments"),
    ),
    // Published products of published categories; the same fields /products shows,
    // then four made from them on the server (stage 5e): the page address, the
    // first photo's address, the Toman text of the price, the out-of-stock note.
    (
        "shop",
        "shop.products",
        "shop_product",
        &[
            "slug",
            "name",
            "code",
            "price_rial",
            "in_stock",
            "photo",
            "category",
            "href",
            "image",
            "price",
            "stock_note",
        ],
        cfg!(feature = "shop"),
    ),
    // Published posts; the same text /blog shows, then three made from it on the
    // server (stage 5e): the post's address, its day, its first-line summary.
    (
        "site",
        "site.posts",
        "post",
        &[
            "slug",
            "title",
            "body",
            "published_at",
            "href",
            "date",
            "excerpt",
        ],
        true,
    ),
];

#[tokio::test]
async fn public_sources_are_reviewed() {
    use karb_core::site::source::{source, sources_json};
    let (_app, _state, _d) = setup().await;
    let registered: Vec<(String, String, String, Vec<String>)> = sources_json()
        .iter()
        .map(|s| {
            let name = s["name"].as_str().unwrap();
            let (owner, d) = source(name).unwrap();
            let fields = d.fields.iter().map(|f| (*f).to_owned()).collect();
            (owner, name.to_owned(), d.record.to_owned(), fields)
        })
        .collect();
    let reviewed: Vec<(String, String, String, Vec<String>)> = REVIEWED_PUBLIC_SOURCES
        .iter()
        .filter(|r| r.4)
        .map(|r| {
            let fields = r.3.iter().map(|f| (*f).to_owned()).collect();
            (r.0.to_owned(), r.1.to_owned(), r.2.to_owned(), fields)
        })
        .collect();
    assert_eq!(
        registered, reviewed,
        "a public source changed: review it and update REVIEWED_PUBLIC_SOURCES"
    );
}

fn agent_ctx(perms: &[&str]) -> Ctx {
    Ctx::system(Actor {
        sub: "agent".into(),
        username: "agent".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind: ActorKind::Agent,
    })
}

/// An agent that may read the knowledge base can search it unattended.
#[tokio::test]
async fn agent_with_kb_read_can_search() {
    let (_app, state, _d) = setup().await;
    let ctx = agent_ctx(&["kb_source:read"]);
    let out = state
        .commands
        .run(&ctx, "knowledge.search", json!({"query": "x"}))
        .await;
    assert!(
        out.is_ok(),
        "agent with kb_source:read was stopped: {out:?}"
    );
}

/// Auto never widens permission: an agent without `kb_source:read` is refused.
#[tokio::test]
async fn agent_without_kb_read_cannot_search() {
    let (_app, state, _d) = setup().await;
    let ctx = agent_ctx(&[]);
    let out = state
        .commands
        .run(&ctx, "knowledge.search", json!({"query": "x"}))
        .await;
    assert!(
        matches!(out, Err(CommandError::Forbidden { .. })),
        "expected Forbidden, got {out:?}"
    );
}

/// Hard gate (#211): the cancel link's origin is trusted only from the
/// server's booking routes. A signed-in `/v1` caller that sends
/// `cancel_base` books, but no SMS points anywhere it chose and no cancel
/// token is stored.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn v1_caller_cannot_set_cancel_base() {
    let (app, state, _d) = setup().await;
    let cookie = login(&app).await;
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let make = |t: &'static str, data: Value| {
        let (state, owner) = (state.clone(), owner.clone());
        async move {
            state
                .commands
                .run(&owner, &format!("{t}.create"), json!({ "data": data }))
                .await
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_owned()
        }
    };
    make(
        "booking_settings",
        json!({"key": "site", "sms_code": false, "min_notice_min": 0}),
    )
    .await;
    let loc = make("location", json!({"name": "کلینیک"})).await;
    let svc = make(
        "service",
        json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
    )
    .await;
    let p = make("provider", json!({"name": "دکتر", "location": loc})).await;
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu", "fri"] {
        make(
            "availability_rule",
            json!({"provider": p, "weekday": wd, "start": "00:00", "end": "23:55"}),
        )
        .await;
    }
    make("provider_service", json!({"provider": p, "service": svc})).await;

    let run = |name: &'static str, body: Value| {
        let (app, cookie) = (app.clone(), cookie.clone());
        async move {
            let res = app
                .oneshot(req(
                    "POST",
                    &format!("/v1/commands/{name}"),
                    Some(&cookie),
                    &[],
                    Some(body),
                ))
                .await
                .unwrap();
            let status = res.status();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            (
                status,
                serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
            )
        }
    };
    let (_, days) = run(
        "appointment.find_slots",
        json!({"service": svc, "provider": p}),
    )
    .await;
    // Not today: late in the Tehran evening today has fewer than two slots
    // left (#351). Tomorrow is a full day, as in kernel_invariants.
    let day = days["days"]
        .as_array()
        .unwrap()
        .iter()
        .skip(1)
        .find(|d| d["free"] == true)
        .expect("a free day")["date"]
        .clone();
    let (_, slots) = run(
        "appointment.find_slots",
        json!({"service": svc, "provider": p, "day": day}),
    )
    .await;
    let token = slots["slots"][0]["token"].clone();
    let start = slots["slots"][1]["start"].clone();
    let evil = "https://evil.example";
    let (s1, held) = run(
        "appointment.hold",
        json!({"token": token, "name": "مریم", "mobile": "09121234567", "answers": {},
               "cancel_base": evil}),
    )
    .await;
    assert_eq!(s1, StatusCode::OK, "{held}");
    let (s2, booked) = run(
        "appointment.book",
        json!({"service": svc, "provider": p, "start": start, "name": "مریم",
               "mobile": "09121234567", "answers": {}, "idempotency_key": "gate",
               "notify": true, "cancel_base": evil}),
    )
    .await;
    assert_eq!(s2, StatusCode::OK, "{booked}");

    let bodies: Vec<String> = sqlx::query_scalar("SELECT body FROM outbox WHERE channel = 'sms'")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert!(
        bodies
            .iter()
            .all(|b| !b.contains("evil.example") && !b.contains("/b/cancel/")),
        "{bodies:?}"
    );
    let hashes: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT json_extract(data, '$.cancel_token_hash') FROM appointments_booking",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();
    assert_eq!(hashes, vec![None, None]);
}

// Every table of a site has its line in `docs/architecture/TABLES.md`.

/// The cells of each row of the page's table, by the table's name.
fn listed_tables() -> std::collections::BTreeMap<String, Vec<String>> {
    let page = include_str!("../../../docs/architecture/TABLES.md");
    let mut rows = std::collections::BTreeMap::new();
    for line in page.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_owned())
            .collect();
        let name = cells[0].trim_matches('`').to_owned();
        assert!(
            rows.insert(name.clone(), cells).is_none(),
            "{name} has two lines"
        );
    }
    rows
}

#[test]
fn every_line_of_the_tables_page_is_filled() {
    let mut owners: Vec<String> = ["kernel", "engine", "server", "database", "site"]
        .map(str::to_owned)
        .into();
    let modules = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules");
    for entry in std::fs::read_dir(modules).unwrap() {
        owners.push(entry.unwrap().file_name().into_string().unwrap());
    }
    for (name, cells) in listed_tables() {
        assert!(
            cells.len() == 5 && cells.iter().all(|c| !c.is_empty()),
            "{name}: name, owner, personal, export and erasing, each filled: {cells:?}"
        );
        assert!(owners.contains(&cells[1]), "{name}: owner {}", cells[1]);
        assert!(
            ["yes", "points", "no"].contains(&cells[2].as_str()),
            "{name}: personal is yes, points or no"
        );
    }
}

/// A table with no line is red in any build. A line with no table is red where
/// every feature is built in, since a smaller build lacks a module's tables.
#[tokio::test]
async fn every_table_of_a_fresh_site_has_its_line() {
    let (_app, state, _dir) = setup().await;
    let tables: std::collections::BTreeSet<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(&state.pool)
            .await
            .unwrap()
            .into_iter()
            .collect();
    let listed = listed_tables();
    // A search index's own tables go with the index's line.
    let shadow_of = |t: &str| {
        ["_config", "_content", "_data", "_docsize", "_idx"]
            .iter()
            .any(|end| t.strip_suffix(end).is_some_and(|i| listed.contains_key(i)))
    };
    let no_line: Vec<&String> = tables
        .iter()
        .filter(|t| !listed.contains_key(*t) && !shadow_of(t))
        .collect();
    assert!(
        no_line.is_empty(),
        "docs/architecture/TABLES.md: tables with no line {no_line:?}"
    );
    if cfg!(all(
        feature = "aliases",
        feature = "appointments",
        feature = "cad",
        feature = "channels",
        feature = "charges",
        feature = "content",
        feature = "journeys",
        feature = "leads",
        feature = "licenses",
        feature = "mcp",
        feature = "redirects",
        feature = "seo",
        feature = "shop",
        feature = "studio",
        feature = "work"
    )) {
        let gone: Vec<&String> = listed.keys().filter(|n| !tables.contains(*n)).collect();
        assert!(
            gone.is_empty(),
            "docs/architecture/TABLES.md: lines with no table {gone:?}"
        );
    }
}

/// Columns named like a key that the query box may read, and why.
const READABLE: &[(&str, &str, &str)] = &[
    ("document_version", "hash", "of a document's bytes"),
    (
        "engine_approval",
        "content_hash",
        "of what is to be approved",
    ),
    ("engine_config_version", "hash", "of a configuration"),
    ("engine_run", "config_hash", "of a run's configuration"),
    ("engine_step", "input_hash", "of a step's input"),
    ("event_log", "hash", "the chain's link over the event"),
    ("event_log", "prev_hash", "the link before it"),
    (
        "event_log",
        "before",
        "the fields a record declares non-personal",
    ),
    (
        "event_log",
        "after",
        "the fields a record declares non-personal",
    ),
    ("engine_run", "code_version", "the build that ran"),
    ("licenses_license", "code", "a licence type's public number"),
    ("outbox", "provider_code", "the sending service's answer"),
    (
        "mcp_api_idempotency",
        "request_hash",
        "of a repeated request",
    ),
    ("proposal", "content_hash", "of what is proposed"),
];

/// Every table of this build, so the leg with all features walks them all.
#[tokio::test]
async fn columns_named_like_a_key_are_hidden() {
    let (_, state, _d) = setup().await;
    let mut open = Vec::new();
    for table in karb_daftar::catalogue(&state.pool, &[]).await.unwrap() {
        for spec in &table.columns {
            let name = spec.column.name.as_str();
            let key = name
                .split('_')
                .any(|w| ["hash", "token", "secret", "password", "code"].contains(&w))
                || matches!(
                    (table.name.as_str(), name),
                    ("outbox", "body") | ("event_log", "before" | "after")
                );
            let named = READABLE.iter().any(|r| (r.0, r.1) == (&table.name, name))
                || karb_daftar::catalogue::not_in_query().any(|c| c == (table.name.as_str(), name));
            if key && !named && spec.column.mask != karb_daftar::types::Mask::Hidden {
                open.push(format!("{}.{name}", table.name));
            }
        }
    }
    assert!(open.is_empty(), "hide each, or name why not: {open:?}");
}

#[tokio::test]
async fn views_write_their_joins_with_on() {
    let (_, state, _d) = setup().await;
    let views: Vec<(String, String)> =
        sqlx::query_as("SELECT name, sql FROM sqlite_schema WHERE type = 'view'")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    for (name, sql) in views {
        let other = sql
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|w| w.eq_ignore_ascii_case("using") || w.eq_ignore_ascii_case("natural"));
        assert!(!other, "{name}: {sql}");
    }
}
