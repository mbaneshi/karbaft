//! A copy of a pack with every picture shrunk to a few pixels, for the tests
//! that apply every pack but whose subject is not the pictures. Encoding the
//! real ones took most of their time. The real pictures are still applied by
//! `every_pack_applies_on_the_demo_build_and_twice_adds_nothing` (the pack's)
//! and `demo_rows_land_once` (the demo data's too).

use std::path::Path;

/// The pack in a folder of its own: the same files under the same names. A
/// file in `media/` that does not open as a picture is copied as it is.
pub fn thin(pack: &Path) -> tempfile::TempDir {
    let out = tempfile::tempdir().unwrap();
    copy(pack, out.path(), false);
    out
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
