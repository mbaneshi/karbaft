//! The first template, `tip@1`: what it pins, what it refuses, and what a
//! page of it shows.
#![cfg(feature = "takumi")]

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_studio::template::{TIP_1, TIP_1_DRAWINGS};
use karb_module_studio::{
    Brand, Canvas, Composition, Content, Face, Ground, PageRenderer, RenderError, Studio, TRADES,
    TYPE, TakumiRenderer, starter_tip, trade_of_pack,
};
use sha2::{Digest, Sha256};

/// `tip@1` is published: its bytes never change. A new look is a new
/// version with its own pin; do not edit this value to make the test pass.
#[test]
fn the_published_template_never_changes() {
    let mut all = Sha256::new();
    all.update(TIP_1);
    for (name, svg) in TIP_1_DRAWINGS {
        all.update(name);
        all.update(svg);
    }
    let hash: String = all.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hash,
        "93b8b771e1f4bfc60c1544a2a1478684d97af2e7a3b76200e7627882ef9fd7b2"
    );
}

#[test]
fn every_page_has_a_source_line_and_stays_on_its_canvas() {
    let t: Value = serde_json::from_str(TIP_1).unwrap();
    for canvas in t["canvases"].as_array().unwrap() {
        let size = [&canvas["width"], &canvas["height"]].map(|v| v.as_u64().unwrap());
        for (name, layout) in canvas["layouts"].as_object().unwrap() {
            let slots = layout["slots"].as_array().unwrap();
            assert!(slots.iter().any(|s| s["name"] == "source"), "{name}");
            for slot in slots {
                let r: Vec<u64> = slot["box"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap())
                    .collect();
                assert!(r[0] + r[2] <= size[0] && r[1] + r[3] <= size[1], "{name}");
            }
        }
    }
}

/// The drawings are recoloured by exact value: a colour outside this list
/// would reach a site's picture unchanged.
#[test]
fn the_drawings_use_only_the_colours_a_site_replaces() {
    let known = ["#17807e", "#c9573d", "#a87414", "#cfeae7", "#fff", "none"];
    for (name, svg) in TIP_1_DRAWINGS {
        for attr in ["fill=\"", "stroke=\""] {
            for part in svg.split(attr).skip(1) {
                let value = part.split('"').next().unwrap();
                assert!(known.contains(&value), "{name}: {value}");
            }
        }
    }
}

fn item(n: u32, layout: &str, slots: Value, props: Value) -> Value {
    json!({"id": format!("p{n}"), "at": {"page": n},
        "content": {"type": "template", "template": format!("tip@1/{layout}"), "slots": slots},
        "props": props})
}

fn document(items: Vec<Value>) -> Value {
    json!({"format": 1, "kind": "paged", "canvas": {"width": 1080, "height": 1350},
        "tracks": [{"id": "title", "kind": "visual", "items": items}]})
}

fn composition(items: Vec<Value>) -> Composition {
    serde_json::from_value(document(items)).unwrap()
}

fn three_pages() -> Vec<Value> {
    vec![
        item(0, "cover", json!({"title": "سه نکتهٔ کوتاه"}), json!({})),
        item(1, "body", json!({"title": "یک", "body": "متن"}), json!({})),
        item(2, "closing", json!({"title": "سر بزنید"}), json!({})),
    ]
}

fn draw(c: &Composition, page: u32, brand: &Brand) -> Vec<u8> {
    TakumiRenderer::shared()
        .render_site_page(c, page, brand)
        .unwrap()
}

fn body_page(slots: Value, props: Value) -> Vec<u8> {
    draw(
        &composition(vec![item(0, "body", slots, props)]),
        0,
        &Brand::default(),
    )
}

async fn site_with_pages() -> (TestSite, String) {
    let site = TestSite::new(vec![Box::new(Studio)]).await;
    let id = site
        .create(
            TYPE,
            json!({"title": "نکته", "document": document(three_pages())}),
        )
        .await
        .unwrap();
    (site, id)
}

fn refusal(err: CommandError) -> (String, String) {
    let CommandError::Invalid(f) = err else {
        panic!("expected a field error, got {err:?}");
    };
    let (at, code) = f.codes.into_iter().next().unwrap();
    (at, code)
}

