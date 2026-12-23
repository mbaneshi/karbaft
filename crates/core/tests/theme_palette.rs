//! The site's palette (#670 package 1): tones, blends and the page ground
//! are schemes of the same tokens a band has, and text on every one of them
//! passes the same pairs.

use karb_core::settings::SettingsGroup;
use karb_core::site::theme::{BrandPreset, ThemeSettings};
use karb_core::theme::palette::{self, Palette, Stops, Surface};
use karb_core::theme::scale::{Blend, Stop, Tone};
use karb_core::theme::{Input, Mode, Oklch, PAIRS, Rgb, contrast};
use serde_json::{Value, json};

fn hex(c: Rgb) -> String {
    c.to_string()
}

/// The five presets and a custom pair, as derivation inputs.
fn sites() -> Vec<Input> {
    let presets = [
        BrandPreset::Orosi,
        BrandPreset::Firouzeh,
        BrandPreset::Anar,
        BrandPreset::Zafaran,
        BrandPreset::Sang,
    ];
    let mut out: Vec<Input> = presets
        .into_iter()
        .map(|preset| {
            let t = ThemeSettings {
                preset,
                ..Default::default()
            };
            t.input().unwrap()
        })
        .collect();
    out.push(Input::with_colors(
        Rgb::parse("#2855A6").unwrap(),
        Rgb::parse("#F2B84B").unwrap(),
    ));
    out
}

/// Site colours across the whole wheel: 36 hues, 5 lightnesses, 2 chromas.
fn sweep() -> Vec<Rgb> {
    let mut out = vec![];
    for h in 0..36 {
        for l in [0.2, 0.4, 0.55, 0.7, 0.9] {
            for c in [0.05, 0.16] {
                out.push(Oklch::new(l, c, f64::from(h) * 10.0).to_rgb());
            }
        }
    }
    out
}

fn with_tone(mut input: Input, t: Tone, c: Rgb) -> Input {
    input.palette.tones.insert(t, hex(c));
    input
}

/// Every pair of `PAIRS` the scheme defines, at its minimum.
fn assert_pairs(scheme: &palette::Scheme, what: &str) {
    let mut seen = 0;
    for (text, surface, min) in PAIRS {
        let (Some(a), Some(b)) = (
            scheme.tokens.colors.get(text),
            scheme.tokens.colors.get(surface),
        ) else {
            continue;
        };
        seen += 1;
        let r = contrast(*a, *b);
        assert!(r >= *min, "{what}: pair {seen} is {r:.3}, needs {min}");
    }
    assert!(seen >= 10, "{what}: only {seen} pairs");
    assert!(scheme.checks.iter().all(|c| c.pass()), "{what}");
    assert_eq!(scheme.tokens.colors.len(), 12, "{what}");
}

#[test]
fn every_tone_scheme_passes_every_pair_in_both_modes() {
    // A tone is the same colour in both modes, so one scheme serves both.
    for (i, site) in sites().into_iter().enumerate() {
        for t in Tone::ALL {
            let s = palette::scheme(&site, Surface::Tone(t)).unwrap().unwrap();
            assert_pairs(&s, &format!("site {i} default {}", t.name()));
            assert_eq!(
                s.tokens.colors["color.surface.page"],
                palette::tone(&site, t)
            );
            assert!(s.blend.is_none());
        }
        let mut drawn = 0;
        for c in sweep() {
            let own = with_tone(site.clone(), Tone::T2, c);
            // A colour no text reads on is refused, never drawn unreadable.
            if let Ok(s) = palette::scheme(&own, Surface::Tone(Tone::T2)) {
                let s = s.unwrap();
                assert_eq!(s.tokens.colors["color.surface.page"], c);
                assert_pairs(&s, &format!("site {i} tone {c}"));
                drawn += 1;
            }
        }
        // The sweep is not empty-handed: most colours take a text colour.
        assert!(drawn * 2 > sweep().len(), "site {i}: {drawn} tones drawn");
    }
}

