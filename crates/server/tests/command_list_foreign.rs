//! `command_list.rs` for the foreign lane, which is a brand of its own: a
//! process has one brand, so this is a program of its own.

use karb_core::config::Config;
use karb_server::app::{build_state, capabilities};
use serde_json::Value;

async fn commands(sections: &str) -> (Value, bool) {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("key");
    std::fs::write(&key, "sk_test_x").unwrap();
    let file = dir.path().join("site.toml");
    let head = format!(
        "data_dir = {:?}\nlane = \"foreign\"\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
        dir.path()
    );
    let sections = sections.replace("KEY", key.to_str().unwrap());
    std::fs::write(&file, head + &sections).unwrap();
    let config = Config::load(&file).unwrap();
    let caps = capabilities(&config).unwrap();
    let pays = caps.payments().is_some();
    let state = build_state(config, karb_modules::all(), caps)
        .await
        .unwrap();
    (state.commands.list(), pays)
}

#[tokio::test]
async fn a_foreign_sites_file_changes_no_command() {
    let (bare, pays) = commands("").await;
    assert!(!pays);
    let stripe =
        "[stripe]\nsecret_key_file = \"KEY\"\napi_version = \"2025-03-31.basil\"\n[wallet]\n";
    let (cards, pays) = commands(stripe).await;
    assert!(pays);
    assert_eq!(cards, bare);
}
