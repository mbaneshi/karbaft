//! A copy of a pack with every picture shrunk to a few pixels, for the tests
//! that apply every pack but whose subject is not the pictures. Encoding the
//! real ones took most of their time.
//!
//! The real pictures still go through the upload at full size, each group in
//! a test that must therefore never take a copy from here:
//!
//! - `packs/`: `every_pack_applies_on_the_demo_build_and_twice_adds_nothing`
//!   (`demo_packs.rs`);
//! - the packs' demo data: `demo_rows_land_once` (`pack_demo.rs`);
//! - `showcases/`: `every_showcase_applies_and_renders` (`showcases.rs`), in
//!   its run with demo data, or its only run;
//! - the proof storefront: `proof_site.rs`.
//!
//! The first three walk the folders, so a new one is covered without a change.

use std::path::{Path, PathBuf};

/// A thinned copy, gone when this is dropped.
pub struct Thin {
    _root: tempfile::TempDir,
    path: PathBuf,
}

impl Thin {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The pack in a folder of its own, under the same name: the same files under
/// the same names. A file in `media/` that does not open as a picture is
/// copied as it is.
pub fn thin(pack: &Path) -> Thin {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(pack.file_name().unwrap());
    std::fs::create_dir(&path).unwrap();
    copy(pack, &path, false);
    Thin { _root: root, path }
}

fn copy(from: &Path, to: &Path, pictures: bool) {
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source.is_dir() {
            std::fs::create_dir(&target).unwrap();
            copy(&source, &target, pictures || entry.file_name() == "media");
        } else if !(pictures && shrunk(&source, &target)) {
            std::fs::copy(&source, &target).unwrap();
        }
    }
}

fn shrunk(source: &Path, target: &Path) -> bool {
    image::open(source).is_ok_and(|picture| picture.thumbnail_exact(8, 8).save(target).is_ok())
}
