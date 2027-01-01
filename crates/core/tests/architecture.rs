//! Architecture fitness functions (baseline §12, F20–F22; ADR 0024).
//!
//! These are ratchets: each one records today's state and fails when it gets
//! worse. Loosening a ratchet means editing this file, which shows up in the
//! pull request and, under `crates/core/`, needs the `core-change` label.

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

fn core_sources() -> Vec<PathBuf> {
    let mut out = Vec::new();
    files(&repo_root().join("crates/core/src"), "rs", &mut out);
    out.sort();
    out
}

/// F20: the kernel's size, in lines of Rust under `crates/core/src`: printed,
/// never a reason to fail (the founder, 2026-12-31). What follows is how the
/// number came to be while it was a limit; nobody writes a claim any more.
/// It was 24,177 lines on 2026-12-11. New capability belongs in a module;
/// raising this number is a decision, not a side effect. 24,550: atomic
/// changeset approval (audit delta 2026-12-13, item 1). Raised to 24,800 by
/// #211 (clinic booking, `core-change`): +256 lines for the Jalali calendar
/// moved into core so modules share it (the server's copies were removed),
/// `Command::VISITOR`, the `booking` page block, the `[appointments]` config,
/// `notify::owner_via` and the SDK re-exports of the outbox and Jalali
/// helpers; 24,786 with both.
/// Raised to 24,900 by #276 (owner setup link, `core-change`): the one-time
/// setup token in `core::auth` and migration 0023; 24,865 with #211 and #256.
/// Raised to 25,000 by #318 (`core-change`): `[[sms]] provider = "smsgate"`
/// (user, daily cap, cooldown) in `core::config`, where every provider's
/// config is parsed, and its parse test; 24,969 with it.
/// Raised to 25,650 by #192 (phone-code sign-in for dashboard users,
/// `core-change`): sign-in is kernel auth. `core::phone_signin` (the verified
/// `users.phone`, codes, the operator's password check, audit events) and
/// `core::otp` (the code primitives end users already had, moved out of
/// `end_user` so both share one tested implementation), `[auth]` in config
/// and migration 0024, and the data browser hiding `user_code.code_hash`;
/// 25,649 with them.
/// Raised to 25,800 by the module-sections change (`core-change`): a module
/// declares a page section (`ModuleBuilder::block`, `ModuleBlock`), its boot
/// checks and the process-wide block table that page validation and the
/// catalogue read. It is kernel because `Page::check` and the block catalogue
/// live here and are static; 25,820 with it and the engine wallet change (#408).
/// Raised to 25,870 by ADR 0027 (`core-change`): app mounts. `AppMount`, its
/// boot check beside the public prefixes, `ModuleRegistry::app_mounts` and
/// `[apps]` in config; 25,861 with them.
/// Raised again by the language layer (ADR 0028, `core-change`): the save rule
/// must know the language, so `Lang`, the `languages` settings group and the
/// record's language live where saving happens. Core was 26,050 lines with this
/// and the app-mounts change.
/// Raised to 26,650 by the translation store (slice 2a, `core-change`): the
/// `translation` table and commands, `Translation`, and the translatable
/// fields and merge in `site::translatable`, and the checks that a translation
/// fits the block it goes into; 26,618 with them. Translations are
/// kernel because pages and settings are, and deleting a record must delete
/// its translations in the same transaction.
/// Raised to 26,700 by the theme looks (`core-change`): `ThemeSettings.look`,
/// the one new owner choice (eleven ids, Persian names). It is kernel because
/// theme settings and their schema live here. Core is 26,660 lines with both.
/// Raised to 26,750 by slice 2b (`core-change`): the table of translatable
/// block text and list items in `site::translatable`, so that a page with any
/// built-in block can be published in a second language. Core is 26,7xx with it.
/// Raised to 26,850 by slice 2c (`core-change`): international numbers on phone
/// fields when a second language is on (`types::phone`, one flag read in the
/// entity save, `settings::foreign_phones_in`) and in the redactor, which must
/// mask them before any AI call. Core is 26,8xx lines with it.
/// Raised to 26,900 by slice 3 (`core-change`): a post as a translation
/// target (`translation` load, fields and checks; `site::translatable`).
/// Raised to 27,000 by two payment and SMS provider config sections
/// (`core-change`, #505 and #543): `Config` denies unknown keys, so a
/// provider's `[melli_payamak]` and `[zarinpal]` sections have to be declared
/// here even though the adapters live in `crates/providers`. Together they add
/// about 80 lines; core is about 26,975 with both.
/// Raised to 27,100 by `SmsProvider::send_code` and `[[sms]] template` for
/// Kavenegar one-time codes (`core-change`): about 80 lines with their tests.
/// Raised to 27,441 by the Definition vocabulary and record (UI primitives
/// stage 1, `core-change`, #670): about 340 lines (27,078 before, 27,419 after).
/// Raised to 27,838 by Node, one envelope for anything visible (UI primitives
/// stage 2a, `core-change`, #670): about 397 lines (27,436 before, 27,833 after).
/// Raised to 28,271 by Change, one list of operations on a page (UI primitives
/// stage 2b, `core-change`, #670): about 433 lines (27,833 before, 28,266 after).
/// Raised by exactly 34 to 27,134 by three type pairs (`core-change`, #661):
/// `TypePair::{Markazi, Estedad, LalezarVazirmatn}`, their stacks in
/// `theme::derive` with a test, and their Persian labels. Kernel because the
/// pairs are a theme choice and the derivation lives here.
/// Raised to 28,305 by Change, one list of operations on a page (UI primitives
/// stage 2b, `core-change`, #670): about 433 lines (27,867 before, 28,300 after).
/// Raised to 28,741 by jobs, durable background work (`core-change`, #628):
/// 436 lines (28,300 before, 28,736 after).
/// Raised to 29,017 by Scale as data, the design values of derivation v1 as
/// named steps (UI primitives stage 3a, `core-change`, #670): about 276 lines
/// (28,736 before, 29,012 after).
/// Raised to 29,641 by Scale opened, a site's own step values and style that
/// names steps (UI primitives stage 3b, `core-change`, #670): about 624 lines
/// (29,012 before, 29,636 after).
/// Raised to 30,131 by Binding, public sources a page block reads (UI primitives
/// stage 4a, `core-change`, #670): about 490 lines (29,636 before, 30,126 after).
/// Raised to 30,462 by Action, what a page block runs (UI primitives stage 4b,
/// `core-change`, #670): about 331 lines (30,126 before, 30,457 after).
/// Raised to 31,976 by proposals and the inbox (`core-change`, #685): 1,514
/// lines (30,457 before, 31,971 after); about 650 of them left the engine.
/// Lowered to 31,460 by the block catalogue leaving the kernel for
/// `crates/modules/blocks` (UI primitives stage 5a, `core-change`, #670): about
/// 516 lines fewer (31,971 before, 31,455 after).
/// Raised to 31,851 by layout on the page (UI primitives stage 5b-1,
/// `core-change`, #670): about 391 lines (31,455 before, 31,846 after).
/// Raised to 32,853 by run-once jobs, lanes and progress (`core-change`, #702):
/// 1,002 lines (31,846 before, 32,848 after).
/// After that each change added a claim file under `crates/core/line-budget/`,
/// until 2026-12-31.
const CORE_LINE_BUDGET: usize = 32_853;

