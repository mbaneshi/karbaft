//! The one rule for an address segment.

/// Slugs are `^[a-z0-9-]{1,60}$`: page and module addresses follow it.
pub fn slug_ok(slug: &str) -> bool {
    (1..=60).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