#[test]
fn the_default_tones_are_six_colours_of_the_sites_own_brand() {
    for site in sites() {
        let tones: Vec<Rgb> = Tone::ALL.iter().map(|t| palette::tone(&site, *t)).collect();
        for (i, a) in tones.iter().enumerate() {
            assert!(tones[i + 1..].iter().all(|b| a != b), "{tones:?}");
        }
        let first = tones[0].to_oklch().h;
        let d = (first - site.accent.to_oklch().h).rem_euclid(360.0);
        assert!(d.min(360.0 - d) < 6.0, "starts at the accent's hue: {d}");
    }
    // A site's own tone replaces the default; the others stay.
    let site = with_tone(sites().remove(0), Tone::T3, Rgb::parse("#38C8BE").unwrap());
    assert_eq!(
        hex(palette::tone(&site, Tone::T3)).to_lowercase(),
        "#38c8be"
    );
    assert_eq!(
        palette::tone(&site, Tone::T1),
        palette::tone(&sites().remove(0), Tone::T1)
    );
}

/// Every colour a browser draws along a blend of two hex stops: each
/// channel mixed in sRGB and rounded, at 101 points.
fn along(a: Rgb, b: Rgb) -> Vec<Rgb> {
    (0..=100)
        .map(|k| {
            let t = f64::from(k) / 100.0;
            let m = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * t).round() as u8;
            Rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
        })
        .collect()
}

const TEXT_TOKENS: [(&str, f64); 6] = [
    ("color.text.default", 4.5),
    ("color.text.muted", 4.5),
    ("color.text.brand", 4.5),
    ("color.state.danger", 4.5),
    ("color.accent.edge", 3.0),
    ("color.border.strong", 3.0),
];

fn with_blend(mut input: Input, from: Rgb, to: Option<Rgb>) -> Input {
    input.palette.tones.insert(Tone::T1, hex(from));
    if let Some(to) = to {
        input.palette.tones.insert(Tone::T2, hex(to));
    }
    let stops = Stops {
        from: Stop::T1,
        to: to.map(|_| Stop::T2),
    };
    input.palette.blends.insert(Blend::B1, stops);
    input
}

#[test]
fn text_reads_on_every_point_of_every_accepted_blend() {
    let colours = sweep();
    let (mut accepted, mut refused) = (0, 0);
    for site in sites().into_iter().take(2) {
        // Every thirteenth pair of the sweep: about 10,000 blends per site.
        for (i, a) in colours.iter().enumerate() {
            for b in colours.iter().skip(i % 13).step_by(13) {
                let own = with_blend(site.clone(), *a, Some(*b));
                let Ok(s) = palette::scheme(&own, Surface::Blend(Blend::B1)) else {
                    refused += 1;
                    continue;
                };
                let s = s.unwrap();
                accepted += 1;
                assert_eq!(s.blend, Some((*a, *b)));
                for point in along(*a, *b) {
                    for (token, min) in TEXT_TOKENS {
                        let r = contrast(s.tokens.colors[token], point);
                        assert!(r >= min, "{a} to {b} at {point}: {token} is {r:.3}");
                    }
                }
            }
        }
    }
    assert!(accepted > 1000 && refused > 1000, "{accepted} {refused}");
}

#[test]
fn a_blend_no_text_reads_across_is_refused_with_its_pair() {
    // Saffron to lapis: dark text fails on lapis, light text on saffron.
    let (saffron, lapis) = (
        Rgb::parse("#F2B84B").unwrap(),
        Rgb::parse("#2855A6").unwrap(),
    );
    let site = with_blend(sites().remove(0), saffron, Some(lapis));
    let r = palette::scheme(&site, Surface::Blend(Blend::B1)).unwrap_err();
    assert_eq!(r.field, "palette/blends/blend-1/from");
    assert!(r.ratio < 4.5 && r.min == 4.5, "{r:?}");
    assert!(
        r.scope.contains("#f2b84b") && r.scope.contains("#2855a6"),
        "{}",
        r.scope
    );
    let theme = ThemeSettings {
        palette: site.palette.clone(),
        ..Default::default()
    };
    let e = theme.check().unwrap_err();
    assert_eq!(
        e.codes
            .get("/palette/blends/blend-1/from")
            .map(String::as_str),
        Some("palette.blend")
    );
    // Coral to turquoise is darkest between its stops, and still reads.
    let site = with_blend(
        sites().remove(0),
        Rgb::parse("#E76F51").unwrap(),
        Some(Rgb::parse("#38C8BE").unwrap()),
    );
    assert!(palette::scheme(&site, Surface::Blend(Blend::B1)).is_ok());
}