/// The base plus every claim in `crates/core/line-budget/*.txt`: one line with
/// a signed line count in each; lines starting with `#` say why.
fn last_line_count() -> i64 {
    let mut claims = Vec::new();
    files(
        &repo_root().join("crates/core/line-budget"),
        "txt",
        &mut claims,
    );
    let count = |p: &PathBuf| -> i64 {
        let text = std::fs::read_to_string(p).unwrap();
        text.lines()
            .filter_map(|l| l.trim().parse::<i64>().ok())
            .sum()
    };
    CORE_LINE_BUDGET as i64 + claims.iter().map(count).sum::<i64>()
}

#[test]
fn f20_the_kernels_lines_are_printed() {
    use std::io::Write;
    let count = |p: &PathBuf| std::fs::read_to_string(p).unwrap().lines().count();
    let lines: usize = core_sources().iter().map(count).sum();
    let last = last_line_count();
    // Not `println!`: a green test's output is not shown.
    let _ = writeln!(
        std::io::stderr(),
        "kernel: {lines} lines under crates/core/src, {last} at the last count, {:+}",
        lines as i64 - last
    );
}

/// Words that name an industry. The kernel knows nothing about any one
/// industry (KERNEL.md), so none may appear in its Rust code.
const INDUSTRY_TERMS: &[&str] = &[
    "dental",
    "dentist",
    "clinic",
    "patient",
    "tooth",
    "doctor",
    "restaurant",
    "salon",
    "دندان",
    "کلینیک",
    "بیمار",
    "پزشک",
    "مطب",
];

/// Known occurrences, as (file under crates/core/src, term). The last two,
/// example wording in block descriptions, left with the block catalogue
/// (UI primitives stage 5a, #670). Never add one.
const KNOWN_INDUSTRY_TERMS: &[(&str, &str)] = &[];

