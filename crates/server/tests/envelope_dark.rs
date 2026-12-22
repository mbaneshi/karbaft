//! The envelope spine ships dark (#575): on a booted site no module has
//! declared a channel or a type, so the registry is empty and nothing can
//! be admitted, and it registers no command. CI runs this for both builds: every default feature, and
//! `--no-default-features --features leads`.

use axum::{
    body::Body,
    http::{Request, header},
};
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::build_app;
use serde_json::json;
use tower::ServiceExt;

fn actor(kind: ActorKind) -> Ctx {
    Ctx::system(Actor {
        sub: "u1".into(),
        username: "u".into(),
        perms: vec!["*:*".into()],
        kind,
    })
}

#[tokio::test]
async fn a_booted_site_declares_no_channel_and_no_type() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    assert!(
        state.envelopes.registry().is_empty(),
        "a module of this build declares an envelope channel or type"
    );
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM envelope")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn no_command_and_no_route_admits_an_envelope() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let list = state.commands.list();
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .filter(|n| n.starts_with("envelope."))
        .collect();
    assert!(names.is_empty(), "{names:?}");

    // The names an earlier draft had are unknown to every kind of caller.
    for name in [
        "envelope.admit",
        "envelope.send",
        "envelope.accept_artifact",
    ] {
        for kind in [ActorKind::Visitor, ActorKind::Agent, ActorKind::Human] {
            let refused = state.commands.run(&actor(kind), name, json!({})).await;
            assert!(refused.is_err(), "{name} as {kind:?}");
        }
        let req = Request::post(format!("/v1/commands/{name}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert!(res.status().is_client_error(), "{name}: {}", res.status());
    }
}