#[test]
fn a_blend_to_its_own_shade_is_always_accepted() {
    for site in sites() {
        let mut tried = 0;
        for c in sweep() {
            let own = with_blend(site.clone(), c, None);
            if palette::scheme(&own, Surface::Tone(Tone::T1)).is_err() {
                continue;
            }
            tried += 1;
            let s = palette::scheme(&own, Surface::Blend(Blend::B1));
            let s = s.unwrap_or_else(|r| panic!("{c}: {r:?}")).unwrap();
            let (from, to) = s.blend.unwrap();
            assert_eq!(from, c);
            assert_ne!(to, c);
            for point in along(from, to) {
                let r = contrast(s.tokens.colors["color.text.default"], point);
                assert!(r >= 4.5, "{c} at {point}: {r:.3}");
            }
        }
        assert!(tried * 2 > sweep().len(), "{tried} blends tried");
    }
    // A blend the site did not set draws nothing.
    let none = palette::scheme(&sites().remove(0), Surface::Blend(Blend::B2));
    assert_eq!(none.unwrap(), None);
    let band = Surface::Band(karb_core::site::Band::Brand);
    assert_eq!(palette::scheme(&sites().remove(0), band).unwrap(), None);
}

fn theme_with(palette: Value) -> ThemeSettings {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["palette"] = palette;
    serde_json::from_value(ThemeSettings::upgrade_value(v)).unwrap()
}

#[test]
fn a_ground_keeps_every_pair() {
    // Grounds on the edge of the paper range, every hue.
    for site in sites() {
        for h in 0..12 {
            let edge = Oklch::new(0.935, 0.036, f64::from(h) * 30.0).to_rgb();
            let ground = palette::nearest_ground(edge);
            let mut own = site.clone();
            own.palette.ground = Some(hex(ground));
            assert_eq!(palette::ground(&own), Some(ground), "{ground}");
            let d = karb_core::theme::derive(&own).unwrap();
            assert!(d.all_pass(), "{ground}");
            assert_eq!(d.modes[&Mode::Light].colors["color.surface.page"], ground);
        }
    }
}

#[test]
fn the_ground_stays_within_the_paper_range() {
    assert!(theme_with(json!({"ground": "#FFF8ED"})).check().is_ok());
    for outside in ["#2855A6", "#F2B84B", "#808080", "#FFD0D0"] {
        let t = theme_with(json!({"ground": outside}));
        let e = t.check().unwrap_err();
        assert_eq!(
            e.codes.get("/palette/ground").map(String::as_str),
            Some("palette.ground"),
            "{outside}"
        );
        // Named: the nearest accepted colour, which is then accepted.
        let near = palette::nearest_ground(Rgb::parse(outside).unwrap());
        assert!(
            e.get("/palette/ground").unwrap().contains(&hex(near)),
            "{outside}"
        );
        assert!(
            theme_with(json!({"ground": hex(near)})).check().is_ok(),
            "{near}"
        );
        // Ignored at render: the site draws as if it had none.
        assert_eq!(
            t.derive_or_default().css(),
            ThemeSettings::default().derive().unwrap().css()
        );
    }
}

#[test]
fn the_ground_changes_light_mode_only() {
    let plain = ThemeSettings::default().derive().unwrap();
    let own = theme_with(json!({"ground": "#FFF8ED"})).derive().unwrap();
    assert_eq!(plain.modes[&Mode::Dark], own.modes[&Mode::Dark]);
    assert_ne!(plain.modes[&Mode::Light], own.modes[&Mode::Light]);
    assert_eq!(
        hex(own.modes[&Mode::Light].colors["color.surface.page"]).to_lowercase(),
        "#fff8ed"
    );
    assert!(own.all_pass());
    // The four bands of the dark mode are untouched too.
    for ((band, mode), tokens) in &plain.bands {
        if *mode == Mode::Dark {
            assert_eq!(tokens, &own.bands[&(*band, *mode)]);
        }
    }
}

#[test]
fn a_theme_without_a_palette_derives_and_serializes_as_before() {
    let d = ThemeSettings::default();
    assert!(d.palette.is_empty());
    let v = serde_json::to_value(&d).unwrap();
    assert!(v.get("palette").is_none(), "{v}");
    assert!(v["scales"].is_null());
    // A stored theme of before reads, with no palette.
    let stored = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D",
        "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
        "motion": "subtle", "derivation_version": 1});
    let t: ThemeSettings = serde_json::from_value(stored).unwrap();
    assert_eq!(t.palette, Palette::default());
    assert_eq!(t.derive().unwrap().css(), d.derive().unwrap().css());
}