#[test]
fn f21_no_industry_terms_in_core() {
    let root = repo_root().join("crates/core/src");
    let base = repo_root().join("crates/base/src");
    // What left the kernel for `karb-base` stays as free of trade names.
    let tree = repo_root().join("crates/tree/src");
    let mut sources = core_sources();
    files(&base, "rs", &mut sources);
    files(&tree, "rs", &mut sources);
    let mut found = Vec::new();
    for path in sources {
        let rel = path
            .strip_prefix(&root)
            .or_else(|_| path.strip_prefix(&base))
            .or_else(|_| path.strip_prefix(&tree))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&path).unwrap().to_lowercase();
        for term in INDUSTRY_TERMS {
            if text.contains(term) && !KNOWN_INDUSTRY_TERMS.contains(&(rel.as_str(), *term)) {
                found.push(format!("{rel}: {term}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "industry terms in the kernel (put them in a pack or module):\n{}",
        found.join("\n")
    );
}

/// Direct dependencies between module crates, as (module, depends on).
/// Modules talk through kernel commands and events (baseline K8); every edge
/// here is a recorded exception. `all` is the build list, not a module.
const ALLOWED_MODULE_EDGES: &[(&str, &str)] = &[
    // Test-only: fleet's tests boot a site with CRM enabled beside it (PR #206).
    // The fleet crate itself does not use CRM code.
    ("fleet", "crm"),
    // The roadmap builder needs a licence's items; the engine takes plain structs,
    // so a second source is a new adapter, not a change here. No kernel route exists
    // for a page loader to read another module's data (plan Task 0, step 2).
    ("journeys", "licenses"),
    // A follow-up to a lead goes out through the CRM's one sending door, on the
    // caller's transaction, so do-not-contact, the opt-out line, quiet hours and
    // the daily cap hold for it too (#970). A command call would run in a
    // transaction of its own and could not be queued together with the lead's row.
    ("leads", "crm"),
    // The word that a booking is confirmed goes out through the same door, on the
    // transaction that confirms it, for the same reasons (#1086).
    ("appointments", "crm"),
    // A conversation's sends go through the CRM's one door (direct::send_sms /
    // send_bale) on the caller's transaction, so consent, the opt-out line and the
    // daily cap stay one rule.
    ("channels", "crm"),
];

/// Edges that carry no row to the public site, so `reads` would be untrue and
/// would take the module's own pages down while the other one is locked.
const SHOWS_NOTHING_OF: &[(&str, &str)] = &[
    // Booking only queues its confirmation through the CRM's sending door.
    ("appointments", "crm"),
];

/// The names a `[section]` of a Cargo.toml lists (the text before `=` on each line
/// until the next `[`): enough for a manifest that writes one dependency per line.
fn dependency_keys(manifest: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut keys = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == format!("[{section}]");
        } else if inside
            && !line.starts_with('#')
            && let Some((key, _)) = line.split_once('=')
        {
            keys.push(key.trim().to_owned());
        }
    }
    keys
}

/// The kernel names the theme library nowhere. It still lies under the kernel,
/// through `karb-tree`, where no count sees its names; so this holds that the
/// kernel does not depend on it itself.
#[test]
fn the_kernel_does_not_depend_on_the_theme() {
    let path = repo_root().join("crates/core/Cargo.toml");
    let manifest = std::fs::read_to_string(path).unwrap();
    let keys = dependency_keys(&manifest, "dependencies");
    assert!(keys.iter().any(|k| k == "karb-tree"), "nothing was read");
    assert!(
        !keys.iter().any(|k| k == "karb-theme"),
        "karb-theme is a dependency of karb-core again: who needs its types \
         takes them from karb_theme"
    );
}

#[test]
fn f22_module_dependencies_are_allow_listed() {
    let modules = repo_root().join("crates/modules");
    let mut unexpected = Vec::new();
    let modules = std::fs::read_dir(&modules).unwrap();
    let modules = modules.map(|entry| entry.unwrap().path());
    // A shared program depends on no module at all.
    for dir in modules.chain(shared_programs(&repo_root())) {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let manifest = dir.join("Cargo.toml");
        if name == "all" || !manifest.exists() {
            continue;
        }
        let cargo = std::fs::read_to_string(&manifest).unwrap();
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for dep in dependency_keys(&cargo, section) {
                let Some(target) = dep.strip_prefix("karb-module-") else {
                    continue;
                };
                if target != name && !ALLOWED_MODULE_EDGES.contains(&(name.as_str(), target)) {
                    unexpected.push(format!("{name} -> {target} ({section})"));
                }
            }
        }
    }
    assert!(
        unexpected.is_empty(),
        "module-to-module dependencies outside the allow-list (use kernel \
         commands/events, or record the edge in ALLOWED_MODULE_EDGES with a reason):\n{}",
        unexpected.join("\n")
    );
}

