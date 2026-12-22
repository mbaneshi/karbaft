//! The envelope spine ships dark (#575): its commands exist, no visitor or
//! agent runs them, and a real site declares no channel, so nothing is
//! admitted or sent.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{
    auth::{Actor, ActorKind},
    command::CommandError,
    config::Config,
    ctx::Ctx,
};
use karb_server::app::build_app;
use serde_json::json;
use tower::ServiceExt;

const COMMANDS: [&str; 3] = [
    "envelope.admit",
    "envelope.send",
    "envelope.accept_artifact",
];

fn actor(kind: ActorKind) -> Ctx {
    Ctx::system(Actor {
        sub: "u1".into(),
        username: "u".into(),
        perms: vec!["*:*".into()],
        kind,
    })
}

#[tokio::test]
async fn no_public_route_admits_an_envelope_yet() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();

    let list = state.commands.list();
    for name in COMMANDS {
        let c = list
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        assert_eq!(c["visitor"], false, "{name}");
        assert_eq!(c["autonomy"], "ask", "{name}");
        for kind in [ActorKind::Visitor, ActorKind::Agent] {
            let refused = state.commands.run(&actor(kind), name, json!({})).await;
            assert!(
                matches!(
                    refused,
                    Err(CommandError::Forbidden { .. } | CommandError::NeedsApproval)
                ),
                "{name} as {kind:?}: {refused:?}"
            );
        }
        // Signed out, the command route answers 401.
        let req = Request::post(format!("/v1/commands/{name}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{name}");
    }

    // The product's modules declare no channel: even the owner admits and
    // sends nothing.
    let owner = actor(ActorKind::Human);
    let admit = json!({"type": "message.text", "source": "bale", "principal_kind": "channel",
                       "principal_id": "bale", "payload": {"text": "x"}});
    let send = json!({"type": "message.out.bale", "channel": "bale", "recipient": "c",
                      "body": "x"});
    for (name, input) in [("envelope.admit", admit), ("envelope.send", send)] {
        let refused = state.commands.run(&owner, name, input).await;
        assert!(
            matches!(refused, Err(CommandError::Invalid(_))),
            "{name}: {refused:?}"
        );
    }
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM envelope")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}