#[test]
fn an_emptied_palette_field_is_stored_absent() {
    // The form sends every field: an emptied one is null.
    let sent = json!({"ground": null,
        "tones": {"tone-1": "#F2B84B", "tone-2": null},
        "blends": {"blend-1": {"from": "tone-1", "to": null},
            "blend-2": {"from": null, "to": "accent"}, "blend-3": {"from": null, "to": null}}});
    let t = theme_with(sent);
    let v = serde_json::to_value(&t).unwrap();
    assert_eq!(
        v["palette"],
        json!({"tones": {"tone-1": "#F2B84B"}, "blends": {"blend-1": {"from": "tone-1"}}})
    );
    let empty = json!({"ground": null, "tones": {"tone-1": null}, "blends": {}});
    let v = serde_json::to_value(theme_with(empty)).unwrap();
    assert!(v.get("palette").is_none(), "{v}");
    // A colour is a colour; a stop is a name the site has.
    for bad in [
        json!({"tones": {"tone-1": "red"}}),
        json!({"tones": {"tone-7": "#000000"}}),
        json!({"blends": {"blend-1": {"from": "#F2B84B"}}}),
        json!({"blends": {"blend-1": {"from": "tone-1", "angle": 45}}}),
        json!({"ground": "linear-gradient(red, blue)"}),
    ] {
        let schema = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
        let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
        v["palette"] = bad.clone();
        let check = jsonschema::validator_for(&schema).unwrap();
        assert!(!check.is_valid(&v), "{bad}");
    }
}

#[test]
fn a_tone_or_a_blend_is_one_scheme_for_both_modes() {
    // A palette step's colour is the site's in both modes, so every token of
    // its scheme must be too: the page carries one rule for it, outside any
    // mode. The root differs by mode, and a ground changes the light root
    // only; neither reaches a palette scheme.
    for site in sites() {
        let root = karb_core::theme::derive(&site).unwrap();
        assert_ne!(root.modes[&Mode::Light], root.modes[&Mode::Dark]);
        let mut own = site.clone();
        own.palette.ground = Some("#FFF8ED".to_owned());
        let shade = Stops {
            from: Stop::T1,
            to: None,
        };
        own.palette.blends.insert(Blend::B1, shade);
        for s in Surface::all().into_iter().filter(|s| s.is_palette()) {
            let Ok(Some(with_ground)) = palette::scheme(&own, s) else {
                continue;
            };
            if let Ok(Some(plain)) = palette::scheme(&site, s) {
                assert_eq!(plain.tokens, with_ground.tokens, "{}", s.name());
            }
            // Its text reads on its own ground whatever the mode around it.
            assert_pairs(&with_ground, s.name());
        }
    }
}

// ---- Letters filled with a blend (`text_fill`) ----

#[test]
fn letters_filled_with_a_blend_read_only_where_every_point_does() {
    let white = Rgb(255, 255, 255);
    let site = sites().remove(0);
    // Two dark colours: every point of the blend reads on white.
    let dark = with_blend(
        site.clone(),
        Rgb(0x16, 0x23, 0x5A),
        Some(Rgb(0x8B, 0x1A, 0x2B)),
    );
    let got = palette::text_fill(&dark, Blend::B1, white).expect("a dark blend reads");
    assert_eq!(got, (Rgb(0x16, 0x23, 0x5A), Rgb(0x8B, 0x1A, 0x2B)));
    // A dark end and a pale end: the pale end does not read on white.
    let pale = with_blend(
        site.clone(),
        Rgb(0x16, 0x23, 0x5A),
        Some(Rgb(0xFF, 0xE0, 0x8A)),
    );
    assert!(palette::text_fill(&pale, Blend::B1, white).is_none());
    // A blend that crosses the surface's own lightness vanishes in the
    // middle, even though its two ends read.
    let grey = Rgb(0x80, 0x80, 0x80);
    let across = with_blend(
        site.clone(),
        Rgb(0x00, 0x00, 0x00),
        Some(Rgb(0xFF, 0xFF, 0xFF)),
    );
    assert!(palette::text_fill(&across, Blend::B1, grey).is_none());
    // A blend the site did not set draws nothing.
    assert!(palette::text_fill(&site, Blend::B2, white).is_none());
}
