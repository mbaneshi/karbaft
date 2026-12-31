//! Two frozen copies of what the views install, with no feature gate, so a
//! `leads`-only build checks them too: the served list against the
//! dashboard's copy (`views.rs` needs `leads` and `shop`), and the
//! assistant's offers, which the served list does not carry, against
//! `views_offers.json`. No site boots here: the registry holds only what
//! `install` puts in it.

use karb_core::view;
use serde_json::{Map, Value, json};
use std::path::Path;

fn read(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_served_list_is_the_dashboard_copy() {
    karb_server::views::install().unwrap();
    let body = json!({"views": view::views_json(), "reads": view::reads_json()});
    let text = serde_json::to_string_pretty(&body).unwrap() + "\n";
    assert!(
        read("../../web/dashboard/e2e/fixtures/views.json") == text,
        "the served list is not web/dashboard/e2e/fixtures/views.json"
    );
}

#[test]
fn the_assistant_is_offered_what_it_was() {
    karb_server::views::install().unwrap();
    let offered: Map<String, Value> = view::offers()
        .iter()
        .map(|(d, o)| (d.type_.clone(), json!({"reads": d.reads, "offer": &**o})))
        .collect();
    let offered = Value::Object(offered);
    // Only for a change of the offers themselves, never for a move.
    if std::env::var_os("UPDATE_OFFERS").is_some() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/views_offers.json");
        let text = serde_json::to_string_pretty(&offered).unwrap() + "\n";
        std::fs::write(path, text).unwrap();
    }
    let frozen: Value = serde_json::from_str(&read("tests/views_offers.json")).unwrap();
    assert_eq!(offered, frozen);
}
