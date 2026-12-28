//! The measure for see-through surfaces: text must read over the worst thing
//! that can lie behind them, proved from the colours alone.

use karb_core::theme::see_through::{least_alpha, worst_contrast};
use karb_core::theme::{Rgb, contrast};

fn hex(s: &str) -> Rgb {
    Rgb::parse(s).unwrap()
}

/// What a browser paints: the surface over the ground, channel by channel.
fn painted(surface: Rgb, alpha: u8, ground: Rgb) -> Rgb {
    let a = f64::from(alpha) / 255.0;
    let mix = |s: u8, g: u8| (a * f64::from(s) + (1.0 - a) * f64::from(g)).round() as u8;
    Rgb(
        mix(surface.0, ground.0),
        mix(surface.1, ground.1),
        mix(surface.2, ground.2),
    )
}

#[test]
fn no_ground_is_worse_than_the_measure_says() {
    let steps: Vec<u8> = (0..=255).step_by(15).collect();
    for (text, surface) in [
        ("#ffffff", "#000000"),
        ("#14202e", "#ffffff"),
        ("#14202e", "#f26b21"),
        ("#ff0000", "#00ffff"),
        ("#808080", "#ffffff"),
    ] {
        let (text, surface) = (hex(text), hex(surface));
        for alpha in [0, 64, 128, 180, 230, 255] {
            let claimed = worst_contrast(text, surface, alpha);
            for &r in &steps {
                for &g in &steps {
                    for &b in &steps {
                        let seen = contrast(text, painted(surface, alpha, Rgb(r, g, b)));
                        assert!(
                            seen >= claimed - 1e-9,
                            "{text} on {surface} at {alpha} over {r},{g},{b}: {seen} < {claimed}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn an_opaque_surface_measures_as_it_always_did() {
    let (text, surface) = (hex("#14202e"), hex("#f5f2ea"));
    assert_eq!(worst_contrast(text, surface, 255), contrast(text, surface));
}

#[test]
fn clear_glass_reads_as_nothing() {
    assert_eq!(worst_contrast(hex("#14202e"), hex("#ffffff"), 0), 1.0);
}

#[test]
fn white_text_on_black_glass_needs_137_of_255() {
    let (white, black) = (hex("#ffffff"), hex("#000000"));
    assert_eq!(least_alpha(white, black, 4.5), Some(137));
    assert!(worst_contrast(white, black, 137) >= 4.5);
    assert!(worst_contrast(white, black, 136) < 4.5);
}

#[test]
fn a_pair_that_fails_opaque_has_no_alpha() {
    assert_eq!(least_alpha(hex("#999999"), hex("#ffffff"), 4.5), None);
}