async fn set_slot(site: &TestSite, id: &str, slots: Value) -> Result<Value, CommandError> {
    site.run(
        "studio_composition.change",
        json!({"id": id, "base": 1, "ops": [{"op": "set_content", "id": "p1",
            "content": {"type": "template", "template": "tip@1/body", "slots": slots}}]}),
    )
    .await
}

#[tokio::test]
async fn words_that_do_not_fit_are_refused_with_the_slot_named_and_nothing_is_saved() {
    let (site, id) = site_with_pages().await;
    let long = "سلامت دهان ".repeat(40);
    for (slots, slot) in [
        (json!({"title": long}), "title"),
        (json!({"body": long.repeat(4)}), "body"),
        (json!({"source": long}), "source"),
        (json!({"title": "الف".repeat(60)}), "title"),
    ] {
        let err = set_slot(&site, &id, slots).await.unwrap_err();
        let CommandError::Invalid(ref f) = err else {
            panic!("{err:?}");
        };
        let message = format!("{f:?}");
        assert!(
            message.contains(&format!("pages[1].slots.{slot}")),
            "{message}"
        );
        assert_eq!(refusal(err).1, "studio.slot.overflow");
    }
    let row = site.get(TYPE, &id).await.unwrap();
    assert_eq!(row["version"], 1);
    assert_eq!(row["data"]["document"], document(three_pages()));

    // Creating a record goes through the same check.
    let err = site
        .create(
            TYPE,
            json!({"title": "بلند", "document": document(vec![
                item(0, "cover", json!({"title": long}), json!({}))])}),
        )
        .await
        .unwrap_err();
    assert_eq!(refusal(err).1, "studio.slot.overflow");
}

#[tokio::test]
async fn nothing_on_a_template_page_is_dropped_without_saying_so() {
    let (site, id) = site_with_pages().await;
    let err = set_slot(&site, &id, json!({"footer": "x"}))
        .await
        .unwrap_err();
    assert_eq!(refusal(err).1, "studio.slot.unknown");
    let err = set_slot(&site, &id, json!({"title": "➜"}))
        .await
        .unwrap_err();
    assert_eq!(refusal(err).1, "studio.slot.uncovered");

    let code = |items| composition(items).presentation_issues()[0].code;
    let one = |layout, props| vec![item(0, layout, json!({}), props)];
    for key in ["size", "color", "background", "align", "role"] {
        assert_eq!(
            code(one("body", json!({ key: "x" }))),
            "studio.template.prop"
        );
    }
    assert_eq!(
        code(one("body", json!({"ground": "#000000"}))),
        "studio.template.ground"
    );
    assert_eq!(
        code(one("cover", json!({"drawing": "http://x/y.svg"}))),
        "studio.template.drawing"
    );
    assert_eq!(
        code(one("body", json!({"drawing": "tooth"}))),
        "studio.template.drawing"
    );
    assert_eq!(
        code(one("cover", json!({"page_number": true}))),
        "studio.template.page_number"
    );
    assert_eq!(code(one("poster", json!({}))), "studio.template.unknown");
    let mut square = composition(one("body", json!({})));
    square.canvas.as_mut().unwrap().height = 1080;
    assert_eq!(
        square.presentation_issues()[0].code,
        "studio.template.canvas"
    );
    let mut mixed = one("body", json!({}));
    mixed.push(json!({"id": "x", "at": {"page": 0},
        "content": {"type": "text", "text": "کنارش"}}));
    let mut two = composition(mixed[..1].to_vec());
    two.tracks.push(
        serde_json::from_value(json!({"id": "body", "kind": "visual", "items": [mixed[1]]}))
            .unwrap(),
    );
    assert_eq!(two.presentation_issues()[0].code, "studio.template.mixed");
}

#[test]
fn the_source_line_holds_the_owners_words_or_nothing() {
    let with_number = json!({"title": "هر ۶ ماه", "body": "یا 2 بار در سال"});
    let mut empty = with_number.clone();
    empty["source"] = json!("");
    let mut filled = with_number.clone();
    filled["source"] = json!("منبع: راهنمای سلامت دهان");
    // A number without a source is accepted, and nothing is put in the line.
    assert!(
        composition(vec![item(0, "body", with_number.clone(), json!({}))])
            .presentation_issues()
            .is_empty()
    );
    let bare = body_page(with_number, json!({}));
    assert_eq!(bare, body_page(empty, json!({})));
    assert_ne!(bare, body_page(filled, json!({})));
}

