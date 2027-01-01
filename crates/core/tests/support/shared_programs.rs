//! The shared programs and the libraries that came out of the server: crates
//! of their own beside `crates/modules`, always built in. A guard that holds
//! the modules holds these too, or a query would vanish from every count by
//! moving here. One that is not in the tree yet is passed over;
//! `architecture.rs` is red for a crate that nobody has given a place.

use std::path::{Path, PathBuf};

pub const SHARED_PROGRAMS: [&str; 9] = [
    "assistant",
    "brand",
    "files",
    "markdown",
    "notices",
    "pages",
    "public",
    "theme",
    "visits",
];

/// Their directories, those that are there.
pub fn shared_programs(root: &Path) -> Vec<PathBuf> {
    let crates = root.join("crates");
    let all = SHARED_PROGRAMS.iter().map(|name| crates.join(name));
    all.filter(|dir| dir.join("Cargo.toml").is_file()).collect()
}
