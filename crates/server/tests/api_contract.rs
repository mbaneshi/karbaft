//! What `openapi.json` promises does not change under a program's feet: when
//! a command a key may call takes a different input, `API_VERSION` moves.
//!
//! After a deliberate change, move the version and run with
//! `UPDATE_API_CONTRACT=1` to write `api_contract.json` again.
//!
//! The file describes the build of CI's cad leg, the only one that runs this
//! test: the default features with `mcp`, `charges`, `content` and `channels`
//! on. A feature that offers keys more commands changes the file, so the test
//! runs only with every feature that adds to it; a build without them is not
//! compared against it.
#![cfg(all(
    feature = "mcp",
    feature = "shop",
    feature = "appointments",
    feature = "leads",
    feature = "channels"
))]

use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    proposal::content_hash,
};
use karb_server::{
    api::keyed::{API_VERSION, surface},
    app::build_app,
};
use serde_json::{Map, Value, json};

#[tokio::test]
async fn a_changed_input_moves_the_version() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let agent = Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    let commands: Map<String, Value> = surface(&state, &agent, true)
        .keys()
        .map(|name| {
            // As a door offers it.
            let schema = state.commands.input_schema(name).unwrap();
            let schema = karb_server::api::partial::door_schema(&state, name, schema);
            (name.clone(), content_hash(name, &schema).into())
        })
        .collect();
    let now = json!({"version": API_VERSION, "commands": commands});
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/api_contract.json");
    if std::env::var_os("UPDATE_API_CONTRACT").is_some() {
        std::fs::write(path, format!("{now:#}\n")).unwrap();
    }
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    if kept["version"] == API_VERSION {
        assert_eq!(
            kept["commands"], now["commands"],
            "an input changed: move API_VERSION in api/keyed.rs, then update the file"
        );
    }
    assert_eq!(kept, now, "update tests/api_contract.json");
}
