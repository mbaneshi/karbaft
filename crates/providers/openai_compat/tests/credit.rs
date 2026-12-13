//! `avalai_credit` against a local stub of `GET /user/v1/credit`.

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use karb_core::capability::CapabilityError;
use karb_provider_openai_compat::{AvalaiCredit, OpenAiCompat};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Seen = Arc<Mutex<Vec<Option<String>>>>;

/// Serves `reply` at `/user/v1/credit`; records each request's
/// `Authorization` header. Returns the provider (base `/v1`) and the log.
async fn serve(status: StatusCode, reply: Value) -> (OpenAiCompat, Seen) {
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let app = Router::new().route(
        "/user/v1/credit",
        get(move |headers: HeaderMap| {
            let (log, reply) = (log.clone(), reply.clone());
            async move {
                log.lock().unwrap().push(
                    headers
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned),
                );
                let resp: Response = (status, Json(reply)).into_response();
                resp
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let p = OpenAiCompat::new(
        "avalai".into(),
        format!("http://{addr}/v1").parse().unwrap(),
        Some("sk-test".into()),
        "m".into(),
        Duration::from_secs(5),
    )
    .unwrap();
    (p, seen)
}

#[tokio::test]
async fn avalai_credit_reads_balance_and_rate() {
    let (p, seen) = serve(
        StatusCode::OK,
        json!({"remaining_irt": 500000, "exchange_rate": 115250.5}),
    )
    .await;
    assert_eq!(
        p.avalai_credit().await.unwrap(),
        AvalaiCredit {
            remaining_irt: 500_000,
            exchange_rate: 115_250.5,
        }
    );
    assert_eq!(
        seen.lock().unwrap().as_slice(),
        [Some("Bearer sk-test".to_owned())]
    );
}

#[tokio::test]
async fn avalai_credit_accepts_numeric_strings() {
    let (p, _) = serve(
        StatusCode::OK,
        json!({"remaining_irt": "1234.9", "exchange_rate": " 115250 "}),
    )
    .await;
    // A fractional toman balance is rounded down: never more than there is.
    assert_eq!(
        p.avalai_credit().await.unwrap(),
        AvalaiCredit {
            remaining_irt: 1_234,
            exchange_rate: 115_250.0,
        }
    );
}

#[tokio::test]
async fn avalai_credit_maps_http_failures() {
    let (p, _) = serve(StatusCode::UNAUTHORIZED, json!({})).await;
    assert!(matches!(
        p.avalai_credit().await,
        Err(CapabilityError::Auth)
    ));
    let (p, _) = serve(StatusCode::TOO_MANY_REQUESTS, json!({})).await;
    assert!(matches!(
        p.avalai_credit().await,
        Err(CapabilityError::Quota)
    ));
    let (p, _) = serve(StatusCode::BAD_GATEWAY, json!({})).await;
    assert!(matches!(
        p.avalai_credit().await,
        Err(CapabilityError::Unavailable(_))
    ));
}

#[tokio::test]
async fn avalai_credit_rejects_a_body_without_the_fields() {
    for body in [
        json!({}),
        json!({"remaining_irt": 5}),
        json!({"remaining_irt": "lots", "exchange_rate": 1}),
        json!({"remaining_irt": 5, "exchange_rate": null}),
    ] {
        let (p, _) = serve(StatusCode::OK, body.clone()).await;
        assert!(
            matches!(p.avalai_credit().await, Err(CapabilityError::Other(_))),
            "{body}"
        );
    }
}
