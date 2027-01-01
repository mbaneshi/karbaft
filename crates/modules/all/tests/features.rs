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
    let key = karb_modules::mcp_key_user(chrono::Utc::now(), "karb_mcp_x", read)
        .await
        .unwrap();
    assert_eq!(key, None);
}

/// `karb` takes each module through a feature of its own name in the server: a module
/// that is only listed here is in this crate's tests and not in the program.
#[test]
fn the_server_offers_every_feature_of_the_modules() {
    let features = |path: &str| -> toml::Table {
        let text =
            std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let file: toml::Table = toml::from_str(&text).unwrap();
        file["features"].as_table().unwrap().clone()
    };
    let (here, server) = (features("Cargo.toml"), features("../../server/Cargo.toml"));
    let names = |list: &toml::Value| -> std::collections::BTreeSet<String> {
        let list = list.as_array().unwrap();
        list.iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };
    for feature in here.keys().filter(|f| *f != "default") {
        let turns_on = format!("karb-modules/{feature}");
        assert!(
            server
                .get(feature)
                .is_some_and(|l| names(l).contains(&turns_on)),
            "crates/server/Cargo.toml: add the feature `{feature}` with \"{turns_on}\""
        );
    }
    assert_eq!(
        names(&server["default"]),
        names(&here["default"]),
        "the default features of the server and of modules/all differ"
    );
}
