#!/usr/bin/env python3
"""Makes crates/base (karb-base), the small crate under everything, out of the kernel.

Run it in a clean tree on the head that is to be moved:

    python3 docs/handover/karb-base-move.py --check   only the guards
    python3 docs/handover/karb-base-move.py           the move, staged, not committed

F, 05:12 UTC: karb-base <- karb-tree <- core. It takes `Lang` (text.rs), the
schema check (validate.rs), `FieldErrors` and `sha256_hex`. `CommandError`
stays. The kernel keeps every path it had, so no caller changes. It stops,
changing nothing, if a moved piece is not as it knows it.
"""

import os
import re
import subprocess
import sys

CRATE = "crates/base"
CORE = "crates/core/src"
KNOWN_REACH = {"crate::text"}
DEPS = ["anyhow", "jsonschema", "schemars", "serde", "serde_json", "sha2"]


def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()


def write(p, s):
    with open(p, "w", encoding="utf-8") as f:
        f.write(s)


def run(*a):
    subprocess.run(a, check=True)


def stop(why):
    sys.exit(f"stopped, nothing changed: {why}")


def once(s, old, new, where):
    if s.count(old) != 1:
        stop(f"{where}: expected once: {old!r}")
    return s.replace(old, new)


def plan():
    """Every new file content, worked out before anything is touched."""
    if subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], capture_output=True, text=True).stdout:
        stop("the tree is not clean")
    if os.path.exists(CRATE):
        stop(f"{CRATE} is already there")
    for m in ["text", "validate"]:
        code = "\n".join(l for l in read(f"{CORE}/{m}.rs").split("\n") if not l.lstrip().startswith("//"))
        for reach in re.findall(r"\bcrate::[a-z_]+", code):
            if reach not in KNOWN_REACH:
                stop(f"{m}.rs reaches {reach}")
    out = {}

    errors = read(f"{CORE}/command_error.rs")
    start = errors.find("/// Validation failures keyed by JSON pointer")
    end = errors.find("#[derive(Debug, thiserror::Error)]\npub enum CommandError")
    if not 0 < start < end:
        stop("command_error.rs: FieldErrors does not stand before CommandError")
    out[f"{CRATE}/src/field_errors.rs"] = (
        "//! The field errors an invalid input carries.\n\nuse std::collections::BTreeMap;\n\n"
        + errors[start:end].rstrip() + "\n"
    )
    rest = errors[:start] + "pub use karb_base::field_errors::FieldErrors;\n\n" + errors[end:]
    out[f"{CORE}/command_error.rs"] = once(rest, "use std::collections::BTreeMap;\n\n", "", "command_error.rs")

    hex_fns = (
        "pub(crate) fn hex(bytes: &[u8]) -> String {\n"
        "    bytes.iter().map(|b| format!(\"{b:02x}\")).collect()\n"
        "}\n\n"
        "pub(crate) fn sha256_hex(bytes: &[u8]) -> String {\n"
        "    hex(&Sha256::digest(bytes))\n"
        "}\n"
    )
    hashed = once(read(f"{CORE}/hash.rs"), hex_fns, "pub(crate) use karb_base::hash::{hex, sha256_hex};\n", "hash.rs")
    hashed = once(hashed, "use sha2::{Digest, Sha256};\n", "", "hash.rs")
    # Its tests may still use the digest trait.
    if "Sha256" in hashed:
        hashed = once(hashed, "    use super::*;\n", "    use super::*;\n    use sha2::{Digest, Sha256};\n", "hash.rs tests")
    out[f"{CORE}/hash.rs"] = hashed
    out[f"{CRATE}/src/hash.rs"] = (
        "//! SHA-256 as lowercase hex, once. Stored hashes depend on this output.\n\n"
        "use sha2::{Digest, Sha256};\n\n" + hex_fns.replace("pub(crate)", "pub")
    )

    lib = read(f"{CORE}/lib.rs")
    lib = once(lib, "pub mod text;\n", "pub use karb_base::text;\n", "lib.rs")
    out[f"{CORE}/lib.rs"] = once(lib, "pub(crate) mod validate;\n", "pub(crate) use karb_base::validate;\n", "lib.rs")

    core = read("crates/core/Cargo.toml")
    lines = []
    for d in DEPS:
        m = re.search(rf"^{d}(\.workspace)? *=.*$", core, re.M)
        if not m:
            stop(f"crates/core/Cargo.toml does not name {d}")
        lines.append(m.group(0))
    out[f"{CRATE}/Cargo.toml"] = (
        "[package]\nname = \"karb-base\"\nedition.workspace = true\nlicense.workspace = true\n"
        "version.workspace = true\nauthors.workspace = true\n\n"
        "# Under everything: a language, a schema check, field errors, a hash. No sqlx, no karb-core.\n"
        "[dependencies]\n" + "\n".join(lines) + "\n\n[lints.rust]\nunsafe_code = \"forbid\"\n"
    )
    out["crates/core/Cargo.toml"] = once(core, "[dependencies]\n", "[dependencies]\nkarb-base = { path = \"../base\" }\n", "Cargo.toml")
    out[f"{CRATE}/src/lib.rs"] = (
        "//! What every layer shares, under the page tree and the kernel.\n\n"
        "pub mod field_errors;\npub mod hash;\npub mod text;\npub mod validate;\n"
    )
    out["Cargo.toml"] = once(read("Cargo.toml"), '"crates/look", ', '"crates/base", "crates/look", ', "Cargo.toml members")

    # The guards go on counting these files as the kernel's.
    debt = read("crates/core/tests/debt_guard.rs")
    debt = once(debt, "`crates/*` except `core`, and the\n/// module", "`crates/*` except `core` and `base`, and the\n/// module", "debt_guard")
    debt = once(debt, '        if name == "core" {\n            continue;', '        if name == "core" || name == "base" {\n            continue;', "debt_guard")
    debt = once(debt, '    crates.push(root().join("crates/core"));\n    let mut out', '    crates.push(root().join("crates/core"));\n    crates.push(root().join("crates/base"));\n    let mut out', "debt_guard")
    out["crates/core/tests/debt_guard.rs"] = debt

    leaves = read("crates/core/tests/leaves_map.rs")
    out["crates/core/tests/leaves_map.rs"] = once(
        leaves, 'const CRATES: [&str; 5] = ["server", "core", "look", "markdown", "theme"];',
        'const CRATES: [&str; 6] = ["server", "core", "base", "look", "markdown", "theme"];', "leaves_map")

    page = read("docs/architecture/LEAVES.md")
    look = re.search(r"^\| Stays: look, pure \|.*\n", page, re.M)
    if not look:
        stop("LEAVES.md has no row for look")
    page = page.replace(look.group(0), "| Stays: base, pure | `karb-base`, a library under the kernel; it left the kernel's row, not what we carry | 0 | – | – |\n" + look.group(0), 1)
    for f in ["`core/text.rs`", "`core/validate.rs`"]:
        hit = [s for s in (f + ", ", ", " + f) if s in page]
        if not hit:
            stop(f"LEAVES.md does not list {f}")
        page = page.replace(hit[0], "", 1)
    theme = re.search(r"^- \*\*Stays: theme, pure\*\*.*\n", page, re.M)
    if not theme:
        stop("LEAVES.md has no file list for theme")
    page = page.replace(theme.group(0), "- **Stays: base, pure** `base/field_errors.rs`, `base/hash.rs`, `base/lib.rs`, `base/text.rs`, `base/validate.rs`\n" + theme.group(0), 1)
    out["docs/architecture/LEAVES.md"] = page
    return out


def main():
    out = plan()
    if "--check" in sys.argv:
        print("the guards pass")
        return
    os.makedirs(f"{CRATE}/src")
    for m in ["text", "validate"]:
        run("git", "mv", f"{CORE}/{m}.rs", f"{CRATE}/src/{m}.rs")
        s = read(f"{CRATE}/src/{m}.rs")
        write(f"{CRATE}/src/{m}.rs", re.sub(r"\bpub\(crate\) ", "pub ", s))
    for p, s in out.items():
        write(p, s)
    run("cargo", "update", "--offline", "--workspace", "-q")
    run("cargo", "fmt", "--all")
    # The numbers the page holds follow the files; a rise would still be refused.
    subprocess.run(["scripts/boundary-check"], check=True, env={**os.environ, "UPDATE_LEAVES": "1"})
    run("git", "add", CRATE, "crates/core", "Cargo.toml", "Cargo.lock", "docs/architecture/LEAVES.md")
    print("moved and staged; now: clippy, the proofs, there-and-back")


if __name__ == "__main__":
    main()
