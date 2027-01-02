//! CRM v1 through the real module list: references, an audited pipeline
//! (discovered → proposal), masked contact data and an audited export.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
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

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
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
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

/// Status, parsed body (Null if not JSON) and raw text.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let res = app
        .clone()
        .oneshot(req(method, uri, Some(cookie), body))
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::Null),
        text,
    )
}

async fn create(app: &Router, c: &str, type_: &str, data: Value) -> String {
    let (s, out, _) = call(
        app,
        "POST",
        &format!("/v1/entities/{type_}"),
        c,
        Some(json!({ "data": data })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{type_}: {out}");
    out["id"].as_str().unwrap().to_owned()
}

fn clinic() -> Value {
    json!({
        "name": "کلینیک دندان نمونه",
        "category": "dental clinic",
        "city": "شیراز",
        "phone": "+987136000000",
        "source": "osm",
        "source_ref": "osm:node/1",
        "verification": "unverified",
        "usage_restrictions": "ODbL"
    })
}

#[tokio::test]
async fn crm_module_is_registered_with_nine_entities() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (s, mods, _) = call(&app, "GET", "/v1/modules", &c, None).await;
    assert_eq!(s, StatusCode::OK);
    let crm = mods
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "crm")
        .expect("crm module listed");
    assert_eq!(crm["enabled"], true);
    let types: Vec<&str> = crm["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        types,
        [
            "crm_business",
            "crm_contact",
            "crm_opportunity",
            "crm_activity",
            "crm_growth_asset",
            "crm_outreach_draft",
            "crm_outreach_settings",
            "crm_site_audit",
            "crm_offer_reply"
        ]
    );
}

