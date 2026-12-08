//! Design tokens for the public renderer (ADR 0021; W0 skeleton for
//! Rangnameh R1).
//!
//! The source is DTCG JSON in `design/tokens/`; `web/dashboard/scripts/tokens.mjs`
//! compiles it offline and commits the output, so building the binary needs
//! no Node. CI fails if the committed output is stale. Not yet used by
//! `base.html`: the R1 lane moves the public theme onto these variables and
//! adds derivation from the owner's brand.

/// The customer site's default manifest as CSS custom properties (`:root`).
pub const CUSTOMER_DEFAULT_CSS: &str = include_str!("../assets/tokens/customer-default.css");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customer_default_declares_the_semantic_roles() {
        assert!(CUSTOMER_DEFAULT_CSS.starts_with("/* Generated"));
        for role in [
            "--color-surface-page:",
            "--color-text-default:",
            "--color-accent-default:",
            "--font-body:",
        ] {
            assert!(CUSTOMER_DEFAULT_CSS.contains(role), "{role}");
        }
    }
}
