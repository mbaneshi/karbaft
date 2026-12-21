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
/// pairs are a theme choice and the derivation lives here. Core is 27,112.
/// Raised by 34 for three more Persian typefaces (#669), merged into the UI
/// stage 3 base: 28,305.
/// Raised to 28,581 by Scale as data, the design values of derivation v1 as
/// named steps (UI primitives stage 3a, `core-change`, #670): about 276 lines
/// (28,300 before, 28,576 after).
/// Raised to 29,205 by Scale opened, a site's own step values and style that
/// names steps (UI primitives stage 3b, `core-change`, #670): about 624 lines
/// (28,576 before, 29,200 after).
/// Raised to 29,695 by Binding, public sources a page block reads (UI
/// primitives stage 4a, `core-change`, #670): about 490 lines (29,200
/// before, 29,690 after).
/// Raised to 30,026 by Action, a form's intake command as data (UI
/// primitives stage 4b, `core-change`, #670): about 331 lines (29,690
/// before, 30,021 after), 10 of them a binding's filter that cannot be
/// used skipping its block.
/// Lowered to 29,510 by the block catalogue leaving the kernel (UI
/// primitives stage 5a, `core-change`, #670): about 516 lines (30,021
/// before, 29,505 after); the seventeen page blocks are in
/// crates/modules/blocks. Its commits moved the limit by what each changed:
/// +218 (one table for every block), -741 (the page blocks leave), +7 (the
/// SDK's doc paragraph).
/// Layout primitives (UI primitives stage 5b-1, `core-change`, #670) move it
/// by what each commit adds: +198 (the layout vocabulary: 29,505 to 29,703),
/// +76 (nesting at any depth: 29,703 to 29,779), +90 (style by type and the
/// layout rules: 29,779 to 29,869), +27 (unwrap: 29,869 to 29,896). Part
/// 5b-1 in all: 29,505 before, 29,896 after (+391); the limit is the
/// measured size plus the old headroom of 5.
/// Arranging a page (UI primitives stage 5b-2, `core-change`, #670) moves it
/// by what each commit adds: +41 (the page builder's switch: 29,896 to
/// 29,937), +121 (wrap and the switch's gate: 29,937 to 30,058), +5 (the
/// assistant's sentence: 30,058 to 30,063). Part 5b-2 in all: 29,896
/// before, 30,063 after (+167); the limit is the measured size plus the old
/// headroom of 5.
/// Pieces on the page (UI primitives stage 5c-1, `core-change`, #670) move
/// it by what each commit adds: +36 (the piece vocabulary: 30,063 to
/// 30,099), +223 (pieces: the format, the registry, the overlay: 30,099 to
/// 30,322), +248 (expansion: 30,322 to 30,570), +728 (the checks after
/// expansion: 30,570 to 31,298), +450 (the piece library: 31,298 to 31,748),
/// +38 (pin, detach and the gate: 31,748 to 31,786), +11 (rendering and
/// translation: 31,786 to 31,797), +20 (the repeat's unroll beside the
/// expansion: 31,797 to 31,817), +13 (an unchanged save passes the update
/// hook: 31,817 to 31,830).
/// Packs, detach-all and the site e2e add none. Part 5c-1 in all: 30,063
/// before, 31,830 after (+1,767); the limit is the measured size plus the
/// old headroom of 5.
/// Using pieces (UI primitives stage 5c-2, `core-change`, #670): +84 (a
/// changeset saves a piece and places it: 31,830 to 31,914), +33 (adopt's
/// pins: 31,914 to 31,947), +48 (the assistant places and proposes pieces:
/// 31,947 to 31,995). Part 5c-2 in all: 31,830 before, 31,995 after (+165);
/// the limit is the measured size plus the old headroom of 5.
/// Twins (UI primitives stage 5d-1, `core-change`, #670) move it by what
/// each commit adds: +29 (an instance carries a version: 31,995 to 32,024),
/// +64 (twins install with the catalogue: 32,024 to 32,088), +28 (an empty
/// optional path drops the key; list items behind a ref: 32,088 to 32,116),
/// +7 (the assistant places and converts twins: 32,116 to 32,123).
/// Motion as data (UI primitives stage 6a, `core-change`, #670) moves it by
/// what each commit adds: +38 (entrance and hover as named steps: 32,123 to
/// 32,161), +3 (the assistant may name motion steps: 32,161 to 32,164).
const CORE_LINE_BUDGET: usize = 32_238;

#[test]
fn f20_core_stays_within_its_line_budget() {
    let lines: usize = core_sources()
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap().lines().count())
        .sum();
    assert!(
        lines <= CORE_LINE_BUDGET,
        "crates/core/src has {lines} lines, over the budget of {CORE_LINE_BUDGET}. \
         Move the new capability into a module, or raise the budget in a PR \
         labelled `core-change` that says why it is kernel (KERNEL.md)."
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
