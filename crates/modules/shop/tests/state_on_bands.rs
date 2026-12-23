//! The «موجود» state is drawn in the success colour only on a light page; on every other
//! surface it takes the surface's own text colour, which each band's contrast pair keeps
//! readable (a shop's products in a brand band, #670).

const STYLE: &str = include_str!("../templates/style.html");

#[test]
fn the_state_follows_the_surface_it_stands_on() {
    // The default stays the success colour (light and muted pages).
    assert!(STYLE.contains(".shop-state-in { color: var(--color-state-success); }"));
    // Any other band, tone or blend: the text colour of that surface, and no success green.
    let rule = STYLE
        .split('}')
        .find(|r| {
            r.contains(
                "[data-band]:not([data-band=\"light\"], [data-band=\"muted\"]) .shop-state-in",
            )
        })
        .expect("the rule for the other surfaces");
    assert!(rule.contains("color: var(--color-text-default)"), "{rule}");
    assert!(!rule.contains("state-success"), "{rule}");
    // The rule comes after the default, so it wins on equal weight (the selector is stronger anyway).
    let default_at = STYLE.find(".shop-state-in { color").unwrap();
    let band_at = STYLE.find("[data-band]:not(").unwrap();
    assert!(default_at < band_at);
}
