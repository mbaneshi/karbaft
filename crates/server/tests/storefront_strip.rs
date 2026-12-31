//! A gallery set to scroll stays one row of full tiles under the storefront
//! theme: its grid rules, which name every gallery, give the strip no columns.

#[test]
fn the_storefront_grid_leaves_the_strip_alone() {
    let css = include_str!("../../../themes/storefront/css/look.css");
    let grid = css.rfind(".gallery{grid-template-columns:").unwrap();
    let strip = css.rfind(".gallery-scroll{grid-template-columns:none}");
    assert!(
        strip.is_some_and(|at| at > grid),
        "the last word on the strip's columns is a gallery grid"
    );
}