#[test]
fn body_pages_are_numbered_by_their_place_and_the_owner_can_turn_it_off() {
    let brand = Brand::default();
    let shown = composition(three_pages());
    let mut off = three_pages();
    off[1]["props"] = json!({"page_number": false});
    assert_ne!(draw(&shown, 1, &brand), draw(&composition(off), 1, &brand));
    // One more page changes «۲ از ۳» into «۲ از ۴».
    let mut four = three_pages();
    four.push(item(3, "body", json!({}), json!({})));
    assert_ne!(
        draw(&shown, 1, &brand),
        draw(&composition(four.clone()), 1, &brand)
    );
    assert_ne!(
        shown.page_stamp(1, &brand).unwrap(),
        composition(four).page_stamp(1, &brand).unwrap()
    );
}

#[test]
fn the_site_gives_the_look_and_the_owner_picks_ground_and_drawing() {
    let c = composition(three_pages());
    let clinic = Brand::default();
    let mut shop = Brand {
        name: "فروشگاه چای".into(),
        heading: Face::Lalezar,
        heading_weight: 400,
        ..Brand::default()
    };
    shop.page = Ground {
        bg: "#fff8ee".into(),
        title: "#7c3f10".into(),
        ..shop.page
    };
    shop.plate.line = "#3f6212".into();
    for page in 0..3 {
        assert_ne!(draw(&c, page, &clinic), draw(&c, page, &shop), "{page}");
    }
    let cover = |props| {
        let slots = json!({"title": "سلام"});
        draw(
            &composition(vec![item(0, "cover", slots, props)]),
            0,
            &clinic,
        )
    };
    let usual = cover(json!({}));
    assert_eq!(
        usual,
        cover(json!({"ground": "page", "drawing": "message"}))
    );
    for other in [
        json!({"ground": "primary"}),
        json!({"ground": "accent"}),
        json!({"drawing": "tooth"}),
        json!({"drawing": "none"}),
    ] {
        assert_ne!(usual, cover(other.clone()), "{other}");
    }
}

#[test]
fn every_drawing_and_both_sizes_draw() {
    for height in [1350, 1920] {
        for (name, _) in TIP_1_DRAWINGS {
            let mut c = composition(vec![item(0, "cover", json!({}), json!({"drawing": name}))]);
            c.canvas.as_mut().unwrap().height = height;
            draw(&c, 0, &Brand::default());
        }
    }
}

#[test]
fn a_site_name_too_long_for_its_place_is_refused_not_cut() {
    let c = composition(three_pages());
    let brand = Brand {
        name: "کلینیک بسیار بلندنام ".repeat(6),
        ..Brand::default()
    };
    let err = TakumiRenderer::shared()
        .render_site_page(&c, 1, &brand)
        .unwrap_err();
    assert_eq!(err, RenderError::Site { what: "name" });
}

#[test]
fn choosing_tip_gives_five_filled_pages_for_every_trade() {
    for trade in TRADES {
        for height in [1350, 1920] {
            let c = starter_tip(
                trade,
                Canvas {
                    width: 1080,
                    height,
                },
            );
            c.validate().unwrap();
            assert_eq!(c.presentation_issues(), [], "{trade} {height}");
            assert_eq!(c.page_count(), 5);
            for (_, item) in c.items() {
                let Content::Template { slots, .. } = &item.content else {
                    panic!("{trade}");
                };
                assert!(!slots.is_empty());
                for words in slots.values() {
                    assert!(!words.chars().any(|c| c.is_numeric()), "{trade}: {words}");
                }
            }
        }
        let c = starter_tip(
            trade,
            Canvas {
                width: 1080,
                height: 1350,
            },
        );
        for page in 0..5 {
            draw(&c, page, &Brand::default());
        }
    }
    assert_eq!(trade_of_pack("engineering"), "surveyor");
    assert_eq!(trade_of_pack("restaurant"), "neutral");
}
