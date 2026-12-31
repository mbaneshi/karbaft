//! The roles a site is given ready, and what the modules' manifests say each
//! may do. Plain data in, plain data out: it asks nothing of the kernel.

use anyhow::ensure;
use std::collections::{BTreeMap, BTreeSet};

/// Another name is a decision, not a line of a manifest.
const NAMES: [&str; 3] = ["secretary", "orders", "writer"];

/// What one manifest gives: role name to rights.
pub(crate) type Given = BTreeMap<String, Vec<String>>;

/// A module gives a ready role only its own rights: a command's (`rights`),
/// or one on a record type of its own (`types`).
pub(crate) fn check(
    id: &str,
    given: &Given,
    types: &[&str],
    rights: &[&str],
) -> anyhow::Result<()> {
    for (role, asked) in given {
        ensure!(
            NAMES.contains(&role.as_str()),
            "{id}: {role} is no ready role"
        );
        for right in asked {
            let on = right.split_once(':').map(|(on, _)| on);
            let own = rights.contains(&right.as_str()) || on.is_some_and(|on| types.contains(&on));
            ensure!(own, "{id}: {role} is given {right}, not a right of its own");
        }
    }
    Ok(())
}

/// The three ready roles with all that `given` gives each.
pub(crate) fn all<'a>(
    given: impl Iterator<Item = &'a Given> + Clone,
) -> BTreeMap<&'static str, BTreeSet<String>> {
    let of = |role: &'static str| {
        let rights = given.clone().filter_map(|g| g.get(role));
        (role, rights.flatten().cloned().collect())
    };
    NAMES.into_iter().map(of).collect()
}