/// The crates that are neither a module nor a shared program, each with its own
/// place. A new crate is in one of the two lists, so that the guards which
/// read the modules read it from its first day.
const OTHER_CRATES: [&str; 24] = [
    "crates/languages",
    "crates/agent",
    "crates/base",
    "crates/contract",
    "crates/core",
    "crates/countries",
    "crates/daftar",
    "crates/docs",
    "crates/engine",
    "crates/fleet-net",
    "crates/fleet-proto",
    "crates/hub",
    "crates/look",
    "crates/media",
    "crates/modules",
    "crates/packs",
    "crates/plans",
    "crates/providers",
    "crates/server",
    "crates/sheet",
    "crates/site",
    "crates/tree",
    "crates/views",
    "crates/words",
];

#[test]
fn a_new_crate_is_held_from_its_first_day() {
    let mut unknown = Vec::new();
    for entry in std::fs::read_dir(repo_root().join("crates")).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if !OTHER_CRATES.contains(&format!("crates/{name}").as_str())
            && !SHARED_PROGRAMS.contains(&name.as_str())
        {
            unknown.push(name);
        }
    }
    assert!(
        unknown.is_empty(),
        "crates in no list: {unknown:?}. A shared program or a library that left the server goes \
         into crates/core/tests/support/shared_programs.rs, so its queries are counted"
    );
}

/// Whether a module's source puts something on the public site.
fn shows_on_the_site(text: &str) -> bool {
    text.contains(".address(") || text.contains("m.block(")
}

/// The words above bite: a planted page and a planted block are seen.
#[test]
fn a_page_and_a_block_are_seen_as_public() {
    assert!(shows_on_the_site("    m.address(PublicPage {"));
    assert!(shows_on_the_site("    m.block(ModuleBlock {"));
    assert!(!shows_on_the_site("    m.command(Convert);"));
}

/// The types `source` makes addresses that hold a `Db`.
fn addresses_with_a_db(source: &str) -> Vec<&str> {
    let holds = |name: &&str| {
        let declared = source.split(&format!("struct {name}")).nth(1);
        // Up to the end of the declaration: `;` or the closing brace.
        let body = declared.and_then(|d| d.split([';', '}']).next());
        let mut words = body
            .unwrap_or("")
            .split(|c: char| !c.is_alphanumeric() && c != '_');
        words.any(|w| w == "Db")
    };
    addresses_in(source).filter(holds).collect()
}

fn addresses_in(source: &str) -> impl Iterator<Item = &str> {
    let after = source.split("impl Address for ").skip(1);
    after.filter_map(|rest| rest.split([' ', '{', '<']).next())
}

/// An address reads through its request and writes through a command: a type
/// that is one holds no `Db`. Type and `impl` share a file, so it is seen.
#[test]
fn a_type_that_is_an_address_holds_no_db() {
    let planted = "struct Keeps { db: Db }\nimpl Address for Keeps {}\n\
                   struct Tuple(Db);\nimpl Address for Tuple {}\n\
                   struct Plain;\nimpl Address for Plain {}\n";
    assert_eq!(addresses_with_a_db(planted), ["Keeps", "Tuple"]);
    let mut sources = Vec::new();
    files(&repo_root().join("crates/modules"), "rs", &mut sources);
    for program in shared_programs(&repo_root()) {
        files(&program, "rs", &mut sources);
    }
    let mut seen = 0;
    for file in sources {
        let text = std::fs::read_to_string(&file).unwrap();
        for name in addresses_in(&text) {
            let here = text.contains(&format!("struct {name}"));
            assert!(here, "{}: declare {name} beside its impl", file.display());
            seen += 1;
        }
        let holds = addresses_with_a_db(&text);
        assert!(holds.is_empty(), "{}: {holds:?} holds a Db", file.display());
    }
    assert!(seen >= 2, "no address seen: the words above went blind");
}

