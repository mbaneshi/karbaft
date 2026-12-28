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

/// F20: the kernel's size budget, in lines of Rust under `crates/core/src`.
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
/// From here on this constant does not move. A pull request that changes the
/// kernel's size adds one claim file under `crates/core/line-budget/` instead
/// (see the README there), so two lanes never edit the same line.
const CORE_LINE_BUDGET: usize = 32_853;

/// The base limit plus every claim in `crates/core/line-budget/*.txt`. A claim
/// is one line holding a signed line count; lines starting with `#` say why.
fn core_line_limit() -> usize {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("line-budget");
    let mut limit = CORE_LINE_BUDGET as i64;
    for entry in std::fs::read_dir(&dir).expect("crates/core/line-budget exists") {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("txt") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let counts: Vec<i64> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| {
                l.parse()
                    .unwrap_or_else(|_| panic!("{}: `{l}` is not a line count", path.display()))
            })
            .collect();
        assert_eq!(
            counts.len(),
            1,
            "{}: a claim holds exactly one line count",
            path.display()
        );
        limit += counts[0];
    }
    usize::try_from(limit).expect("the limit is positive")
}

#[test]
fn f20_core_stays_within_its_line_budget() {
    let limit = core_line_limit();
    let lines: usize = core_sources()
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap().lines().count())
        .sum();
    assert!(
        lines <= limit,
        "crates/core/src has {lines} lines, over the limit of {limit}. \
         Move the new capability into a module, or add a claim file under \
         crates/core/line-budget/ in a PR labelled `core-change` that says why it \
         is kernel (KERNEL.md)."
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
    let mut found = Vec::new();
    for path in core_sources() {
        let rel = path
            .strip_prefix(&root)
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

#[test]
fn f22_module_dependencies_are_allow_listed() {
    let modules = repo_root().join("crates/modules");
    let mut unexpected = Vec::new();
    for entry in std::fs::read_dir(&modules).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let manifest = dir.join("Cargo.toml");
        if name == "all" || !manifest.exists() {
            continue;
        }
        let cargo: toml::Value =
            toml::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = cargo.get(section).and_then(|d| d.as_table()) else {
                continue;
            };
            for dep in deps.keys() {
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
            text.contains(".public_page(") || text.contains("m.block(")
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

/// The page builder (`site/`, `theme/` and `view.rs`) is about a quarter of the
/// kernel, and every new look lands in it. Kernel code outside those three
/// should not know it: the page builder registers what it offers, and the rest
/// asks the registrations. This counts the lines outside that name it (a path
/// that starts `crate::site`, `crate::theme` or `crate::view`, not a comment).
/// Each file's number may only fall; a file not listed may have none. When a
/// tie is turned round, lower its number here (the test says so).
const PAGE_BUILDER_TIES: &[(&str, usize, &str)] = &[
    (
        "module.rs",
        11,
        "the builder's block and source types are sdk names; the seven boot calls would only move behind a hook the page builder installs, and the kernel would still run the page builder's checks",
    ),
    (
        "sdk.rs",
        5,
        "re-exports of the block and source types: sdk paths stay as they are",
    ),
    (
        "changeset.rs",
        4,
        "its simulation of page, settings and piece changes is the page builder's own logic; a door would hand it the same types back",
    ),
    (
        "agent/answer.rs",
        4,
        "the assistant edits dashboard views through view::apply and check_view; a door would hand it the same functions",
    ),
    (
        "agent/turn.rs",
        2,
        "a page change is checked with two node functions before it is saved",
    ),
    (
        "translation.rs",
        2,
        "stopped on purpose: a registry of four handlers (about 100 lines reshaped) would remove two ties and leave the kernel knowing the same about pages, posts and chrome",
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
        if rel.starts_with("site/") || rel.starts_with("theme/") || rel == "view.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let n = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .map(|l| {
                ["crate::site", "crate::theme", "crate::view"]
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
///    the dashboard views; `module.rs` registers page-builder things (the ties
///    above) and `SiteModule` is itself a module.
/// 2. `document`, `entity`, `settings`: a document version is kept beside its
///    owner's row and a revert writes through the owner's save path, so each
///    owner calls document and document calls each owner.
/// 3. `payment`, `plans`: a verified purchase is granted inside the transaction
///    that marks the payment paid; one transaction does not cross a package.
/// 4. `auth`, `bot_link`, `ctx`, `eventlog`: signing in, ending chat links and
///    appending the event happen in one user transaction; `ctx` holds the actor.
///
/// 17,912 with the read-only style keys: 64 lines added inside knots 1 and 2
/// (entity 55, site 15, settings -6) and no new reference between areas. 18,016
/// with the release lock branch: the 104 lines it adds to auth (knot 4).
///
/// (for: F)
const LINES_IN_A_CIRCLE: usize = 18_016;

fn lines_in_a_circle() -> (usize, usize) {
    use regex::Regex;
    use std::collections::{BTreeMap, BTreeSet};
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
    let names = |body: &str| -> Vec<String> {
        let (mut depth, mut word, mut out) = (0i32, String::new(), Vec::new());
        for ch in body.chars().chain([',']) {
            depth += i32::from(ch == '{') - i32::from(ch == '}');
            if ch == ',' && depth == 0 {
                out.push(std::mem::take(&mut word));
            } else {
                word.push(ch);
            }
        }
        let first = Regex::new(r"^\s*(\w+)").unwrap();
        out.iter()
            .filter_map(|x| first.captures(x).map(|c| c[1].to_owned()))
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
            "\u{0}"
        };
        let re = Regex::new(&format!(r"(\bcrate::|{up})(?:(\w+)|\{{)")).unwrap();
        for m in re.captures_iter(&t) {
            let whole = m.get(0).unwrap();
            if whole.as_str().starts_with("super") {
                let before = t[..whole.start()].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == ':') {
                    continue;
                }
            }
            let at = format!("{file}:{}", t[..whole.start()].matches('\n').count() + 1);
            if let Some(n) = m.get(2) {
                refs.push((area.clone(), n.as_str().to_owned(), at));
                continue;
            }
            let (mut i, mut d) = (whole.end(), 1i32);
            let bytes = t.as_bytes();
            while d != 0 && i < t.len() {
                d += i32::from(bytes[i] == b'{') - i32::from(bytes[i] == b'}');
                i += 1;
            }
            for n in names(&t[whole.end()..i - 1]) {
                refs.push((area.clone(), n, at.clone()));
            }
        }
    }
    let export =
        Regex::new(r"(?s)pub(?:\(crate\))? use (?:crate::|self::)?(\w+)::(\{.*?\}|[\w:]+)\s*;")
            .unwrap();
    let word = Regex::new(r"\w+").unwrap();
    let mut reexported: BTreeMap<String, String> = BTreeMap::new();
    for c in export.captures_iter(&lib) {
        for n in word.find_iter(&c[2]) {
            reexported
                .entry(n.as_str().to_owned())
                .or_insert_with(|| c[1].to_owned());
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

/// `src` as code only: comments are gone, the inside of a string, a raw string
/// and a character is blanked (newlines kept, so line numbers stay), and every
/// item under `#[cfg(test)]` is removed, wherever it stands. A real lexer, not
/// regexes: a string that continues over a line end, a `//` inside a string, the
/// character `'"'` and `r#"..."#` each misled the first version.
fn code_only(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    fn at(b: &[char], i: usize, k: usize) -> Option<char> {
        b.get(i + k).copied()
    }
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let (mut out, mut i) = (String::with_capacity(src.len()), 0);
    while i < b.len() {
        let c = b[i];
        if c == '/' && at(&b, i, 1) == Some('/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(&b, i, 1) == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    if b[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
        } else if c == 'r'
            && (i == 0 || !ident(b[i - 1]) || b[i - 1] == 'b')
            && matches!(at(&b, i, 1), Some('"' | '#'))
        {
            let mut h = 0;
            while at(&b, i, 1 + h) == Some('#') {
                h += 1;
            }
            if at(&b, i, 1 + h) != Some('"') {
                out.push(c);
                i += 1;
                continue;
            }
            i += 2 + h;
            while i < b.len() && !(b[i] == '"' && (1..=h).all(|k| b.get(i + k) == Some(&'#'))) {
                if b[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i += 1 + h;
            out.push_str("\"\"");
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if b.get(i) == Some(&'\n') {
                    out.push('\n');
                }
                i += 1;
            }
            i += 1;
            out.push_str("\"\"");
        } else if c == '\'' {
            // A character (`'x'`, `'\n'`, `'"'`) or a lifetime (`'a`).
            let end = if at(&b, i, 1) == Some('\\') {
                (i + 3..b.len().min(i + 12)).find(|&k| b[k] == '\'')
            } else if at(&b, i, 2) == Some('\'') {
                Some(i + 2)
            } else {
                None
            };
            match end {
                Some(e) => {
                    out.push_str("''");
                    i = e + 1;
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    drop_test_items(&out)
}

/// Removes each `#[cfg(test)]` item (and the attributes after it) from `code`,
/// keeping newlines.
fn drop_test_items(code: &str) -> String {
    let b: Vec<char> = code.chars().collect();
    let mark: Vec<char> = "#[cfg(test)]".chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < b.len() {
        if b[i..].starts_with(&mark) {
            let start = i;
            i += mark.len();
            loop {
                while i < b.len() && b[i].is_whitespace() {
                    i += 1;
                }
                if b[i..].starts_with(&['#', '[']) {
                    let mut d = 0;
                    while i < b.len() {
                        d += i32::from(b[i] == '[') - i32::from(b[i] == ']');
                        i += 1;
                        if d == 0 {
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
            let mut depth = 0;
            while i < b.len() {
                match b[i] {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth -= 1,
                    ';' if depth == 0 => {
                        i += 1;
                        break;
                    }
                    '{' if depth == 0 => {
                        let mut d = 0;
                        while i < b.len() {
                            d += i32::from(b[i] == '{') - i32::from(b[i] == '}');
                            i += 1;
                            if d == 0 {
                                break;
                            }
                        }
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            out.extend(b[start..i].iter().filter(|c| **c == '\n'));
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

#[test]
fn the_reader_keeps_a_reference_after_every_kind_of_string() {
    let src = r##"
fn f() {
    let a = "one \
             continued";
    crate::after_continued::x();
    let b = "http://example.org/a";
    crate::after_slashes::x();
    let c = '"';
    crate::after_quote_char::x();
    let d = r#"raw "quoted" // not a comment"#;
    crate::after_raw::x();
    /* a /* nested */ comment crate::in_comment::x(); */
    crate::after_block::x();
    let e: &'static str = "lifetime";
    crate::after_lifetime::x();
}
#[cfg(test)]
fn only_in_tests() { crate::in_test_fn::x(); }
crate::after_test_fn::x();
// crate::in_line_comment::x();
let s = "crate::in_string::x()";
#[cfg(test)]
mod tests { fn t() { crate::in_test_mod::x(); } }
crate::last::x();
"##;
    let code = code_only(src);
    for kept in [
        "after_continued",
        "after_slashes",
        "after_quote_char",
        "after_raw",
        "after_block",
        "after_lifetime",
        "after_test_fn",
        "last",
    ] {
        assert!(
            code.contains(&format!("crate::{kept}::x")),
            "{kept} lost:\n{code}"
        );
    }
    for gone in [
        "in_comment",
        "in_test_fn",
        "in_line_comment",
        "in_string",
        "in_test_mod",
    ] {
        assert!(!code.contains(gone), "{gone} still there:\n{code}");
    }
    assert_eq!(
        code.matches('\n').count(),
        src.matches('\n').count(),
        "lines kept"
    );
}
