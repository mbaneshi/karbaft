//! The derivation's gate skips a pair whose colour a scheme lacks, so a
//! colour that went missing would turn nothing red. This names what each
//! scheme must hold.
//!
//! Seen red with a planted fault: `color.state.info` removed from dark mode
//! (`dark lacks`), and `color.focus.ring` left out of the bands
//! (`band muted light lacks`).

use karb_core::theme::palette::{self, Surface};
use karb_core::theme::scale::Tone;
use karb_core::theme::{Band, Check, Input, Mode, ModeTokens, PAIRS, PRESETS, derive};
use std::collections::BTreeSet;

/// The colours of `PAIRS` that a band (and a palette tone, which has the same
/// set) does not hold, and why. This list is the one place that names the
/// smaller set: everything else in `PAIRS` must be there. Inside a band these
/// keep the page mode's value, and no pair measures them against the band's
/// own colours.
const BAND_LEAVES_OUT: &[(&str, &str)] = &[
    (
        "color.surface.sunken",
        "a band has a ground and a card only",
    ),
    ("color.surface.hover", "a band has a ground and a card only"),
    (
        "color.surface.selected",
        "a band has a ground and a card only",
    ),
    (
        "color.surface.inverse",
        "the inverse scheme is a band itself",
    ),
    (
        "color.text.on-inverse",
        "the inverse scheme is a band itself",
    ),
    (
        "color.state.success",
        "a band re-maps only the form's error state",
    ),
    (
        "color.state.warning",
        "a band re-maps only the form's error state",
    ),
    (
        "color.state.info",
        "a band re-maps only the form's error state",
    ),
    (
        "color.text.on-state",
        "a band re-maps only the form's error state",
    ),
];

/// `t` holds every colour of `must`, and every pair of them was measured.
fn holds(scope: &str, t: &ModeTokens, must: &BTreeSet<&str>, got: &[Check]) {
    let missing: Vec<&&str> = must
        .iter()
        .filter(|n| !t.colors.contains_key(**n))
        .collect();
    assert!(missing.is_empty(), "{scope} lacks {missing:?}");
    let pairs = PAIRS
        .iter()
        .filter(|(text, surface, _)| must.contains(text) && must.contains(surface))
        .count();
    let measured = got.iter().filter(|c| c.scope == scope).count();
    assert_eq!(measured, pairs, "{scope}: pairs measured");
}

#[test]
fn no_scheme_loses_a_colour_of_a_pair() {
    let named: BTreeSet<&str> = PAIRS.iter().flat_map(|(t, s, _)| [*t, *s]).collect();
    let left_out: BTreeSet<&str> = BAND_LEAVES_OUT.iter().map(|(n, _)| *n).collect();
    assert!(
        left_out.is_subset(&named),
        "BAND_LEAVES_OUT names a colour of no pair"
    );
    let smaller: BTreeSet<&str> = named.difference(&left_out).copied().collect();

    for p in PRESETS {
        let i = Input::with_colors(p.primary, p.accent);
        let d = derive(&i).unwrap_or_else(|e| panic!("{}: {e}", p.id));
        for mode in Mode::ALL {
            holds(mode.name(), &d.modes[&mode], &named, &d.checks);
            for band in Band::ALL {
                let scope = format!("band {} {}", band.name(), mode.name());
                let t = &d.bands[&(band, mode)];
                holds(&scope, t, &smaller, &d.checks);
                // A band that starts to hold one of the left out colours
                // must leave the list, so the list stays the whole truth.
                let extra: Vec<&&str> = left_out
                    .iter()
                    .filter(|n| t.colors.contains_key(**n))
                    .collect();
                assert!(extra.is_empty(), "{scope} also holds {extra:?}");
            }
        }
        for tone in Tone::ALL {
            let step = Surface::Tone(tone);
            // A default tone of some preset may be refused: not this test's.
            if let Ok(Some(s)) = palette::scheme(&i, step) {
                holds(step.name(), &s.tokens, &smaller, &s.checks);
            }
        }
    }
}
