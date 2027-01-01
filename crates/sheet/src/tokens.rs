//! Design tokens for the public renderer (ADR 0021, Rangnameh R1, FD-27).
//!
//! Two sources: the static roles (touch size, type scale, layers) are DTCG
//! JSON in `design/tokens/`, compiled offline by
//! `web/dashboard/scripts/tokens.mjs` (no Node at build or run time; CI fails
//! when the committed output is stale). Every brand-dependent role is
//! derived per site from the `theme` settings by
//! [`karb_theme::derive`], in both colour modes plus the four band
//! schemes, and emitted here as one `<style>` body.

use karb_theme::settings::ThemeSettings;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The customer site's static roles (`:root`).
pub const SITE_STATIC_CSS: &str = include_str!("../../server/assets/tokens/site.css");

/// The dashboard manifest's resolved modes (the contrast gate reads it).
#[cfg(test)]
const DASHBOARD_JSON: &str = include_str!("../../server/assets/tokens/dashboard.json");

/// A few recent derivations: the live theme and an open preview or two.
const CACHE: usize = 8;

static RECENT: Mutex<VecDeque<(ThemeSettings, Arc<str>)>> = Mutex::new(VecDeque::new());

/// Every token the public site reads for `theme`: the static roles, then
/// the derived ones. Never fails: a theme that does not derive (a stored
/// value from a newer build, say) falls back to the platform default.
pub fn site_css(theme: &ThemeSettings) -> Arc<str> {
    if let Some((_, css)) = RECENT
        .lock()
        .expect("token cache lock")
        .iter()
        .find(|(t, _)| t == theme)
    {
        return css.clone();
    }
    let derived = theme.derive().unwrap_or_else(|e| {
        tracing::warn!(error = %e, "theme does not derive; using the default theme");
        ThemeSettings::default()
            .derive()
            .expect("the default theme derives")
    });
    let css: Arc<str> = format!("{SITE_STATIC_CSS}{}", derived.css()).into();
    let mut recent = RECENT.lock().expect("token cache lock");
    if recent.len() == CACHE {
        recent.pop_front();
    }
    recent.push_back((theme.clone(), css.clone()));
    css
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_theme::{PAIRS, Rgb, contrast};
    use serde_json::Value;

    #[test]
    fn site_css_has_static_and_derived_roles() {
        let css = site_css(&ThemeSettings::default());
        assert!(css.starts_with("/* Generated"));
        for role in [
            "--size-touch:",
            "--font-size-md:",
            "--color-surface-page:",
            "--color-text-default:",
            "--color-accent-on-accent:",
            "--font-body:",
            "--radius-control:",
            "--motion-fast:",
        ] {
            assert!(css.contains(role), "{role}");
        }
        // Cached: the same theme gives the same allocation.
        assert!(Arc::ptr_eq(&css, &site_css(&ThemeSettings::default())));
    }

    #[test]
    fn site_static_css_has_no_derived_role() {
        for derived in [
            "--color-",
            "--radius-",
            "--space-",
            "--motion-",
            "--shadow-",
            "--font-body",
        ] {
            assert!(!SITE_STATIC_CSS.contains(derived), "{derived}");
        }
    }

    /// The CI contrast gate for the fixed dashboard manifest: the same
    /// pairs and minimums the site derivation is held to, in both modes.
    #[test]
    fn dashboard_manifest_passes_every_pair_in_both_modes() {
        let v: Value = serde_json::from_str(DASHBOARD_JSON).unwrap();
        let modes = v["modes"].as_object().unwrap();
        assert!(modes.contains_key("light") && modes.contains_key("dark"));
        let mut checked = 0;
        for (mode, tokens) in modes {
            let color = |name: &str| tokens[name].as_str().and_then(Rgb::parse);
            for (text, surface, min) in PAIRS {
                let (Some(t), Some(s)) = (color(text), color(surface)) else {
                    panic!("{mode}: {text} or {surface} missing or not #rrggbb");
                };
                let ratio = contrast(t, s);
                assert!(
                    ratio >= *min,
                    "dashboard {mode}: {text} {t} on {surface} {s} = {ratio:.2} < {min}"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, PAIRS.len() * 2);
    }

    /// The dashboard's categorical data palette: every series mark and the
    /// "other" bucket at 3:1 (WCAG 1.4.11, graphical objects) against the
    /// page, raised and sunken surfaces, in both modes.
    #[test]
    fn dashboard_data_palette_is_3_to_1_on_every_surface() {
        let v: Value = serde_json::from_str(DASHBOARD_JSON).unwrap();
        for (mode, tokens) in v["modes"].as_object().unwrap() {
            let color = |name: &str| {
                tokens[name]
                    .as_str()
                    .and_then(Rgb::parse)
                    .unwrap_or_else(|| panic!("{mode}: {name}"))
            };
            let marks = (1..=6)
                .map(|i| format!("color.data.series.{i}"))
                .chain(["color.data.other".to_owned()]);
            for mark in marks {
                for surface in [
                    "color.surface.page",
                    "color.surface.raised",
                    "color.surface.sunken",
                ] {
                    let ratio = contrast(color(&mark), color(surface));
                    assert!(
                        ratio >= 3.0,
                        "dashboard {mode}: {mark} on {surface} = {ratio:.2}"
                    );
                }
            }
        }
    }

    /// The dashboard manifest's resolved colour for `name` in `mode`.
    fn dashboard_colour(mode: &str, name: &str) -> Rgb {
        let v: Value = serde_json::from_str(DASHBOARD_JSON).unwrap();
        v["modes"][mode][name]
            .as_str()
            .and_then(Rgb::parse)
            .unwrap_or_else(|| panic!("{mode}: {name} missing or not #rrggbb"))
    }

    /// Brand v1.0 (spec 2026-12-09), with the dashboard's grounds, text and
    /// accent as the founder accepted them on 2026-12-31: the approved values
    /// sit in the roles they are assigned.
    #[test]
    fn brand_v1_primary_roles_have_the_approved_values() {
        for (mode, name, hex) in [
            ("light", "color.surface.page", "#f6f7f8"),
            ("light", "color.surface.raised", "#ffffff"),
            ("light", "color.surface.inverse", "#006b70"),
            ("light", "color.text.default", "#14191d"),
            ("light", "color.text.brand", "#006b70"),
            ("light", "color.focus.ring", "#006b70"),
            ("light", "color.accent.default", "#006b70"),
            ("light", "color.accent.on-accent", "#ffffff"),
            ("light", "color.accent.edge", "#006b70"),
            ("light", "color.state.info", "#2855a6"),
            ("dark", "color.surface.page", "#0e1114"),
            ("dark", "color.surface.raised", "#161a1e"),
            ("dark", "color.text.default", "#eef1f3"),
            ("dark", "color.text.muted", "#a2adb6"),
            ("dark", "color.text.brand", "#38c8be"),
            ("dark", "color.surface.inverse", "#38c8be"),
            ("dark", "color.accent.default", "#38c8be"),
        ] {
            let want = Rgb::parse(hex).unwrap();
            assert_eq!(dashboard_colour(mode, name), want, "{mode}: {name}");
        }
    }

    /// Saffron fails as text or a thin line on light surfaces (1.70:1), so
    /// `accent.default` is only ever a fill under `on-accent`; the line
    /// colour is `accent.edge`, at 3:1 on page and raised in both modes.
    #[test]
    fn brand_v1_saffron_is_never_text_on_light_surfaces() {
        for (text, surface, _) in PAIRS {
            assert_ne!(
                *text, "color.accent.default",
                "accent.default as text on {surface}"
            );
        }
        for mode in ["light", "dark"] {
            for surface in ["color.surface.page", "color.surface.raised"] {
                let edge = dashboard_colour(mode, "color.accent.edge");
                let ratio = contrast(edge, dashboard_colour(mode, surface));
                assert!(
                    ratio >= 3.0,
                    "{mode}: accent.edge on {surface} = {ratio:.2}"
                );
            }
        }
    }

    /// Pairs `PAIRS` leaves out but the dashboard uses: every text role on
    /// the hover and selected surfaces (nav, tables, menus), and the focus
    /// ring on sunken, in both modes.
    #[test]
    fn brand_v1_dark_hover_selected_pairs_pass() {
        for mode in ["light", "dark"] {
            for text in ["color.text.default", "color.text.muted", "color.text.brand"] {
                for surface in ["color.surface.hover", "color.surface.selected"] {
                    let ratio = contrast(
                        dashboard_colour(mode, text),
                        dashboard_colour(mode, surface),
                    );
                    assert!(ratio >= 4.5, "{mode}: {text} on {surface} = {ratio:.2}");
                }
            }
            let ring = contrast(
                dashboard_colour(mode, "color.focus.ring"),
                dashboard_colour(mode, "color.surface.sunken"),
            );
            assert!(ring >= 3.0, "{mode}: focus.ring on sunken = {ring:.2}");
        }
    }

    /// The token structure is one: every colour role the site derivation
    /// emits exists in `design/tokens/semantic.json`, and the reverse.
    #[test]
    fn derivation_and_semantic_tier_name_the_same_colour_roles() {
        let semantic: Value =
            serde_json::from_str(include_str!("../../../design/tokens/semantic.json")).unwrap();
        fn walk(v: &Value, path: &str, out: &mut Vec<String>) {
            let Some(o) = v.as_object() else { return };
            if o.contains_key("$value") {
                out.push(path.to_owned());
                return;
            }
            for (k, child) in o {
                if !k.starts_with('$') {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    walk(child, &p, out);
                }
            }
        }
        let mut names = vec![];
        walk(&semantic, "", &mut names);
        let mut semantic_colours: Vec<String> = names
            .iter()
            .filter(|n| n.starts_with("color.") || n.starts_with("shadow."))
            // The data palette is dashboard-only; a site derives none.
            .filter(|n| !n.starts_with("color.data."))
            .cloned()
            .collect();
        semantic_colours.sort();
        let d = ThemeSettings::default().derive().unwrap();
        let light = &d.modes[&karb_theme::Mode::Light];
        let mut derived: Vec<String> = light
            .colors
            .keys()
            .chain(light.extra.keys())
            .map(|k| k.to_string())
            .collect();
        derived.sort();
        assert_eq!(derived, semantic_colours);
        let mut statics: Vec<&str> = d.statics.keys().copied().collect();
        statics.sort();
        for s in statics {
            assert!(names.iter().any(|n| n == s), "{s} is not in semantic.json");
        }
    }
}
