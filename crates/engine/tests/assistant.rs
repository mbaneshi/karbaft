//! The assistant as runs of the engine (issue #834, package G). Each test
//! with a name from `crates/core/tests/agent_turn.rs` is its twin.

use karb_core::command::Commands;
use karb_core::policy::RolePolicy;
use karb_engine::{ASSISTANT_ROLE, ConfigError, assistant_role, load_dir};
use std::path::Path;
use std::sync::Arc;

#[test]
fn a_site_folder_may_not_declare_the_assistant_role() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config");
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("agents")).unwrap();
    for name in ["budgets.toml", "nodes.toml", "policy.toml", "routing.toml"] {
        std::fs::copy(fixture.join(name), dir.path().join(name)).unwrap();
    }
    std::fs::write(
        dir.path().join("agents/a.toml"),
        "role = \"assistant\"\nmodel_class = \"writer\"\nmax_turns = 1\nper_run_usd = 0.1\n\
         node = \"hub\"\nreads_untrusted = false\nreads_sensitive = false\n",
    )
    .unwrap();
    match load_dir(dir.path()) {
        Err(ConfigError::ReservedRole { role }) => assert_eq!(role, ASSISTANT_ROLE),
        other => panic!("{other:?}"),
    }
    // Nor may a config that already has it take the built-in one over.
    let (cfg, _) = load_dir(&fixture).unwrap();
    let commands = Commands::new(Arc::new(RolePolicy));
    let role = assistant_role(&commands, None);
    let merged = cfg.with_assistant(role.clone()).unwrap();
    assert_eq!(merged.agents[ASSISTANT_ROLE], role);
    assert!(matches!(
        merged.with_assistant(role),
        Err(ConfigError::ReservedRole { .. })
    ));
}

#[test]
fn the_role_offers_the_reads_and_only_registered_commands() {
    let commands = Commands::new(Arc::new(RolePolicy));
    let role = assistant_role(&commands, None);
    assert_eq!(role.tools, ["read__pages", "read__page", "read__brain"]);
    assert_eq!(role.max_turns, 6);
    assert!(!role.reads_untrusted && !role.reads_sensitive);
}
