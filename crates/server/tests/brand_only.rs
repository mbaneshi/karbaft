//! Our name lives in `brand/`. Anything the program ships says `{brand}` or
//! reads `brand.*`; a mention anywhere else fails here, so a partner's site
//! never shows our name. What stays is named below with its reason; what is
//! still to do is listed with file and line.

use std::path::{Path, PathBuf};

const WORDS: [&str; 5] = ["karbaft", "کاربافت", "کارباف", "كاربافت", "mbaneshi"];

/// What goes into the program, from the repository's root.
const SHIPPED: [&str; 6] = [
    "crates",
    "themes",
    "packs",
    "web/dashboard/src",
    "web/dashboard/static",
    "docs/releases",
];

/// Whole files that may name us.
const PATHS: [&str; 3] = [
    // The built-in brand's own reader and its app manifest, which a site with
    // another brand is never sent.
    "crates/server/src/brand.rs",
    "web/dashboard/static/manifest.webmanifest",
    // How to write a release note: not shown to anyone.
    "docs/releases/README.md",
];

/// Single mentions that stay: the file (or folder) and what the line holds.
const LINES: [(&str, &str); 4] = [
    // An applied migration cannot be edited; this is a comment.
    ("crates/core/migrations/0011_wallet.sql", "-- "),
    // Our server's address and command, in notes only our own sites show.
    ("docs/releases/", "karbaft.ir"),
    ("docs/releases/", "karbaft-ops"),
    // The built-in brand's own file, read by the packs as `brand.rs` reads it.
    // Stays until the server hands it in (batch 4), then this row goes.
    (
        "crates/packs/src/lib.rs",
        "include_str!(\"../../../brand/karbaft/brand.toml\")",
    ),
];

/// TO DO, the second step: the control room still carries our name. A partner
/// who runs their own clients needs it under their brand. Each entry is a
/// file, the line it was on when written, and what that line holds. Take an
/// entry out when its line is done; a new mention fails the test.
const TODO: [(&str, u32, &str); 22] = [
    (
        "crates/modules/fleet/src/tests.rs",
        53,
        "\"karbaft\", \"houshkar\"",
    ),
    (
        "crates/modules/fleet/src/lib.rs",
        40,
        "\"x-labels\" = [\"کاربافت\"",
    ),
    ("crates/modules/fleet/src/lib.rs", 43, "Karbaft,"),
    (
        "crates/modules/fleet/src/lib.rs",
        142,
        "\"x-label\" = \"نام سایت\"",
    ),
    ("crates/server/src/fleet/settings.rs", 26, "PROVISION_ZONE"),
    (
        "crates/server/src/fleet/settings.rs",
        74,
        "a lower-case domain such as karbaft.ir",
    ),
    (
        "web/dashboard/src/routes/fleet/requests/form.ts",
        124,
        "export const RESERVED",
    ),
    (
        "web/dashboard/src/routes/fleet/+page.svelte",
        40,
        "d.brand ?? 'karbaft'",
    ),
    (
        "web/dashboard/src/routes/fleet/+page.svelte",
        52,
        "The brand starts as karbaft",
    ),
    (
        "web/dashboard/src/routes/fleet/+page.svelte",
        57,
        "brand: 'karbaft', domain",
    ),
    ("web/dashboard/src/lib/messages/shell.ts", 25, "control: '"),
    (
        "web/dashboard/src/lib/messages/en/shell.ts",
        17,
        "control: '",
    ),
    ("web/dashboard/src/lib/messages/guides.ts", 63, "'/control'"),
    (
        "web/dashboard/src/lib/messages/en/guides.ts",
        48,
        "'/control'",
    ),
    ("web/dashboard/src/lib/messages/fleet.ts", 40, "brands: {"),
    (
        "web/dashboard/src/lib/messages/en/fleet.ts",
        36,
        "brands: {",
    ),
    // The dashboard's Portuguese of the same control-room lines; they go together with the English.
    (
        "web/dashboard/src/lib/messages/pt/shell.ts",
        17,
        "control: '",
    ),
    (
        "web/dashboard/src/lib/messages/pt/guides.ts",
        56,
        "'/control'",
    ),
    (
        "web/dashboard/src/lib/messages/pt/server-names.json",
        389,
        "<نام>.karbaft.ir",
    ),
    (
        "web/dashboard/src/lib/messages/pt/server-names.json",
        1342,
        "\"کاربافت\": \"Karbaft\"",
    ),
    // The dashboard's English of two control-room lines above; they go together.
    (
        "web/dashboard/src/lib/messages/en/server-names.json",
        388,
        "<نام>.karbaft.ir",
    ),
    (
        "web/dashboard/src/lib/messages/en/server-names.json",
        1340,
        "\"کاربافت\": \"Karbaft\"",
    ),
];

// TO DO too, outside this scan, in `deploy/`: what an operator reads there
// names karbaft. None of it is changed yet.
// - deploy/karbaft-ops: its own name; the `karbaft-ops:` messages at lines
//   104, 137, 218, 245, 306, 307, 502, 590, 596, 597 and 601; the default
//   site `karbaft` at line 76.
// - deploy/karb-job-runner:41: `karbaft` among the reserved site names.
// - deploy/README.md and deploy/SUDOERS-PROPOSAL.md: instructions that use
//   these names.

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let (path, name) = (entry.path(), entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if !["tests", "node_modules", "target", "build"].contains(&name.to_str().unwrap()) {
                files(&path, out);
            }
        } else if !name.to_string_lossy().contains(".test.") {
            out.push(path);
        }
    }
}

#[test]
fn only_the_brand_folder_names_us() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = vec![];
    for dir in SHIPPED {
        files(&root.join(dir), &mut all);
    }
    assert!(all.len() > 500, "the scan found only {} files", all.len());
    let mut found = vec![];
    let mut done = [true; TODO.len()];
    for file in all {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue; // pictures and fonts
        };
        let path = file
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if PATHS.iter().any(|p| path.starts_with(p)) {
            continue;
        }
        for (number, line) in text.lines().enumerate() {
            let mut rest = line.to_lowercase();
            for (at, holds) in LINES {
                if path.starts_with(at) && line.contains(holds) {
                    // In a release note only the address itself is allowed.
                    rest = if at == "docs/releases/" {
                        rest.replace(holds, "")
                    } else {
                        String::new()
                    };
                }
            }
            if WORDS.iter().any(|w| rest.contains(w)) {
                if let Some(i) = TODO
                    .iter()
                    .position(|(at, _, holds)| path == *at && line.contains(holds))
                {
                    done[i] = false;
                    continue;
                }
                found.push(format!("{path}:{}: {}", number + 1, line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "shipped text names our brand; write {{brand}} or read brand.*:\n{}",
        found.join("\n")
    );
    let gone: Vec<_> = TODO.iter().zip(done).filter(|(_, d)| *d).collect();
    assert!(gone.is_empty(), "done: take these out of TODO: {gone:?}");
}
