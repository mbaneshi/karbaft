//! A new `tip@1` carousel: five pages (a question, three short steps, how to
//! reach the site) filled with an example for the site's trade. The words are
//! a starting point for the owner to change; they hold no number and promise
//! nothing. They are not part of the template and may be reworded.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::json;

use crate::{Canvas, Composition, Content, Item, Kind, Placement, Track, TrackKind};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    drawing: String,
    cover: BTreeMap<String, String>,
    steps: [BTreeMap<String, String>; 3],
    closing: BTreeMap<String, String>,
}

static EXAMPLES: LazyLock<BTreeMap<String, Example>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../templates/tip-examples.json"))
        .expect("the shipped examples parse")
});

/// The trades with an example of their own, and `neutral` for the rest.
pub const TRADES: [&str; 6] = ["dental", "law", "salon", "mobile", "surveyor", "neutral"];

/// The trade an applied industry pack stands for; `neutral` for any other.
pub fn trade_of_pack(pack: &str) -> &'static str {
    match pack {
        "dental" | "dental-leads" => "dental",
        "law-office" => "law",
        "salon" => "salon",
        "mobile-shop" => "mobile",
        "engineering" => "surveyor",
        _ => "neutral",
    }
}

/// `{trade, document}`: the example for the trade of the industry packs a site
/// was set up with, as a post (1080 by 1350) or a story (1080 by 1920).
pub fn starter_for(packs: &[String], story: bool) -> serde_json::Value {
    let trade = packs
        .iter()
        .map(|p| trade_of_pack(p))
        .find(|t| *t != "neutral")
        .unwrap_or("neutral");
    let canvas = Canvas {
        width: 1080,
        height: if story { 1920 } else { 1350 },
    };
    serde_json::json!({"trade": trade, "document": starter_tip(trade, canvas)})
}

/// The five pages for `trade` (an unknown one gets the neutral example) on
/// `canvas`.
pub fn starter_tip(trade: &str, canvas: Canvas) -> Composition {
    let example = EXAMPLES.get(trade).unwrap_or_else(|| &EXAMPLES["neutral"]);
    let page = |n: u32, layout: &str, slots: &BTreeMap<String, String>, props| Item {
        id: format!("p{n}"),
        at: Placement::Page { page: n },
        content: Content::Template {
            template: format!("tip@1/{layout}"),
            slots: slots.clone(),
        },
        props,
    };
    let primary = || BTreeMap::from([("ground".to_owned(), json!("primary"))]);
    let mut cover = primary();
    cover.insert("drawing".into(), json!(example.drawing));
    let mut items = vec![page(0, "cover", &example.cover, cover)];
    for (n, step) in (1..).zip(&example.steps) {
        items.push(page(n, "body", step, BTreeMap::new()));
    }
    items.push(page(4, "closing", &example.closing, primary()));
    Composition {
        canvas: Some(canvas),
        tracks: vec![Track {
            id: "title".into(),
            kind: TrackKind::Visual,
            items,
        }],
        ..Composition::new(Kind::Paged)
    }
}
