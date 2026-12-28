//! A visitor runs two kinds of command: those on the reviewed list
//! (`h0_safety.rs`, `VISITOR_COMMANDS`) and the intake commands generated for
//! an entity with a public form. This holds the second kind: a command that
//! takes visitors and is not marked as reviewed is a generated intake and
//! nothing else.

use karb_core::command::{Autonomy, Caller};
use karb_core::config::Config;
use karb_server::app::build_app;

#[tokio::test]
async fn an_unmarked_visitor_command_is_a_generated_intake() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let list = state.commands.list();
    let mut intakes = 0;
    for entry in list.as_array().expect("the command list") {
        let name = entry["name"].as_str().expect("a name");
        let callers = state.commands.callers(name).expect("a listed command");
        let listed = entry["visitor"].as_bool().expect("`visitor`");
        if !callers.contains(&Caller::Visitor) || listed {
            continue;
        }
        assert_eq!(
            entry["autonomy"],
            serde_json::json!(Autonomy::Auto),
            "{name}"
        );
        let generated = name
            .strip_suffix(".intake")
            .is_some_and(|t| state.modules.entity(t).is_some_and(|def| def.is_intake()));
        assert!(
            generated,
            "{name} takes visitors and is on no reviewed list"
        );
        intakes += 1;
    }
    assert!(
        intakes > 0,
        "no generated intake seen: the check looks at nothing"
    );
}
