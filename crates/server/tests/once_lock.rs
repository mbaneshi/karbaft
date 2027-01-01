//! A command that reaches outside or moves money says what stops the same
//! thing from happening twice (`Effect`, `OnceBy`). Only running it can say
//! that it does. Here every such command is sent with one confirmation twice
//! in a row and twice at once, and must have one effect. A new command
//! without a sample below makes this red (`docs/door-asks.md`).

use async_trait::async_trait;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::Capabilities,
    command::Commands,
    config::Config,
    policy::RolePolicy,
    sdk::{Autonomy, Command, CommandError, Ctx, Effect, OnceBy},
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

/// How many times each command is raced with itself.
const ROUNDS: usize = 8;

fn owner() -> Ctx {
    Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    })
}

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let modules = karb_modules::all();
    let (_, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    (state, dir)
}

/// The input of one press, new each time, and the event that is its effect.
/// `None`: nobody has written a sample for this command.
async fn sample(state: &AppState, name: &str, round: usize) -> Option<(Value, &'static str)> {
    let run =
        async |name: &str, input: Value| state.commands.run(&owner(), name, input).await.unwrap();
    match name {
        "content.post.send" => {
            if round == 0 {
                let data =
                    json!({"channel": "bale", "handle": "777", "voice": "", "enabled": true});
                run("channel_profile.create", json!({ "data": data })).await;
            }
            let data = json!({"slug": format!("p{round}"), "title": "t", "body": "b",
                              "published": true});
            let post = run("post.create", json!({ "data": data })).await;
            let input = json!({"post_id": post["id"], "post_version": 1});
            Some((input, "content_publication.queued"))
        }
        _ => None,
    }
}

async fn confirmation(commands: &Commands, name: &str, input: &Value) -> String {
    match commands.run(&owner(), name, input.clone()).await {
        Err(CommandError::ConfirmationNeeded { confirm, .. }) => confirm,
        other => panic!("{name} does not ask: {other:?}"),
    }
}

/// One confirmation, used by two requests that start together.
async fn at_once(commands: &Arc<Commands>, name: &str, input: &Value) {
    let confirm = confirmation(commands, name, input).await;
    let gate = Arc::new(tokio::sync::Barrier::new(2));
    let press = || {
        let (commands, gate) = (commands.clone(), gate.clone());
        let (name, input, confirm) = (name.to_owned(), input.clone(), confirm.clone());
        tokio::spawn(async move {
            gate.wait().await;
            let (who, confirm) = (owner(), Some(confirm.as_str()));
            let ran = commands.run_confirmed(&who, &name, input, confirm);
            ran.await.is_ok()
        })
    };
    let (a, b) = tokio::join!(press(), press());
    assert!(a.unwrap() || b.unwrap(), "{name}: neither went through");
}

async fn in_a_row(commands: &Commands, name: &str, input: &Value) {
    let confirm = confirmation(commands, name, input).await;
    let who = owner();
    let press = || commands.run_confirmed(&who, name, input.clone(), Some(&confirm));
    press().await.unwrap();
    // Asked again or told "already": either way nothing more happens.
    let _ = press().await;
}

async fn events(state: &AppState, event: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = ?")
        .bind(event)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_confirmation_has_one_effect() {
    let (state, _dir) = site().await;
    let list = state.commands.list();
    let held = list.as_array().unwrap().iter();
    let held = held.filter(|c| !c["once"].is_null());
    let mut without = Vec::new();
    for name in held.map(|c| c["name"].as_str().unwrap()) {
        for round in 0..2 * ROUNDS {
            let Some((input, event)) = sample(&state, name, round).await else {
                without.push(name);
                break;
            };
            let before = events(&state, event).await;
            if round % 2 == 0 {
                in_a_row(&state.commands, name, &input).await;
            } else {
                at_once(&state.commands, name, &input).await;
            }
            let effects = events(&state, event).await - before;
            assert_eq!(effects, 1, "{name}, round {round}");
        }
    }
    assert!(without.is_empty(), "write a sample above for {without:?}");
}

/// A command that says it is held and is not: the race above must find it.
struct Unheld(Arc<AtomicUsize>);

#[async_trait]
impl Command for Unheld {
    const NAME: &'static str = "test.unheld";
    const DESCRIPTION: &'static str = "Test command.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    const EFFECT: Option<Effect> = Some(Effect::Outward(OnceBy::State("only said")));
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        let seen = self.0.load(Ordering::SeqCst);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        if seen == 0 {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        Ok(Value::Null)
    }
    async fn dry_run(&self, _: &Ctx, _: Value) -> Result<Option<Value>, CommandError> {
        Ok(Some(json!({"sent": self.0.load(Ordering::SeqCst)})))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_lock_that_is_only_said_is_found() {
    let sent = Arc::new(AtomicUsize::new(0));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(Unheld(sent.clone()));
    let commands = Arc::new(commands);
    in_a_row(&commands, "test.unheld", &json!({})).await;
    assert_eq!(sent.swap(0, Ordering::SeqCst), 1, "in a row it looks held");
    at_once(&commands, "test.unheld", &json!({})).await;
    assert_eq!(sent.load(Ordering::SeqCst), 2, "at once it is not");
}

/// The assistant proposes, a person approves in the inbox: one post goes, not
/// none and not two.
#[cfg(feature = "content")]
#[tokio::test]
async fn what_a_person_approves_in_the_inbox_goes_once() {
    use karb_core::proposal::{Provenance, Submitted, Why};
    let (state, _dir) = site().await;
    let (input, event) = sample(&state, "content.post.send", 0).await.unwrap();
    let assistant = Ctx::system(Actor::agent_for(&owner().actor));
    let why = Why {
        origin: "assistant",
        key: "k",
        summary: "send it",
        provenance: Provenance::Untrusted,
    };
    let filed = state
        .proposals
        .submit(&assistant, "content.post.send", input, why)
        .await
        .unwrap();
    let Submitted::Proposed(id) = filed else {
        panic!("the assistant sent it by itself");
    };
    assert_eq!(events(&state, event).await, 0);
    let out = state.proposals.decide(&owner(), &id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(events(&state, event).await, 1);
    let _ = state.proposals.decide(&owner(), &id, true).await;
    assert_eq!(events(&state, event).await, 1, "approved twice");
}
