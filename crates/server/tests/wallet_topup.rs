//! C4 over HTTP: an owner opens a top-up, the gateway calls back, the wallet
//! is credited once; with the fake gateway and a fake wallet.

use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use ground_core::{
    auth::create_user,
    capability::{Capabilities, FakePayments},
    config::Config,
    module::Module,
    site::SiteModule,
};
use ground_server::app::{AppState, build_app_with};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    gateway: Arc<FakePayments>,
    _dir: tempfile::TempDir,
}

async fn setup(with_gateway: bool) -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        trust_proxy: false,
        sms: vec![],
        wallet: None,
        zibal: None,
    };
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let gateway = Arc::new(FakePayments::default());
    let caps = if with_gateway {
        Capabilities::default().with_payments(gateway.clone())
    } else {
        Capabilities::default()
    };
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    T {
        app,
        state,
        gateway,
        _dir: dir,
    }
}

/// The real wallet's balance: the callback credits the wallet primitive.
async fn balance(t: &T) -> i64 {
    ground_core::wallet::status(&t.state.pool)
        .await
        .unwrap()
        .balance_rial
}

async fn topups(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM ledger_entry WHERE kind = 'topup'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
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

async fn json_of(res: Response<Body>) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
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

async fn topup(t: &T, cookie: Option<&str>, amount: i64) -> Response<Body> {
    t.app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/wallet/topup",
            cookie,
            Some(json!({"amount_rial": amount})),
        ))
        .await
        .unwrap()
}

async fn callback(t: &T, query: &str) -> String {
    let res = t
        .app
        .clone()
        .oneshot(req("GET", &format!("/pay/callback?{query}"), None, None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    res.headers()[header::LOCATION].to_str().unwrap().to_owned()
}

#[tokio::test]
async fn topup_callback_credits_once_and_redirects_to_the_dashboard() {
    let t = setup(true).await;
    let cookie = login(&t.app).await;
    let res = topup(&t, Some(&cookie), 500_000).await;
    assert_eq!(res.status(), StatusCode::OK);
    let start = json_of(res).await;
    let track = start["track_id"].as_str().unwrap().to_owned();
    assert!(start["redirect_url"].as_str().unwrap().contains(&track));
    // The gateway is told to come back to this site's callback.
    assert!(
        start["redirect_url"]
            .as_str()
            .unwrap()
            .contains("127.0.0.1%2Fpay%2Fcallback")
    );

    t.gateway.pay(&track);
    // `success=0` from the browser is not trusted either way: verify decides.
    let loc = callback(&t, &format!("trackId={track}&success=0&status=2")).await;
    assert_eq!(loc, "/admin/wallet?topup=ok");
    assert_eq!(balance(&t).await, 500_000);

    // Replays credit nothing more.
    for _ in 0..2 {
        let loc = callback(&t, &format!("trackId={track}&success=1&status=2")).await;
        assert_eq!(loc, "/admin/wallet?topup=ok");
    }
    assert_eq!(balance(&t).await, 500_000);
    assert_eq!(topups(&t).await, 1);
}

#[tokio::test]
async fn unpaid_unknown_and_missing_track_ids_credit_nothing() {
    let t = setup(true).await;
    let cookie = login(&t.app).await;
    let start = json_of(topup(&t, Some(&cookie), 500_000).await).await;
    let track = start["track_id"].as_str().unwrap();
    assert_eq!(
        callback(&t, &format!("trackId={track}&success=1")).await,
        "/admin/wallet?topup=failed"
    );
    assert_eq!(
        callback(&t, "trackId=424242&success=1").await,
        "/admin/wallet?topup=unknown"
    );
    assert_eq!(
        callback(&t, "success=1").await,
        "/admin/wallet?topup=unknown"
    );
    assert_eq!(balance(&t).await, 0);
}

#[tokio::test]
async fn topup_needs_a_signed_in_owner_and_valid_amount() {
    let t = setup(true).await;
    assert_eq!(
        topup(&t, None, 500_000).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let cookie = login(&t.app).await;
    let res = topup(&t, Some(&cookie), 5).await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json_of(res).await["error_codes"]["/amount_rial"], "minimum");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_intent")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn topup_without_a_gateway_is_refused() {
    let t = setup(false).await;
    let cookie = login(&t.app).await;
    let res = topup(&t, Some(&cookie), 500_000).await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(json_of(res).await["code"], "capability.missing");
}

#[tokio::test]
async fn agents_never_see_the_topup_command() {
    let t = setup(true).await;
    let owner = ground_core::auth::Actor {
        sub: "u".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ground_core::auth::ActorKind::Human,
    };
    let agent = ground_core::auth::Actor::agent_for(&owner);
    let listed = t.state.commands.list_for(&agent);
    assert!(
        !listed
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "wallet.topup_request")
    );
    let ctx = ground_core::ctx::Ctx::system(agent);
    let r = t
        .state
        .commands
        .run(
            &ctx,
            "wallet.topup_request",
            json!({"amount_rial": 500_000}),
        )
        .await;
    assert!(matches!(
        r,
        Err(ground_core::command::CommandError::Forbidden { .. })
    ));
}
