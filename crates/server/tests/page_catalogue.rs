//! The page schema's block catalogue on a fresh boot (UI primitives stage
//! 2b, #670). Alone in its binary: the module block table is process-wide,
//! so a second build in the same process would hide the gap.
#![cfg(feature = "shop")]

use karb_core::config::Config;
use karb_server::app::build_app;

#[tokio::test]
async fn the_page_schema_lists_module_blocks_on_a_fresh_boot() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let modules = state.modules.list();
    let page = modules
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["entities"].as_array().into_iter().flatten())
        .find(|e| e["type"] == "page")
        .expect("the page entity is listed")
        .clone();
    let blocks: Vec<&str> = page["schema"]["properties"]["doc"]["x-blocks"]
        .as_array()
        .expect("x-blocks on doc")
        .iter()
        .filter_map(|b| b["type"].as_str())
        .collect();
    assert!(
        blocks.contains(&"shop_products"),
        "shop_products missing from the page schema's x-blocks: {blocks:?}"
    );
}
