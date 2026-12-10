//! `karb-hub --version` is what `karb-ctl hub-upgrade` checks (#137).

use std::process::Command;

#[test]
fn version_flag_prints_the_build_version_without_a_config() {
    let out = Command::new(env!("CARGO_BIN_EXE_karb-hub"))
        .arg("--version")
        .output()
        .expect("run karb-hub");
    assert!(out.status.success(), "{out:?}");
    let line = String::from_utf8(out.stdout).expect("utf-8");
    let version = line
        .trim()
        .strip_prefix("karb-hub ")
        .expect("starts with the binary name");
    assert!(!version.is_empty() && !version.starts_with('v'), "{line}");
}
