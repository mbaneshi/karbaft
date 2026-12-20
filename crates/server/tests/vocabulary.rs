//! Every schema the server serves keeps to the kernel's `x-` vocabulary
//! (`karb_core::definition::VOCABULARY`, UI primitives stage 1).

use karb_core::config::Config;
use karb_core::definition::check_schema;
use karb_server::app::build_app;

#[tokio::test]
async fn every_schema_the_server_serves_passes_the_vocabulary() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let groups = state.registry.schemas();
    let groups = groups["groups"].as_array().expect("groups");
    assert!(!groups.is_empty());
    for g in groups {
        assert_eq!(
            check_schema(&g["schema"]),
            vec![],
            "settings group {}",
            g["group"]
        );
    }
    let modules = state.modules.list();
    let mut entities = 0;
    for m in modules.as_array().expect("modules") {
        for e in m["entities"].as_array().into_iter().flatten() {
            entities += 1;
            assert_eq!(check_schema(&e["schema"]), vec![], "record {}", e["type"]);
        }
    }
    assert!(entities > 0, "no module records were listed");
    for b in karb_core::site::module_block_catalogue() {
        assert_eq!(check_schema(&b["schema"]), vec![], "block {}", b["type"]);
    }
}
