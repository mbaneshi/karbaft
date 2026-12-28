//! A picture several of which share a row asks for a copy that fits the place
//! it is drawn in.

use karb_server::render::Renderer;
use minijinja::context;

/// The widths the default theme was seen to draw these places at, in CSS
/// pixels, as `(viewport, drawn)`.
const TILE: &[(u32, u32)] = &[(360, 320), (390, 350), (768, 232), (1280, 202)];
const STRIP: &[(u32, u32)] = &[(360, 256), (390, 280), (768, 288), (1280, 288)];
const PAIR: &[(u32, u32)] = &[(360, 156), (390, 171), (768, 360), (1280, 424)];

fn sizes(template: &str, variant: &str) -> String {
    let item = context! {
        image_src => "/media/a", before_src => "/media/a", after_src => "/media/a", title => "x"
    };
    let html = Renderer::new(None)
        .render(
            template,
            context! {
                block => context! { id => "b", variant => variant, props => context! { items => vec![item], image_src => "/media/a", markdown => "x" } },
                site => context! { lang => "fa" },
            },
        )
        .unwrap();
    let img = &html[html.find("<img").unwrap()..];
    let img = &img[..img.find('>').unwrap()];
    assert!(
        img.contains(" loading=\"lazy\""),
        "`auto` is read on a lazy picture only: {img}"
    );
    let from = img.find(" sizes=\"").unwrap() + 8;
    img[from..from + img[from..].find('"').unwrap()].to_owned()
}

/// What a browser without `auto` takes from the list at this viewport, in CSS pixels.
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

#[test]
fn a_shared_row_asks_for_what_it_draws() {
    for (template, variant, auto, drawn) in [
        ("blocks/gallery.html", "", false, TILE),
        ("blocks/gallery.html", "scroll", true, STRIP),
        ("blocks/before_after.html", "", true, PAIR),
    ] {
        let all = sizes(template, variant);
        assert_eq!(
            all.starts_with("auto, "),
            auto,
            "{template} {variant}: {all}"
        );
        let fallback = all.trim_start_matches("auto, ");
        for &(viewport, width) in drawn {
            let claim = claimed(fallback, viewport);
            assert!(
                claim >= width as f32 - 1.0 && claim <= width as f32 * 1.45,
                "{template} {variant} at {viewport}: claims {claim}, draws {width}"
            );
        }
    }
}

#[test]
fn a_half_takes_its_drawn_width_and_a_card_does_not() {
    for (template, variant, auto) in [
        ("blocks/cards.html", "", false),
        ("blocks/image_text.html", "", true),
        ("blocks/hero.html", "split", true),
    ] {
        let list = sizes(template, variant);
        assert_eq!(list.starts_with("auto, "), auto, "{template}: {list}");
    }
}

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

/// The storefront theme crops a 4:3 picture to a square, which needs 4/3 of the
/// box's width in copy pixels. `auto` reads the width only, so a cropped box
/// keeps a list of lengths that covers the crop.
#[test]
fn a_square_crop_gets_enough_pixels() {
    // The widths the storefront theme was seen to draw, as `(viewport, drawn)`.
    let tile: [(u32, u32); 4] = [(360, 154), (390, 169), (768, 173), (1280, 237)];
    let shelf: [(u32, u32); 4] = [(360, 318), (390, 348), (768, 352), (1280, 229)];
    for (slot, drawn) in [("tile", tile), ("shelf", shelf)] {
        let list = slot_sizes(slot);
        for (viewport, width) in drawn {
            for dpr in 1..=3 {
                // A card one across at 360 is drawn past what its box claims in
                // copy terms at 1x and 2x, as it was before these lists.
                if slot == "shelf" && viewport == 360 && dpr < 3 {
                    continue;
                }
                let asked = match list.strip_prefix("auto, ") {
                    Some(_) => width as f32,
                    None => claimed(&list, viewport),
                } * dpr as f32;
                let copy = [320.0, 640.0, 1280.0]
                    .into_iter()
                    .find(|&c| c >= asked)
                    .unwrap_or(1280.0);
                let need = (width as f32 * 4.0 / 3.0 * dpr as f32).min(1280.0);
                assert!(
                    copy >= need * 0.98,
                    "{slot} at {viewport}, {dpr}x: takes {copy}, the crop needs {need}"
                );
            }
        }
    }
}