#[tokio::test]
async fn opportunity_moves_to_proposal_with_an_audit_trail() {
    let (app, state, _dir) = setup().await;
    let c = login(&app).await;
    let biz = create(&app, &c, "crm_business", clinic()).await;

    // A reference to a business that does not exist is refused.
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/entities/crm_opportunity",
        &c,
        Some(json!({"data": {"business": "nope", "title": "x"}})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{out}");

    let opp = create(
        &app,
        &c,
        "crm_opportunity",
        json!({"business": biz, "title": "سایت و نوبت‌دهی", "estimated_value_rial": 300_000_000}),
    )
    .await;
    let (_, got, _) = call(
        &app,
        "GET",
        &format!("/v1/entities/crm_opportunity/{opp}"),
        &c,
        None,
    )
    .await;
    assert_eq!(got["data"]["stage"], "discovered");
    // Money is whole rials (ADR 0003); toman exists only on screen.
    assert_eq!(got["data"]["estimated_value_rial"], 300_000_000);
    assert!(got["data"].get("estimated_value_toman").is_none(), "{got}");

    // Each pipeline move is a plain audited update (what the board sends).
    let mut version = 1;
    let mut data = got["data"].clone();
    for stage in ["qualified", "contacted", "responded", "meeting", "proposal"] {
        data["stage"] = json!(stage);
        let (s, out, _) = call(
            &app,
            "PUT",
            &format!("/v1/entities/crm_opportunity/{opp}"),
            &c,
            Some(json!({"data": data, "version": version})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{stage}: {out}");
        version = out["version"].as_i64().unwrap();
    }

    // Lost without a reason is refused.
    data["stage"] = json!("lost");
    let (s, out, _) = call(
        &app,
        "PUT",
        &format!("/v1/entities/crm_opportunity/{opp}"),
        &c,
        Some(json!({"data": data, "version": version})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{out}");

    let (s, revs, _) = call(
        &app,
        "GET",
        &format!("/v1/entities/crm_opportunity/{opp}/revisions"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let stages: Vec<&str> = revs["items"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .map(|r| r["data"]["stage"].as_str().unwrap())
        .collect();
    assert_eq!(
        stages,
        [
            "discovered",
            "qualified",
            "contacted",
            "responded",
            "meeting",
            "proposal"
        ]
    );
    let events: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, actor_kind FROM event_log WHERE entity_type = 'crm_opportunity'
         AND entity_id = ? ORDER BY seq",
    )
    .bind(&opp)
    .fetch_all(&state.pool)
    .await
    .unwrap();
    assert_eq!(events.len(), 6);
    assert_eq!(events[0].0, "crm_opportunity.created");
    assert!(
        events[1..]
            .iter()
            .all(|(e, k)| e == "crm_opportunity.updated" && k == "human")
    );

    // A business with an opportunity cannot be deleted.
    let (s, out, _) = call(
        &app,
        "DELETE",
        &format!("/v1/entities/crm_business/{biz}?version=1"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{out}");
}

#[tokio::test]
async fn contact_data_is_masked_and_the_export_is_audited() {
    let (app, state, _dir) = setup().await;
    let c = login(&app).await;
    let biz = create(&app, &c, "crm_business", clinic()).await;
    let contact = create(
        &app,
        &c,
        "crm_contact",
        json!({
            "business": biz,
            "name": "دکتر نمونه",
            "role": "پزشک",
            "phone": "09121234567",
            "email": "doctor@example.test",
            "how_obtained": "کارت ویزیت"
        }),
    )
    .await;

    // Daftar lists the row with name, phone and email masked.
    let (s, page, text) = call(
        &app,
        "GET",
        "/v1/daftar/tables/crm_crm_contact/rows",
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{page}");
    let cells = &page["rows"][0]["cells"];
    for f in ["name", "phone", "email", "consent_note"] {
        assert_eq!(
            cells[format!("data.{f}")],
            json!({"state": "masked"}),
            "{f}"
        );
    }
    assert_eq!(cells["data.role"]["value"], "پزشک");
    assert!(!text.contains("09121234567") && !text.contains("doctor@"));

    // Nor does the change history carry them.
    let (_, revs, text) = call(
        &app,
        "GET",
        &format!("/v1/entities/crm_contact/{contact}/revisions"),
        &c,
        None,
    )
    .await;
    assert!(revs["items"].is_array());
    assert!(!text.contains("09121234567"), "{text}");

    // The export carries the values and leaves an audit event.
    let (s, _, csv) = call(
        &app,
        "POST",
        "/v1/daftar/export",
        &c,
        Some(json!({"table": "crm_crm_contact"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(csv.contains("09121234567"));
    let (event, after): (String, String) = sqlx::query_as(
        "SELECT event, after FROM event_log WHERE entity_type = 'data' ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(event, "data.exported");
    assert!(after.contains("crm_crm_contact"), "{after}");
    assert!(!after.contains("09121234567"), "{after}");
}

/// The real retention sweep erases a contact whose business went quiet 24
/// months ago, keeps one with a live deal, and logs the purge without values.
#[tokio::test]
async fn retention_sweep_erases_contacts_of_idle_businesses() {
    use std::sync::Arc;
    let (app, state, _dir) = setup().await;
    let c = login(&app).await;
    let idle = create(&app, &c, "crm_business", clinic()).await;
    let mut live_biz = clinic();
    live_biz["source_ref"] = json!("osm:node/2");
    let live = create(&app, &c, "crm_business", live_biz).await;
    let lost = create(
        &app,
        &c,
        "crm_opportunity",
        json!({"business": idle, "title": "قدیمی"}),
    )
    .await;
    create(
        &app,
        &c,
        "crm_opportunity",
        json!({"business": live, "title": "در جریان"}),
    )
    .await;
    let person = |b: &str| json!({"business": b, "name": "دکتر نمونه", "phone": "09121234567"});
    let gone = create(&app, &c, "crm_contact", person(&idle)).await;
    let kept = create(&app, &c, "crm_contact", person(&live)).await;
    for (table, id) in [
        ("crm_crm_opportunity", &lost),
        ("crm_crm_contact", &gone),
        ("crm_crm_contact", &kept),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET created_at = '2024-01-01T00:00:00.000Z',
             updated_at = '2024-01-01T00:00:00.000Z' WHERE id = ?"
        )))
        .bind(id)
        .execute(&state.pool)
        .await
        .unwrap();
    }
    let report = karb_core::retention::sweep(
        &state.pool,
        &state.modules.retained_entities(),
        Arc::new(karb_core::clock::SystemClock),
    )
    .await
    .unwrap();
    assert_eq!(report.purged, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT id FROM crm_crm_contact")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(left, vec![kept]);
    let (event, after): (String, Option<String>) =
        sqlx::query_as("SELECT event, after FROM event_log WHERE entity_id = ? ORDER BY seq DESC")
            .bind(&gone)
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(event, "crm_contact.purged");
    assert!(after.is_none_or(|a| !a.contains("0912")));
}

/// The server timer runs `crm.pulse.run` as the system with `crm:system`; the
/// pulse is off by default, so the run reports `ran: false`. An agent (even
/// holding every permission) and a visitor are both refused.
#[tokio::test]
async fn crm_pulse_runs_as_system_and_an_agent_is_refused() {
    use karb_core::{
        auth::{Actor, ActorKind},
        ctx::Ctx,
    };
    let (_app, state, _d) = setup().await;

    let system = Ctx::system(Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    });
    let out = state
        .commands
        .run(&system, "crm.pulse.run", json!({}))
        .await
        .expect("the system actor runs the pulse");
    assert_eq!(out["ran"], json!(false), "the pulse is off by default");

    let agent = Ctx::system(Actor {
        sub: "agent".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    assert!(
        state
            .commands
            .run(&agent, "crm.pulse.run", json!({}))
            .await
            .is_err(),
        "an agent must not run the pulse"
    );

    let visitor = Ctx::system(Actor::visitor(vec![]));
    assert!(
        state
            .commands
            .run(&visitor, "crm.pulse.run", json!({}))
            .await
            .is_err(),
        "a visitor must not run the pulse"
    );
}

/// `crm.opportunity.mark_won` is `Ask`: an agent needs approval and a visitor
/// is refused, whatever permissions they hold.
#[tokio::test]
async fn crm_mark_won_needs_approval_for_an_agent_and_refuses_a_visitor() {
    use karb_core::{
        auth::{Actor, ActorKind},
        command::CommandError,
        ctx::Ctx,
    };
    let (_app, state, _d) = setup().await;
    let input = json!({"opportunity": "nope"});

    let agent = Ctx::system(Actor {
        sub: "agent".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    assert!(matches!(
        state
            .commands
            .run(&agent, "crm.opportunity.mark_won", input.clone())
            .await,
        Err(CommandError::NeedsApproval)
    ));

    let visitor = Ctx::system(Actor::visitor(vec![]));
    assert!(matches!(
        state
            .commands
            .run(&visitor, "crm.opportunity.mark_won", input)
            .await,
        Err(CommandError::Forbidden { .. })
    ));
}
