//! `GET /v1/wallet` and `/v1/wallet/ledger`, and the agent's 402 (#59).

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::FakeAi,
    config::Config,
    ctx::Ctx,
    module::Capabilities,
    site::SiteModule,
    wallet::{self, WalletCtx},
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

/// The same in one test run and never written here.
fn test_password() -> String {
    format!("pw-{}-wallet", std::process::id())
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": test_password()}).to_string(),
                ))
                .unwrap(),
        )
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

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn setup(caps: Capabilities) -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, vec![Box::new(SiteModule)], caps)
        .await
        .unwrap();
    // `assistant_parity` runs this file again with the site's switch on.
    if module_path!().starts_with("assistant_parity") {
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at)
             VALUES ('assistant', 1, 'test', '2026-12-22T00:00:00.000Z')",
        )
        .execute(&state.pool)
        .await
        .unwrap();
    }
    create_user(&state.pool, "owner", &test_password(), "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    (app, state, owner, dir)
}

async fn fund(state: &AppState, rial: i64) {
    let ctx = Ctx::system(Actor::system());
    wallet::topup(&WalletCtx::new(&state.pool, &ctx), rial, "seed")
        .await
        .unwrap();
}

#[tokio::test]
async fn wallet_needs_a_session_and_starts_in_free_mode() {
    let (app, _state, owner, _dir) = setup(Capabilities::default()).await;
    let (status, _) = call(&app, "GET", "/v1/wallet", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body) = call(&app, "GET", "/v1/wallet", Some(&owner), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["mode"], "free");
    assert_eq!(body["balance_rial"], 0);
}

