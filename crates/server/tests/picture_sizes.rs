//! The copy a browser takes for a picture covers its box, after the crop, or
//! is the copy it took before these lengths were narrowed.

use karb_server::render::Renderer;
use minijinja::context;

/// The lists as they were at v0.18.43.
const HALF: &str = "(min-width: 48rem) 36rem, calc(100vw - 2.5rem)";
const PAIR: &str = "(min-width: 40rem) 36rem, calc(100vw - 2.5rem)";
const CARD: &str = "(min-width: 40rem) 36rem, calc(100vw - 4rem)";
const TILE: &str = "(min-width: 40rem) 24rem, calc(100vw - 2.5rem)";
const STRIP: &str = "(min-width: 24rem) 18rem, 80vw";
const SHELF: &str = "(min-width: 64rem) 18rem, (min-width: 40rem) 36rem, calc(100vw - 2.5rem)";
const AVATAR: &str = "4.5rem";
const FULL: &str = "(min-width: 75rem) 72rem, calc(100vw - 2.5rem)";

const VIEWPORTS: [u32; 4] = [360, 390, 768, 1280];
/// A 16:9 picture, the widest tried: cropped to the default theme's 4:3 box it
/// needs a third more than the box's width, to the storefront's square 16/9.
const WHOLE: f32 = 4.0 / 3.0;
const SQUARE: f32 = 16.0 / 9.0;

/// Block, slot, today's list, crop, and the width seen at each viewport.
#[rustfmt::skip]
const DRAWN: &[(&str, &str, &str, f32, [u32; 4])] = &[
    ("hero", "half", HALF, WHOLE, [280, 310, 336, 400]),
    ("picture and text", "half", HALF, WHOLE, [320, 350, 356, 420]),
    ("single picture", "full", FULL, WHOLE, [320, 350, 728, 856]),
    ("gallery grid", "tile", TILE, WHOLE, [320, 350, 232, 202]),
    ("gallery, scrolling", "strip", STRIP, WHOLE, [256, 280, 288, 288]),
    ("cards, 3 and 6", "card", CARD, WHOLE, [278, 308, 190, 233]),
    ("cards, 2", "card", CARD, WHOLE, [278, 308, 314, 378]),
    ("team portrait", "avatar", AVATAR, WHOLE, [72, 72, 72, 72]),
    ("before and after", "pair", PAIR, WHOLE, [156, 171, 360, 424]),
    ("storefront picture and text", "half", HALF, SQUARE, [320, 350, 356, 484]),
    ("storefront single picture", "full", FULL, SQUARE, [320, 350, 728, 984]),
    ("storefront gallery grid", "tile", TILE, SQUARE, [154, 169, 173, 237]),
    ("storefront gallery, scrolling", "strip", STRIP, SQUARE, [256, 280, 288, 288]),
    ("storefront photo cards", "shelf", SHELF, SQUARE, [318, 348, 352, 229]),
    ("storefront team portrait", "avatar", AVATAR, WHOLE, [72, 72, 72, 72]),
    ("storefront before and after", "pair", PAIR, SQUARE, [156, 171, 360, 488]),
];

/// The list one slot writes, read through a theme of one template.
fn slot_sizes(slot: &str) -> String {
    let theme = std::env::temp_dir().join(format!("karb-sizes-{slot}-{}", std::process::id()));
    std::fs::create_dir_all(theme.join("blocks")).unwrap();
    let img = format!("<img{{{{ \"/media/a\"|picture(\"{slot}\") }}}}>");
    std::fs::write(theme.join("blocks/image.html"), img).unwrap();
    let html = Renderer::new(Some(theme.clone()))
        .render("blocks/image.html", context! {})
        .unwrap();
    std::fs::remove_dir_all(theme).unwrap();
    html.split(" sizes=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_owned()
}

/// What a browser takes from the list at this viewport, in CSS pixels.
fn claimed(list: &str, viewport: u32) -> f32 {
    let length = |s: &str| -> f32 {
        let rem = |v: &str| v.trim_end_matches("rem").parse::<f32>().unwrap() * 16.0;
        let vw =
            |v: &str| v.trim_end_matches("vw").parse::<f32>().unwrap() * viewport as f32 / 100.0;
        match s.strip_prefix("calc(") {
            Some(c) => {
                let (a, b) = c.trim_end_matches(')').split_once(" - ").unwrap();
                vw(a) - rem(b)
            }
            None if s.ends_with("vw") => vw(s),
            None => rem(s),
        }
    };
    for entry in list.split(", ") {
        match entry.strip_prefix("(min-width: ") {
            Some(rest) => {
                let (at, len) = rest.split_once("rem) ").unwrap();
                if viewport as f32 >= at.parse::<f32>().unwrap() * 16.0 {
                    return length(len);
                }
            }
            None => return length(entry),
        }
    }
    panic!("no length for {viewport} in {list}");
}

/// The stored copy taken for this many device pixels.
fn copy(asked: f32) -> f32 {
    [320.0, 640.0, 1280.0]
        .into_iter()
        .find(|&c| c >= asked)
        .unwrap_or(1280.0)
}

#[test]
fn every_copy_covers_its_box_or_is_todays() {
    for &(block, slot, today, crop, drawn) in DRAWN {
        let list = slot_sizes(slot);
        for (viewport, width) in VIEWPORTS.into_iter().zip(drawn) {
            for dpr in 1..=3 {
                let dpr = dpr as f32;
                // `auto` takes the drawn width and reads no height.
                let asked = match list.strip_prefix("auto, ") {
                    Some(_) => width as f32,
                    None => claimed(&list, viewport),
                };
                let taken = copy(asked * dpr);
                let need = (width as f32 * crop * dpr).min(1280.0);
                assert!(
                    taken >= need || taken == copy(claimed(today, viewport) * dpr),
                    "{block} at {viewport}, {dpr}x: takes {taken}, the box needs {need}"
                );
            }
        }
    }
}
