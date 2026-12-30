//! A command declared for the site's jobs alone (`Caller::JOBS`) is refused
//! to a person, whatever rights they hold, and to an assistant and a visitor.
//! The money commands are among them.

use karb_core::{
    auth::{Actor, ActorKind},
    command::{Caller, CommandError},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::build_app;
use serde_json::json;

const MONEY: &[&str] = &[
    "payment.reconcile",
    "entitlement.expire",
    "subscription.scan",
    "wallet.hold.expire",
    "wallet.hold.sweep",
];

#[tokio::test]
async fn a_command_for_jobs_alone_refuses_everyone_else() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let names: Vec<String> = state
        .commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    let jobs: Vec<&String> = names
        .iter()
        .filter(|n| state.commands.callers(n) == Some(Caller::JOBS))
        .collect();
    for money in MONEY {
        assert!(jobs.iter().any(|n| n == money), "{money} is for jobs alone");
    }
    let mut ran = Vec::new();
    for kind in [ActorKind::Human, ActorKind::Agent, ActorKind::Visitor] {
        let ctx = Ctx::system(Actor {
            sub: "someone".into(),
            username: "someone".into(),
            perms: vec!["*:*".into()],
            kind,
        });
        for name in &jobs {
            match state.commands.run(&ctx, name, json!({})).await {
                Err(CommandError::Forbidden { .. }) => {}
                other => ran.push(format!("{kind:?} {name}: {other:?}")),
            }
        }
    }
    assert!(ran.is_empty(), "ran a command for jobs alone: {ran:#?}");
}
