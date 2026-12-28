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
    for (template, variant, drawn) in [
        ("blocks/gallery.html", "", TILE),
        ("blocks/gallery.html", "scroll", STRIP),
        ("blocks/before_after.html", "", PAIR),
    ] {
        let all = sizes(template, variant);
        let fallback = all
            .strip_prefix("auto, ")
            .unwrap_or_else(|| panic!("{template} {variant}: {all}"));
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
fn a_card_and_a_half_take_their_drawn_width() {
    for (template, variant) in [
        ("blocks/cards.html", ""),
        ("blocks/image_text.html", ""),
        ("blocks/hero.html", "split"),
    ] {
        let list = sizes(template, variant);
        assert!(list.starts_with("auto, "), "{template}: {list}");
    }
}
