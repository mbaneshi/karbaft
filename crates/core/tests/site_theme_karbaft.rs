//! karbaft.ir's own site theme (brand v1.0): a `custom` pair, data in the
//! site's pack, never engine code. The derivation is the authority: every
//! `PAIRS` check must pass in both modes and every band scheme, with no
//! refusal (spec 2026-12-09-brand-identity-v1-design §2a.1).

use ground_core::site::theme::{BrandPreset, ThemeSettings};
use ground_core::theme::{Mode, Rgb};
use serde_json::Value;

const PACK: &str = include_str!("../../../sites/karbaft.ir/pack.json");
const BRANDS: &str = include_str!("../../../web/dashboard/e2e-site/brands.json");

fn pack_theme() -> ThemeSettings {
    let v: Value = serde_json::from_str(PACK).unwrap();
    serde_json::from_value(v["theme"].clone()).unwrap()
}

#[test]
fn karbaft_site_theme_pair_passes_derivation() {
    let theme = pack_theme();
    assert_eq!(theme.preset, BrandPreset::Custom);
    // Brand v1.0: ink primary, saffron accent.
    assert_eq!(
        theme.colors(),
        Some((
            Rgb::parse("#11262D").unwrap(),
            Rgb::parse("#F2B84B").unwrap()
        ))
    );
    let derived = theme.derive().expect("the pair derives without a refusal");
    assert!(derived.modes.contains_key(&Mode::Light) && derived.modes.contains_key(&Mode::Dark));
    let scopes: std::collections::BTreeSet<_> =
        derived.checks.iter().map(|c| c.scope.clone()).collect();
    // light, dark, and four bands in each mode.
    assert_eq!(scopes.len(), 10, "{scopes:?}");
    for c in &derived.checks {
        assert!(
            c.pass(),
            "{}: {} on {} = {:.2} < {}",
            c.scope,
            c.text,
            c.surface,
            c.ratio,
            c.min
        );
    }
}

#[test]
fn karbaft_e2e_brand_matches_the_pack() {
    let brands: Value = serde_json::from_str(BRANDS).unwrap();
    let e2e: ThemeSettings = serde_json::from_value(brands["karbaft"]["theme"].clone()).unwrap();
    assert_eq!(e2e, pack_theme());
}
