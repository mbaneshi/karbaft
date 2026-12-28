//! The measure for see-through surfaces: text must read over the worst thing
//! that can lie behind them, proved from the colours alone.

use karb_core::theme::free::Free;
use karb_core::theme::see_through::{gradient_contrast, least_alpha, seen, worst_contrast};
use karb_core::theme::{Input, Mode, PRESETS, Rgb, contrast, derive};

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

#[test]
fn a_gradient_can_be_darker_between_its_stops_than_at_them() {
    let (black, red, blue) = (hex("#000000"), hex("#ff0000"), hex("#0000ff"));
    let worst = gradient_contrast(black, &[(red, 255), (blue, 255)]);
    assert!(worst < contrast(black, red).min(contrast(black, blue)));
}

#[test]
fn text_inside_a_gradients_range_reads_as_nothing() {
    let stops = [(hex("#000000"), 255), (hex("#ffffff"), 255)];
    assert!(gradient_contrast(hex("#808080"), &stops) < 1.05);
}

/// Stops as a browser mixes them: in sRGB, each weighted by its opacity.
#[test]
fn no_point_of_a_gradient_is_worse_than_the_measure_says() {
    let stops = [
        (hex("#1b2a4a"), 255u8),
        (hex("#f26b21"), 90),
        (hex("#ffffff"), 200),
    ];
    for text in ["#ffffff", "#000000", "#14202e", "#808080"] {
        let text = hex(text);
        let claimed = gradient_contrast(text, &stops);
        for pair in stops.windows(2) {
            let ((c1, a1), (c2, a2)) = (pair[0], pair[1]);
            for k in 0..=1000 {
                let t = f64::from(k) / 1000.0;
                let a = f64::from(a1) * (1.0 - t) + f64::from(a2) * t;
                let part = |x: u8, y: u8| {
                    let p =
                        f64::from(x) * f64::from(a1) * (1.0 - t) + f64::from(y) * f64::from(a2) * t;
                    (p / a).round() as u8
                };
                let c = Rgb(part(c1.0, c2.0), part(c1.1, c2.1), part(c1.2, c2.2));
                for ground in [0, 128, 255] {
                    let g = Rgb(ground, ground, ground);
                    let got = contrast(text, painted(c, a.round() as u8, g));
                    assert!(got >= claimed - 0.03, "{text} at {t}: {got} < {claimed}");
                }
            }
        }
    }
}

#[test]
fn a_free_colour_is_seen_as_its_hex_or_its_role() {
    let colour = |v: serde_json::Value| match serde_json::from_value::<Free>(v).unwrap() {
        Free::Colour(c) => c,
        other => panic!("{other:?}"),
    };
    let p = &PRESETS[0];
    let d = derive(&Input::with_colors(p.primary, p.accent)).unwrap();
    let tokens = &d.modes[&Mode::Light];
    let half = serde_json::json!({"l": 1, "c": 0, "h": 0, "a": 0.5});
    let black = serde_json::json!({"l": 0, "c": 0, "h": 0, "a": 1});
    let paint = colour(serde_json::json!({"light": half, "dark": black}));
    assert_eq!(
        seen(paint, Mode::Light, tokens),
        Some((hex("#ffffff"), 128))
    );
    assert_eq!(seen(paint, Mode::Dark, tokens), Some((hex("#000000"), 255)));
    let muted = colour(serde_json::json!({"role": "text.muted"}));
    let want = tokens.colors["color.text.muted"];
    assert_eq!(seen(muted, Mode::Light, tokens), Some((want, 255)));
}
