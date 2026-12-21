//! Pieces (compositions) on the page (UI primitives stage 5c, #670): a piece
//! is a Definition version whose variants carry a body; it is checked by
//! expansion with the page's own checks, and placed linked to a version.
//!
//! The piece registry is process-wide (one process serves one database, ADR
//! 0020) and the tests of this binary share it, so every test installs its
//! pieces under a type name of its own (`lib_t_<test>_<name>`).

use karb_core::site::composition::{
    self, PieceDef, PieceOwner, Region, install, is_piece, latest, piece, versions, with_drafts,
};
use karb_core::site::node::{page_accepts, style_allowed};
use serde_json::{Value, json};

/// A test piece from `tests/fixtures/pieces/<file>.json`, under `type_`.
fn fixture(file: &str, type_: &str) -> PieceDef {
    let path = format!(
        "{}/tests/fixtures/pieces/{file}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["type"] = json!(type_);
    serde_json::from_value(v).unwrap()
}

fn blocks() {
    karb_module_blocks::install();
}

#[test]
fn a_piece_round_trips_and_describes_itself() {
    let p = fixture("price_row", "lib_t_round_row");
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(serde_json::from_value::<PieceDef>(v).unwrap(), p);
    let d = p.definition().to_json();
    assert_eq!(d["kind"], "composition");
    assert_eq!(d["type"], "lib_t_round_row");
    assert_eq!(d["version"], 1);
    assert_eq!(d["region"], "page");
    assert_eq!(d["slots"][0]["name"], "media");
    assert_eq!(d["variants"][0]["body"]["type"], "box");
    assert!(karb_core::definition::check_schema(&d["schema"]).is_empty());
    let mut bad = serde_json::to_value(&p).unwrap();
    bad["x"] = json!(1);
    assert!(serde_json::from_value::<PieceDef>(bad).is_err());
}

#[test]
fn the_registry_keys_by_type_and_version() {
    let t = "lib_t_registry_row";
    let v1 = fixture("price_row", t);
    let mut v2 = v1.clone();
    v2.version = 2;
    install(PieceOwner::Library, v1.clone()).unwrap();
    install(PieceOwner::Library, v2).unwrap();
    assert!(piece(t, 1).is_some() && piece(t, 2).is_some());
    assert_eq!(latest(t).unwrap().version, 2);
    assert_eq!(versions(t), [1, 2]);
    install(PieceOwner::Library, v1.clone()).unwrap();
    let mut other = v1;
    other.label = "دیگر".into();
    let e = install(PieceOwner::Library, other).unwrap_err();
    assert!(e.to_string().contains("declared differently"), "{e}");
    assert!(piece(t, 3).is_none());
    assert!(!is_piece("text"));
    assert!(composition::remove(t, 2));
    assert_eq!(versions(t), [1]);
}

#[test]
fn the_overlay_is_seen_only_inside_its_call() {
    let t = "lib_t_overlay_row";
    let mut v3 = fixture("price_row", t);
    v3.version = 3;
    assert!(with_drafts(std::slice::from_ref(&v3), || piece(t, 3).is_some()));
    assert!(piece(t, 3).is_none());
    let r = std::panic::catch_unwind(|| {
        with_drafts(std::slice::from_ref(&v3), || panic!("inside"));
    });
    assert!(r.is_err());
    assert!(piece(t, 3).is_none());
    assert!(!is_piece(t));
}

#[test]
fn a_piece_is_accepted_where_a_page_block_is() {
    blocks();
    let t = "lib_t_accept_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    let tpl = "lib_t_accept_tpl";
    let mut p = fixture("price_row", tpl);
    p.region = Region::PageTemplate;
    install(PieceOwner::Library, p).unwrap();
    assert!(page_accepts("section", t));
    assert!(page_accepts("stack", t));
    assert!(!page_accepts("section", tpl));
    assert!(!page_accepts("stack", tpl));
    assert!(page_accepts(t, "slot"));
    assert!(!page_accepts(t, "text"));
    assert!(page_accepts("slot", "text"));
    assert!(page_accepts("slot", t));
    assert!(!page_accepts("section", "slot"));
    assert!(style_allowed(t, "space_after"));
    assert!(!style_allowed(t, "columns"));
    assert!(!style_allowed("slot", "space_after"));
}