#[tokio::test]
async fn wallet_and_ledger_show_topups_and_holds() {
    let (app, state, owner, _dir) = setup(Capabilities::default()).await;
    fund(&state, 500_000).await;
    let ctx = Ctx::system(Actor::system());
    wallet::hold(&WalletCtx::new(&state.pool, &ctx), "sms", "otp-1", 2_000)
        .await
        .unwrap();
    let (_, body) = call(&app, "GET", "/v1/wallet", Some(&owner), None).await;
    assert_eq!(body["mode"], "prepaid");
    assert_eq!(body["balance_rial"], 500_000);
    assert_eq!(body["held_rial"], 2_000);
    assert_eq!(body["available_rial"], 498_000);
    assert_eq!(body["holds"][0]["capability"], "sms");

    let (status, body) = call(&app, "GET", "/v1/wallet/ledger?limit=1", Some(&owner), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"][0]["kind"], "hold");
    let next = body["next"].as_i64().expect("a next cursor");
    let (_, body) = call(
        &app,
        "GET",
        &format!("/v1/wallet/ledger?before={next}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(body["items"][0]["kind"], "topup");
    assert_eq!(body["next"], Value::Null);
}

#[tokio::test]
async fn wallet_is_forbidden_without_permission() {
    let (app, state, _owner, _dir) = setup(Capabilities::default()).await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "editor", &test_password(), "editor")
        .await
        .unwrap();
    let editor = login(&app, "editor").await;
    let (status, _) = call(&app, "GET", "/v1/wallet", Some(&editor), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(&app, "GET", "/v1/wallet/ledger", Some(&editor), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn topup_is_not_a_public_command() {
    let (app, _state, owner, _dir) = setup(Capabilities::default()).await;
    let (status, body) = call(
        &app,
        "POST",
        "/v1/commands/wallet.topup",
        Some(&owner),
        Some(json!({"amount_rial": 1000, "reference": "x"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn chat_without_funds_is_402_insufficient_funds() {
    let fake = Arc::new(FakeAi::default());
    let (app, state, owner, _dir) = setup(Capabilities::default().with_ai(fake.clone())).await;
    fund(&state, 100).await;
    let (status, body) = call(
        &app,
        "POST",
        "/v1/agent/chat",
        Some(&owner),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{body}");
    assert_eq!(body["code"], "wallet.insufficient_funds");
    assert!(fake.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn owner_cannot_change_prices_and_sees_them_read_only() {
    let (app, state, owner, _dir) = setup(Capabilities::default()).await;
    let (_, schema) = call(&app, "GET", "/v1/schema", Some(&owner), None).await;
    assert!(!schema.to_string().contains("price_list"), "{schema}");
    let (status, _) = call(
        &app,
        "PUT",
        "/v1/settings/price_list",
        Some(&owner),
        Some(json!({"value": {"ai_hold_rial": 0}, "version": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for name in ["wallet.prices.set", "wallet.set_prices", "wallet.topup"] {
        let (status, _) = call(
            &app,
            "POST",
            &format!("/v1/commands/{name}"),
            Some(&owner),
            Some(json!({"ai_hold_rial": 0})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{name}");
    }
    let (status, _) = call(
        &app,
        "PUT",
        "/v1/wallet",
        Some(&owner),
        Some(json!({"prices": {"ai_hold_rial": 0}})),
    )
    .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    let (_, body) = call(&app, "GET", "/v1/wallet", Some(&owner), None).await;
    assert_eq!(body["prices_source"], "default");
    assert_eq!(body["prices"]["ai_hold_rial"], 50_000);
    let (p, _) = wallet::prices(&state.pool, None).await.unwrap();
    assert_eq!(p, wallet::PriceList::default());
}

/// A module whose pages or jobs ask a read of the kernel's that is a screen's.
struct Asks(&'static str);

impl karb_core::module::Module for Asks {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, _: &mut karb_core::module::ModuleBuilder) {}
}

#[tokio::test]
async fn a_module_that_asks_for_the_wallet_stops_the_start() {
    for name in [
        "kernel.wallet",
        "kernel.wallet_ledger",
        "kernel.wallet_features",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let manifest = format!(
            "id = \"peek\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\nasks = [\"{name}\"]\n"
        );
        let modules: Vec<Box<dyn karb_core::module::Module>> =
            vec![Box::new(Asks(manifest.leak()))];
        let built = build_app_with(
            Config::minimal(dir.path()),
            modules,
            Capabilities::default(),
        )
        .await;
        let why = format!("{:#}", built.err().expect("the start stops"));
        assert!(why.contains("no such read"), "{why}");
    }
}

/// The screen reads answer what `/v1/wallet` answers, on a wallet with an open
/// hold, with the default prices and with the config's.
#[tokio::test]
async fn the_wallet_reads_answer_the_same_numbers() {
    for priced in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::minimal(dir.path());
        if priced {
            let prices: wallet::PriceList = serde_json::from_value(json!({
                "ai_hold_rial": 70_000,
                "ai_models": [{"model": "*", "prompt_per_1k_rial": 5, "completion_per_1k_rial": 9}],
                "units": [
                    {"capability": "sms", "unit": "message", "rial_per_unit": 900},
                    {"capability": "feature:module:journeys", "unit": "30d", "rial_per_unit": 3},
                    {"capability": "feature:module:absent", "unit": "30d", "rial_per_unit": 4},
                ],
            }))
            .unwrap();
            config.wallet = Some(karb_core::config::WalletConfig {
                prices: Some(prices),
            });
        }
        let (app, state) = build_app_with(config, karb_modules::all(), Capabilities::default())
            .await
            .unwrap();
        create_user(&state.pool, "owner", &test_password(), "admin")
            .await
            .unwrap();
        let owner = login(&app, "owner").await;
        fund(&state, 500_000).await;
        let ctx = Ctx::system(Actor::system());
        wallet::hold(&WalletCtx::new(&state.pool, &ctx), "sms", "otp-1", 2_000)
            .await
            .unwrap();
        let get = async |uri: &str| {
            let (status, body) = call(&app, "GET", uri, Some(&owner), None).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {body}");
            body
        };
        let old = get("/v1/wallet").await;
        let new = get("/v1/reads/kernel.wallet").await;
        for key in ["mode", "balance_rial", "held_rial", "available_rial"] {
            assert_eq!(new["wallet"][key], old[key], "{key}");
        }
        assert_eq!(new["wallet"]["held_rial"], 2_000);
        assert_eq!(new["wallet"]["prices_source"], old["prices_source"]);
        for key in ["ai_hold_rial", "min_charge_rial", "ai_markup_percent"] {
            assert_eq!(new["wallet"][key], old["prices"][key], "{key}");
        }
        assert_eq!(new["holds"], old["holds"]);
        assert_eq!(new["totals"], old["totals"]);
        assert_eq!(new["ai_models"], old["prices"]["ai_models"]);
        // Units: the old answer's, split into features and the rest.
        let features = get("/v1/reads/kernel.wallet_features").await;
        let mut units = new["units"].as_array().unwrap().clone();
        units.extend(features["features"].as_array().unwrap().clone());
        let sorted = |mut all: Vec<Value>| {
            all.sort_by_key(|u| u["capability"].to_string());
            all
        };
        assert_eq!(
            sorted(units),
            sorted(old["prices"]["units"].as_array().unwrap().clone())
        );
        if priced {
            assert_eq!(
                features["features"][0]["capability"],
                "feature:module:journeys"
            );
        }
        for query in ["", "?limit=1", "?limit=999", "?limit=0"] {
            let old = get(&format!("/v1/wallet/ledger{query}")).await;
            let new = get(&format!("/v1/reads/kernel.wallet_ledger{query}")).await;
            assert_eq!(new["entries"], old["items"], "{query}");
            assert_eq!(new["page"]["next"], old["next"], "{query}");
        }
        let next = get("/v1/reads/kernel.wallet_ledger?limit=1").await["page"]["next"].clone();
        let rest = get(&format!("/v1/reads/kernel.wallet_ledger?before={next}")).await;
        assert_eq!(rest["entries"][0]["kind"], "topup");
        for (query, field) in [("before=x", "/before"), ("limit=", "/limit")] {
            let uri = format!("/v1/reads/kernel.wallet_ledger?{query}");
            let (status, body) = call(&app, "GET", &uri, Some(&owner), None).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}: {body}");
            assert!(body["error_codes"][field].is_string(), "{body}");
        }
        // The rights: each read asks its own, and a module's switch is no part of it.
        sqlx::query(
            "INSERT INTO roles (id, name, perms) VALUES ('r-buyer', 'buyer', '[\"entitlement:purchase\"]')",
        )
        .execute(&state.pool)
        .await
        .unwrap();
        create_user(&state.pool, "buyer", &test_password(), "buyer")
            .await
            .unwrap();
        let buyer = login(&app, "buyer").await;
        for (name, buys) in [
            ("kernel.wallet", false),
            ("kernel.wallet_ledger", false),
            ("kernel.wallet_features", true),
        ] {
            let uri = format!("/v1/reads/{name}");
            let (status, _) = call(&app, "GET", &uri, None, None).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}");
            let (status, _) = call(&app, "GET", &uri, Some(&buyer), None).await;
            let wanted = match buys {
                true => StatusCode::OK,
                false => StatusCode::FORBIDDEN,
            };
            assert_eq!(status, wanted, "{name}");
        }
    }
}
