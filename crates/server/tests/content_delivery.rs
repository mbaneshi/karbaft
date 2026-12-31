//! A channel send makes its call once, and ends as the answer says.
#![cfg(feature = "content")]

use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_app_with};
use karb_server::send_once::{deliver_once, sends};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;

async fn run(state: &AppState, name: &str, input: Value) -> Value {
    let ctx = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    match state.commands.run(&ctx, name, input.clone()).await {
        // What the door asks, the owner confirms.
        Err(CommandError::ConfirmationNeeded { confirm, .. }) => {
            let confirm = Some(confirm.as_str());
            let ran = state.commands.run_confirmed(&ctx, name, input, confirm);
            ran.await.unwrap()
        }
        out => out.unwrap(),
    }
}

#[tokio::test]
async fn each_send_is_called_once_and_ends_as_the_answer_says() {
    let dir = tempfile::tempdir().unwrap();
    let bale = Arc::new(FakeMessenger::default());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(bale.clone());
    // The tasks of the server call this too; this test turns them off by
    // giving the server no messenger.
    let (_, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let mut versions = Vec::new();
    for (slug, handle) in [("a", "777"), ("b", "0"), ("c", "777")] {
        let post = json!({"slug": slug, "title": slug, "body": "متن", "published": true});
        let out = run(&state, "post.create", json!({ "data": post })).await;
        versions.push((out["id"].clone(), handle));
    }
    let channel = json!({"channel": "bale", "handle": "777", "voice": "", "enabled": true});
    let created = run(&state, "channel_profile.create", json!({ "data": channel })).await;
    let mut ends = Vec::new();
    for (version, (post, handle)) in (1..).zip(versions) {
        // "0" is a chat the fake refuses; `down` is an answer that never came.
        let data = json!({"channel": "bale", "handle": handle, "voice": "", "enabled": true});
        let input = json!({"id": created["id"], "data": data, "version": version});
        run(&state, "channel_profile.update", input).await;
        bale.down.store(ends.len() == 2, Ordering::SeqCst);
        let send = json!({"post_id": post, "post_version": 1});
        run(&state, "content.post.send", send).await;
        assert!(deliver_once(&state, &caps, &sends(&state)).await.unwrap());
        assert!(
            !deliver_once(&state, &caps, &sends(&state)).await.unwrap(),
            "no second try"
        );
        let list = run(&state, "content.publication.list", json!({"post_id": post})).await;
        let channel_row = list["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["channel"] == "bale")
            .unwrap();
        ends.push(channel_row["state"].as_str().unwrap().to_owned());
    }
    assert_eq!(ends, ["sent", "refused", "unclear"]);
    assert_eq!(bale.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn while_content_is_off_nothing_is_claimed_or_sent_and_the_send_waits() {
    let dir = tempfile::tempdir().unwrap();
    let bale = Arc::new(FakeMessenger::default());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(bale.clone());
    let (_, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let post = json!({"slug": "a", "title": "a", "body": "متن", "published": true});
    let post = run(&state, "post.create", json!({ "data": post })).await["id"].clone();
    let channel = json!({"channel": "bale", "handle": "777", "voice": "", "enabled": true});
    run(&state, "channel_profile.create", json!({ "data": channel })).await;
    run(
        &state,
        "content.post.send",
        json!({"post_id": post, "post_version": 1}),
    )
    .await;
    let switch = |on: bool| json!({"module": "content", "enabled": on});
    run(&state, "modules.set_enabled", switch(false)).await;
    // The same answer as a site without content: nothing was there to send.
    assert!(!deliver_once(&state, &caps, &sends(&state)).await.unwrap());
    assert!(bale.sent.lock().unwrap().is_empty());
    // Not claimed: once content is on again, the send is still waiting.
    run(&state, "modules.set_enabled", switch(true)).await;
    assert!(deliver_once(&state, &caps, &sends(&state)).await.unwrap());
    assert_eq!(bale.sent.lock().unwrap().len(), 1);
}

/// The claim writes when it was made: without that time a send whose answer
/// never came would stand on "sending" for good.
#[tokio::test]
async fn a_claimed_send_waits_two_minutes_for_its_answer_and_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let post = json!({"slug": "a", "title": "a", "body": "متن", "published": true});
    let post = run(&state, "post.create", json!({ "data": post })).await["id"].clone();
    let channel = json!({"channel": "bale", "handle": "777", "voice": "", "enabled": true});
    run(&state, "channel_profile.create", json!({ "data": channel })).await;
    let send = json!({"post_id": post, "post_version": 1});
    run(&state, "content.post.send", send).await;
    let mut seen = Vec::new();
    for at in ["10:00:00", "10:01:59", "10:02:00"] {
        let mut job = Ctx::system(Actor::job(&["content:deliver"]));
        let at = format!("2026-06-10T{at}Z").parse().unwrap();
        job.clock = Arc::new(karb_core::clock::FixedClock(at));
        let claim = state
            .commands
            .run(&job, "content.publication.claim", json!({}))
            .await
            .unwrap();
        let list = run(&state, "content.publication.list", json!({"post_id": post})).await;
        let state = list["items"][0]["state"].as_str().unwrap().to_owned();
        seen.push((claim["next"].is_null(), state));
    }
    let want = [(false, "sending"), (true, "sending"), (true, "unclear")];
    assert_eq!(seen, want.map(|(none, state)| (none, state.to_owned())));
}
