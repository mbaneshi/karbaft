use std::path::Path;
use std::process::Command;

/// `GROUND_VERSION` for `ground-hub --version` (#137), so `ground-ctl
/// hub-upgrade` can check the binary it installs. The same rule as the
/// `ground` binary (crates/server/build.rs): from the environment (the
/// Dockerfile passes the release tag), else `git describe` over `v*` tags,
/// else the Cargo version; a leading `v` is dropped.
fn main() {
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
