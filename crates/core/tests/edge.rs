//! The same answer on every machine, without a maths library: no verdict hangs
//! on the last bit of a computed number, and what is stored is what was typed.
//! `powf` and its kin may differ there from one machine to another.

use karb_core::theme::free::{Free, Role};
use karb_core::theme::readable::{VEILS, on_veil};
use karb_core::theme::see_through::{least_alpha, reads, worst_contrast};
use karb_core::theme::{Band, Input, Mode, PRESETS, Rgb, contrast, derive};

const NEEDED: f64 = 4.5;
/// Far above what a last bit can move a ratio (about 1e-14), far below what one
/// step of one colour channel moves it.
const LAST_BIT: f64 = 1e-9;

fn grey(v: u8) -> Rgb {
    Rgb(v, v, v)
}

#[test]
fn a_verdict_is_given_on_the_rounded_number() {
    assert!(reads(NEEDED, NEEDED));
    assert!(reads(NEEDED + 1e-12, NEEDED));
    assert!(!reads(4.499_999_999, NEEDED), "rounded down, never up");
    // The two greys on either side of the edge on white.
    assert!(reads(contrast(grey(0x76), Rgb::WHITE), NEEDED));
    assert!(!reads(contrast(grey(0x77), Rgb::WHITE), NEEDED));
}

#[test]
fn no_pair_of_greys_stands_on_the_edge_of_a_verdict() {
    let alphas = [VEILS[0].1, VEILS[1].1, 255];
    let mut nearest = f64::INFINITY;
    for text in 0..=255 {
        for surface in 0..=255 {
            for alpha in alphas {
                let ratio = worst_contrast(grey(text), grey(surface), alpha);
                nearest = nearest.min((ratio - NEEDED).abs());
            }
        }
    }
    assert!(nearest > LAST_BIT, "a grey pair is {nearest} from the edge");
    // And the least opacity is the first that reads, on both sides of it.
    let a = least_alpha(Rgb::WHITE, Rgb::BLACK, NEEDED).unwrap();
    assert!(reads(worst_contrast(Rgb::WHITE, Rgb::BLACK, a), NEEDED));
    assert!(!reads(
        worst_contrast(Rgb::WHITE, Rgb::BLACK, a - 1),
        NEEDED
    ));
}

/// The verdicts a site can meet out of the box: every preset, both modes, each
/// veil. A derived colour can differ by one step on another machine; no verdict
/// is that close.
#[test]
fn no_preset_verdict_is_one_colour_step_from_the_edge() {
    for p in PRESETS {
        let look = derive(&Input::with_colors(p.primary, p.accent)).unwrap();
        for (name, alpha) in VEILS {
            // The verdict is the worst of the two modes.
            let ratio = Mode::ALL
                .iter()
                .map(|&mode| {
                    let tokens = &look.bands[&(Band::Inverse, mode)].colors;
                    let (text, veil) = (tokens["color.text.default"], tokens["color.surface.page"]);
                    worst_contrast(text, veil, alpha)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(
                (ratio - NEEDED).abs() > 0.1,
                "{} {name}: {ratio}",
                p.primary
            );
            let refused = on_veil(Role::TextDefault, name, &look);
            assert_eq!(refused.is_none(), reads(ratio, NEEDED), "{name}");
        }
    }
}

#[test]
fn what_is_stored_is_the_number_the_author_typed() {
    // Values on the edges of their decimals: none is recomputed on the way.
    for typed in [
        r#"{"light":{"l":0.57735,"c":0.00001,"h":359.99,"a":0.999},"dark":{"l":1,"c":0.4,"h":0,"a":1}}"#,
        r#"{"len":0.01,"unit":"rem"}"#,
        r#"{"deg":359.99}"#,
    ] {
        let held: Free = serde_json::from_str(typed).unwrap();
        assert_eq!(serde_json::to_string(&held).unwrap(), typed);
    }
}
