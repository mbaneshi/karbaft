//! A module behind a build feature is in the binary only when the feature
//! is on: without it the build carries none of the module's commands, and a
//! visitor holds none of its intake permissions.
//!
//! Run it both ways: `cargo test -p karb-modules` and
//! `cargo test -p karb-modules --no-default-features`.

use karb_core::testkit::TestSite;

#[tokio::test]
async fn the_shop_is_in_the_build_only_with_its_feature() {
    let site = TestSite::new(karb_modules::all()).await;
    let commands = site.commands();
    let shop: Vec<&str> = commands
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .filter(|name| name.starts_with("shop"))
        .collect();
    let takes_requests = site
        .visitor()
        .perms
        .iter()
        .any(|p| p == "shop_request:intake");
    if cfg!(feature = "shop") {
        assert!(shop.contains(&"shop_request.intake"), "{shop:?}");
        assert!(shop.contains(&"shop.catalogue"), "{shop:?}");
        assert!(takes_requests);
    } else {
        assert!(shop.is_empty(), "a build without `shop` has: {shop:?}");
        assert!(!takes_requests);
    }
}

#[tokio::test]
async fn the_cad_module_is_in_the_build_only_with_its_feature() {
    let modules = karb_modules::all();
    let has_cad = modules
        .iter()
        .any(|m| m.manifest().contains("id = \"cad\""));
    assert_eq!(has_cad, cfg!(feature = "cad"));
    // It declares no entities; a site must still boot with it.
    TestSite::new(modules).await;
}

#[tokio::test]
async fn the_mcp_door_is_in_the_build_only_with_its_feature() {
    let site = TestSite::new(karb_modules::all()).await;
    let commands = site.commands();
    let has_keys = commands
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .any(|name| name.starts_with("mcp."));
    assert_eq!(has_keys, cfg!(feature = "mcp"));
    // Without the module no key resolves, whatever it looks like.
    // Never asked for: no key is found.
    let read = async { Ok(site.read_as("mcp").await) };
    let key = karb_modules::mcp_key_user(site.pool(), chrono::Utc::now(), "karb_mcp_x", read)
        .await
        .unwrap();
    assert_eq!(key, None);
}
