use std::path::Path;

fn main() {
    let dir =
        Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../web/dashboard/build");
    println!("cargo:rerun-if-changed=../../web/dashboard/build");
    if !dir.join("index.html").is_file() {
        panic!(
            "web/dashboard/build is missing — run: pnpm -C web/dashboard install && pnpm -C web/dashboard build"
        );
    }
}