/// A module with public pages that is built on another one's crate may show its
/// rows, and says so in `module.toml`: that line is what keeps them off the public site while
/// the other module is locked. It sees Cargo dependencies only: raw SQL into
/// another module's tables declares nothing and is not caught here.
#[test]
fn a_module_that_uses_another_declares_what_it_reads() {
    let modules = repo_root().join("crates/modules");
    for entry in std::fs::read_dir(&modules).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(manifest) = std::fs::read_to_string(dir.join("module.toml")) else {
            continue;
        };
        // Only a module with something on the public site can show them.
        let mut sources = Vec::new();
        files(&dir.join("src"), "rs", &mut sources);
        let public = sources.iter().any(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            shows_on_the_site(&text)
        });
        if !public {
            continue;
        }
        let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        let deps = cargo.split("[dev-dependencies]").next().unwrap();
        for name in deps.lines().filter_map(|l| l.strip_prefix("karb-module-")) {
            let name = name.split([' ', '=', '.']).next().unwrap();
            let module = dir.file_name().unwrap().to_string_lossy();
            if SHOWS_NOTHING_OF.contains(&(module.as_ref(), name)) {
                continue;
            }
            let declared = manifest
                .lines()
                .any(|l| l.starts_with("reads") && l.contains(&format!("\"{name}\"")));
            assert!(declared, "{}: reads = [\"{name}\"]", dir.display());
        }
    }
}

/// A file the program embeds from outside `crates/` must be copied by
/// `deploy/Dockerfile`, or the release image does not build. Nothing else says
/// so before a tag (v0.18.9 and v0.18.28 are tags without an image). Code
/// after a file's first `#[cfg(test)]` is not part of the image.
#[test]
fn the_release_image_copies_every_embedded_file() {
    let root = repo_root().canonicalize().unwrap();
    let dockerfile = std::fs::read_to_string(root.join("deploy/Dockerfile")).unwrap();
    let copied: Vec<PathBuf> = dockerfile
        .lines()
        .filter_map(|l| l.strip_prefix("COPY "))
        .filter(|l| !l.starts_with("--"))
        .flat_map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words[..words.len() - 1].to_vec()
        })
        .map(|p| root.join(p))
        .collect();
    let mut sources = Vec::new();
    files(&root.join("crates"), "rs", &mut sources);
    let (mut seen, mut missing) = (0, Vec::new());
    for source in sources {
        if source.components().any(|c| c.as_os_str() == "tests") {
            continue;
        }
        let text = std::fs::read_to_string(&source).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for call in ["include_str!(", "include_bytes!("] {
            for rest in code.split(call).skip(1) {
                let Some(path) = rest.trim_start().strip_prefix('"') else {
                    continue;
                };
                let path = &path[..path.find('"').unwrap()];
                let Ok(file) = source.parent().unwrap().join(path).canonicalize() else {
                    continue;
                };
                if file.starts_with(root.join("crates")) {
                    continue;
                }
                seen += 1;
                if !copied.iter().any(|c| file.starts_with(c)) {
                    let name = file.strip_prefix(&root).unwrap().display().to_string();
                    missing.push(format!("{name} (embedded by {})", source.display()));
                }
            }
        }
    }
    assert!(seen > 5, "the scan found only {seen} embedded files");
    assert!(
        missing.is_empty(),
        "deploy/Dockerfile has no COPY line for: {missing:#?}"
    );
}

/// The page builder (`site/`, `view.rs` and the `karb-theme` crate under the
/// kernel) is large, and every new look lands in it. Kernel code outside
/// `site/` and `view.rs` should not know it: the page builder registers what it offers, and the rest
/// asks the registrations. This counts the lines outside that name it (a path
/// that starts `crate::site`, `karb_theme`, `karb_tree` or `crate::view`,
/// not a comment).
/// Each file's number may only fall; a file not listed may have none. When a
/// tie is turned round, lower its number here (the test says so).
const PAGE_BUILDER_TIES: &[(&str, usize, &str)] = &[
    (
        "module/mod.rs",
        5,
        "the builder's block and source types are sdk names; the seven boot calls would only move behind a hook the page builder installs, and the kernel would still run the page builder's checks",
    ),
    (
        "module/registry.rs",
        6,
        "the same ties as module/mod.rs: the registry's side of them",
    ),
    (
        "sdk.rs",
        5,
        "re-exports of the block and source types: sdk paths stay as they are",
    ),
    (
        "lib.rs",
        3,
        "re-exports of karb-tree (definition, stored shapes, views): kernel paths stay as they are",
    ),
];

