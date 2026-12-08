use std::path::Path;
use std::process::Command;

fn main() {
    let dir =
        Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../web/dashboard/build");
    println!("cargo:rerun-if-changed=../../web/dashboard/build");
    if !dir.join("index.html").is_file() {
        panic!(
            "web/dashboard/build is missing — run: pnpm -C web/dashboard install && pnpm -C web/dashboard build"
        );
    }
    version();
    build_id();
}

/// `GROUND_BUILD` for `/v1/version` (S4): the commit the binary was built
/// from. From the environment (a build without `.git`, e.g. a Docker stage,
/// may pass it), else `git rev-parse --short=12 HEAD`, else `unknown`.
/// `version()` already reruns this script when HEAD moves.
fn build_id() {
    println!("cargo:rerun-if-env-changed=GROUND_BUILD");
    let build = std::env::var("GROUND_BUILD")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| git(&["rev-parse", "--short=12", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=GROUND_BUILD={}", build.trim());
}

/// `GROUND_VERSION` for `ground --version` (H0-14, #15): the release tag the
/// binary was built from. From the environment (the Dockerfile and
/// `deploy.sh` pass it), else `git describe` over `v*` tags (`0.1.0`, or
/// `0.1.0-5-gabc1234` past the tag), else the Cargo version.
fn version() {
    println!("cargo:rerun-if-env-changed=GROUND_VERSION");
    let from_env = std::env::var("GROUND_VERSION")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let version = from_env
        .or_else(git_describe)
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").unwrap());
    let version = version.trim();
    let version = version.strip_prefix('v').unwrap_or(version);
    println!("cargo:rustc-env=GROUND_VERSION={version}");
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (!s.is_empty()).then_some(s)
}

fn git_describe() -> Option<String> {
    // Rebuild when HEAD moves or a tag is added.
    for path in ["HEAD", "packed-refs", "refs/tags"] {
        if let Some(p) = git(&["rev-parse", "--path-format=absolute", "--git-path", path])
            && Path::new(&p).exists()
        {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"])
        && let Some(p) = git(&["rev-parse", "--path-format=absolute", "--git-path", &branch])
        && Path::new(&p).exists()
    {
        println!("cargo:rerun-if-changed={p}");
    }
    git(&["describe", "--tags", "--match", "v[0-9]*"])
}