#[test]
fn the_page_builder_is_named_only_where_listed() {
    let root = repo_root().join("crates/core/src");
    let mut problems = Vec::new();
    let mut seen: Vec<(String, usize)> = Vec::new();
    for file in core_sources() {
        let rel = file
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with("site/") || rel == "view.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let n = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .map(|l| {
                ["crate::site", "karb_theme", "karb_tree", "crate::view"]
                    .iter()
                    .map(|p| {
                        l.match_indices(p)
                            .filter(|(at, _)| {
                                !l[at + p.len()..]
                                    .chars()
                                    .next()
                                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                            })
                            .count()
                    })
                    .sum::<usize>()
            })
            .sum::<usize>();
        if n > 0 {
            seen.push((rel, n));
        }
    }
    for (rel, n) in &seen {
        match PAGE_BUILDER_TIES.iter().find(|(f, _, _)| f == rel) {
            None => problems.push(format!(
                "{rel} names the page builder {n} times and is not listed: register what it \
                 needs through a door the page builder fills, instead of naming it"
            )),
            Some((_, max, _)) if n > max => problems.push(format!(
                "{rel} names the page builder {n} times, {max} listed: it may only fall"
            )),
            Some((_, max, _)) if n < max => problems.push(format!(
                "{rel} names the page builder {n} times, {max} listed: lower its number in \
                 PAGE_BUILDER_TIES"
            )),
            Some(_) => {}
        }
    }
    for (f, _, _) in PAGE_BUILDER_TIES {
        if !seen.iter().any(|(rel, _)| rel == f) {
            problems.push(format!(
                "{f} no longer names the page builder: delete its line"
            ));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The kernel's areas (a top-level file or folder of `crates/core/src`) need
/// each other in circles: area A uses B, B uses C, C uses A. Lines in such a
/// circle cannot be understood, tested or moved one area at a time. This reads
/// the references in code (`crate::x`, `super::` from a top-level file, and
/// the names `lib.rs` re-exports), leaves out comments and a `#[cfg(test)]`
/// module at the end of a file, and adds up the lines of every area that lies
/// in a circle. The number may only fall; when it does, lower it here. An
/// approximation: no macro is expanded. A string that continues over a line end
/// with a backslash is one string: the first version read it as two and missed
/// 16 edges. 37,534 on bundle 4 before the moves of this branch, 30,765 after.
/// What is left is four knots that each mean something, not a tangle:
/// 1. `entitlement`, `module`, `site`, `view`: a feature is sold by the price
///    list, switched by the module registry, and shown by the page builder and
///    the dashboard views; `module/` registers page-builder things (the ties
///    above) and `SiteModule` is itself a module.
/// 2. `document`, `entity`, `settings`: a document version is kept beside its
///    owner's row and a revert writes through the owner's save path, so each
///    owner calls document and document calls each owner.
/// 3. `payment`, `plans`: a verified purchase is granted inside the transaction
///    that marks the payment paid; one transaction does not cross a package.
/// 4. `auth`, `bot_link`, `ctx`, `eventlog`: signing in, ending chat links and
///    appending the event happen in one user transaction; `ctx` holds the actor.
///
/// 9,523 to 9,679 by records nobody can read: knowing one, deleting it and
/// letting a person write it anew belong to the one place that saves a record
/// (`entity/mod.rs`, knot 2). No new area came into a circle.
///
/// (for: F)
const LINES_IN_A_CIRCLE: usize = 9_694;

#[path = "support/code_only.rs"]
mod code_only_support;
#[path = "support/shared_programs.rs"]
mod programs;
use programs::{SHARED_PROGRAMS, shared_programs};

/// The source as code: comments, strings and every `#[cfg(test)]` item gone.
fn code_only(src: &str) -> String {
    code_only_support::code_only(src, false)
}

fn lines_in_a_circle() -> (usize, usize) {
    use std::collections::{BTreeMap, BTreeSet};
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let word = |s: &str| -> String { s.chars().take_while(|c| ident(*c)).collect() };
    let root = repo_root().join("crates/core/src");
    let mut lines: BTreeMap<String, usize> = BTreeMap::new();
    let mut files: Vec<(Vec<String>, String)> = Vec::new();
    for file in core_sources() {
        let rel = file
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let parts: Vec<String> = rel.split('/').map(str::to_owned).collect();
        let area = parts[0].trim_end_matches(".rs").to_owned();
        let text = std::fs::read_to_string(&file).unwrap();
        *lines.entry(area).or_default() += text.matches('\n').count();
        files.push((parts, text));
    }
    let mut lib = String::new();
    let mut refs: Vec<(String, String, String)> = Vec::new();
    // The first word of each comma-separated part of a `{ a, b::c, d as e }` list.
    let names = |body: &str| -> Vec<String> {
        let (mut depth, mut part, mut out) = (0i32, String::new(), Vec::new());
        for ch in body.chars().chain([',']) {
            depth += i32::from(ch == '{') - i32::from(ch == '}');
            if ch == ',' && depth == 0 {
                out.push(std::mem::take(&mut part));
            } else {
                part.push(ch);
            }
        }
        out.iter()
            .map(|x| word(x.trim_start()))
            .filter(|w| !w.is_empty())
            .collect()
    };
    for (parts, text) in &files {
        let area = parts[0].trim_end_matches(".rs").to_owned();
        let t = code_only(text);
        if area == "lib" {
            lib = t;
            continue;
        }
        let file = parts.join("/");
        let up = if parts.len() == 1 || (parts.len() == 2 && parts[1] == "mod.rs") {
            "super::"
        } else if parts.len() == 2 {
            "super::super::"
        } else {
            ""
        };
        // Where a path starts: after `crate::`, or after `super::` (not as part of a longer path).
        let mut starts: Vec<usize> = Vec::new();
        for (i, _) in t.match_indices("crate::") {
            if t[..i].chars().next_back().is_none_or(|c| !ident(c)) {
                starts.push(i + "crate::".len());
            }
        }
        if !up.is_empty() {
            for (i, _) in t.match_indices(up) {
                if t[..i]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !(ident(c) || c == ':'))
                {
                    starts.push(i + up.len());
                }
            }
        }
        for end in starts {
            let at = format!("{file}:{}", t[..end].matches('\n').count() + 1);
            let rest = &t[end..];
            if rest.starts_with('{') {
                let (mut i, mut d) = (1usize, 1i32);
                let bytes = rest.as_bytes();
                while d != 0 && i < rest.len() {
                    d += i32::from(bytes[i] == b'{') - i32::from(bytes[i] == b'}');
                    i += 1;
                }
                for n in names(&rest[1..i - 1]) {
                    refs.push((area.clone(), n, at.clone()));
                }
            } else {
                let n = word(rest);
                if !n.is_empty() {
                    refs.push((area.clone(), n, at));
                }
            }
        }
    }
    // What lib.rs re-exports: `pub use area::{a, b};` names `a` and `b` as that area's.
    let mut reexported: BTreeMap<String, String> = BTreeMap::new();
    for key in ["pub use ", "pub(crate) use "] {
        for (i, _) in lib.match_indices(key) {
            let stmt = &lib[i + key.len()..];
            let stmt = &stmt[..stmt.find(';').unwrap_or(stmt.len())];
            let stmt = stmt
                .strip_prefix("crate::")
                .or_else(|| stmt.strip_prefix("self::"))
                .unwrap_or(stmt);
            let area = word(stmt);
            let Some(rest) = stmt[area.len()..].strip_prefix("::") else {
                continue;
            };
            for n in rest.split(|c: char| !ident(c)).filter(|n| !n.is_empty()) {
                reexported
                    .entry(n.to_owned())
                    .or_insert_with(|| area.clone());
            }
        }
    }
    lines.remove("lib");
    let mut edges: BTreeSet<(String, String)> = BTreeSet::new();
    for (a, n, _) in refs {
        let n = if lines.contains_key(&n) {
            Some(n)
        } else {
            reexported.get(&n).cloned()
        };
        if let Some(n) = n
            && lines.contains_key(&n)
            && n != a
            && n != "lib"
            && lines.contains_key(&a)
        {
            edges.insert((a, n));
        }
    }
    // An area is in a circle when it can reach another area that can reach it.
    let reach = |from: &str, forward: bool| -> BTreeSet<String> {
        let mut seen: BTreeSet<String> = BTreeSet::from([from.to_owned()]);
        let mut stack = vec![from.to_owned()];
        while let Some(x) = stack.pop() {
            for (a, b) in &edges {
                let (from_, to) = if forward { (a, b) } else { (b, a) };
                if *from_ == x && seen.insert(to.clone()) {
                    stack.push(to.clone());
                }
            }
        }
        seen
    };
    let mut left: BTreeSet<String> = lines.keys().cloned().collect();
    let mut in_circle = 0;
    while let Some(m) = left.iter().next().cloned() {
        let circle: BTreeSet<String> = reach(&m, true)
            .intersection(&reach(&m, false))
            .cloned()
            .collect();
        for c in &circle {
            left.remove(c);
        }
        if circle.len() > 1 {
            in_circle += circle.iter().map(|c| lines[c]).sum::<usize>();
        }
    }
    (in_circle, lines.values().sum())
}

#[test]
fn the_kernel_circle_may_only_shrink() {
    let (now, total) = lines_in_a_circle();
    assert!(
        now <= LINES_IN_A_CIRCLE,
        "{now} of {total} kernel lines lie in a circle of areas that need each other, \
         {LINES_IN_A_CIRCLE} listed: a new reference closed a circle. Move the type or \
         function to the area that owns it instead of reaching back"
    );
    assert!(
        now >= LINES_IN_A_CIRCLE,
        "{now} of {total} kernel lines lie in a circle, {LINES_IN_A_CIRCLE} listed: lower \
         LINES_IN_A_CIRCLE"
    );
}

/// `ModuleRegistry::read` needs a module's record types, so three of the
/// registry's fields are open to the crate. Only that function reads them.
#[test]
fn only_the_public_read_opens_the_registry() {
    let mut found = Vec::new();
    for file in core_sources() {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        if file.ends_with("module/registry.rs") {
            continue;
        }
        let code = std::fs::read_to_string(&file).unwrap();
        let reads = code.matches("inner.modules").count() + code.matches("ModuleInfo").count();
        found.extend(std::iter::repeat_n(name, reads));
    }
    assert_eq!(found, ["record_hook_calls.rs"]);
}

/// A module does not open the network: what it asks of it is a trait, and the
/// host hands over the one that carries it out (a crate in `crates/providers`).
#[test]
fn no_module_opens_the_network() {
    const CRATES: [&str; 3] = ["reqwest", "hyper", "ureq"];
    const CALLS: [&str; 4] = ["TcpStream", "TcpListener", "UdpSocket", "lookup_host"];
    let mut found = Vec::new();
    for entry in std::fs::read_dir(repo_root().join("crates/modules")).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(cargo) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let deps = cargo.split("[dev-dependencies]").next().unwrap();
        for name in CRATES {
            if deps.lines().any(|l| l.starts_with(&format!("{name} "))) {
                found.push(format!("{}: depends on {name}", dir.display()));
            }
        }
        let mut sources = Vec::new();
        files(&dir.join("src"), "rs", &mut sources);
        for source in sources {
            let text = std::fs::read_to_string(&source).unwrap();
            let code = text.split("#[cfg(test)]").next().unwrap();
            for call in CALLS {
                if code.contains(call) {
                    found.push(format!("{}: {call}", source.display()));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// `Request::screen` and `screens` answer any module's dashboard read with the
/// person's rights, past the list of what a module asks. Only `karb-views`
/// calls them. The builder of a read has a `screen` too, and only its shape
/// passes: see [`builds_a_read`].
#[test]
fn only_karb_views_calls_the_screen_doors() {
    let root = repo_root().join("crates");
    let mut sources = Vec::new();
    files(&root, "rs", &mut sources);
    assert!(sources.len() > 100, "no sources were read");
    let mut calls = Vec::new();
    for file in sources {
        // From `crates/` on: the root itself is written through `core`.
        let path = file.strip_prefix(&root).unwrap();
        let path = path.to_string_lossy().replace('\\', "/");
        let outside =
            path.contains("/src/") && !path.starts_with("views/") && !path.starts_with("core/");
        if !outside {
            continue;
        }
        let code = std::fs::read_to_string(&file).unwrap();
        // The registry's list asks for nobody; the host goes over it at start.
        let code = code.replace("screen_reads().screens()", "screen_reads()");
        let door = code
            .split(".screen(")
            .skip(1)
            .any(|rest| !builds_a_read(rest));
        let named = [".screens(", "::screen(", "::screens(", "Request::screen"];
        if door || named.iter().any(|n| code.contains(n)) {
            calls.push(path);
        }
    }
    assert!(
        calls.is_empty(),
        "only karb-views may call these: {calls:?}"
    );
}

/// Whether what follows `.screen(` is the builder's: a text, then a text or a
/// constant in capitals, and no more. Every other shape is the request's door.
fn builds_a_read(rest: &str) -> bool {
    fn text(s: &str) -> Option<&str> {
        let mut chars = s.trim_start().strip_prefix('"')?.char_indices();
        let body = chars.as_str();
        while let Some((at, c)) = chars.next() {
            match c {
                '\\' => drop(chars.next()),
                '"' => return Some(&body[at + 1..]),
                _ => {}
            }
        }
        None
    }
    fn constant(s: &str) -> Option<&str> {
        let s = s.trim_start();
        let capital = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
        let end = s.find(|c| !capital(c))?;
        (end > 0).then(|| &s[end..])
    }
    let second = text(rest)
        .and_then(|r| r.trim_start().strip_prefix(','))
        .and_then(|r| text(r).or_else(|| constant(r)));
    second.is_some_and(|r| {
        let r = r.trim_start();
        r.strip_prefix(',')
            .unwrap_or(r)
            .trim_start()
            .starts_with(')')
    })
}
