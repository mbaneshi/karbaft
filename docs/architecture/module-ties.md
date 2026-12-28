# What still ties a module to the rest (2026-12-28)

Read at 8a78d4726, the head of `train/v0.18.44`. The two numbers are in `crates/core/tests/debt_guard.rs`. "F" marks what needs a new name of the kernel, which F decides first.

## Crates that name another module: 11, now 10

| # | who needs whom | where | why | what takes it away |
|---|---|---|---|---|
| 1 | appointments → crm | `appointments/src/approve.rs` | the message after an approval goes out through the CRM's sender | a kernel name for "send this person a message" (F) |
| 2 | channels → crm | `channels/src/{reply,send,views}.rs` | the same sender, and a person's name and stop mark | the same name, and one for reading a person (F) |
| 3 | leads → crm | `leads/src/follow_up.rs` | the same sender | the same name (F) |
| 4 | journeys → licenses | `journeys/src/{pages,source_licenses}.rs` | a roadmap is built from the licence list | a name for "a list another module offers" (F) |
| 5 | server → appointments | `server/src/booking_facts.rs`, `proactive.rs` | the public booking pages are the server's | the pages move into the module: public routes and a visitor's form for a module (F) |
| 6 | server → channels | one test file | the sweep is a kernel call | **done**: the test moved to `crates/modules/all` |
| 7 | server → content | `server/src/content_plan.rs` | the plan's audit lines | `audit_values`, pull request 1468 (the founder and F) |
| 8 | server → crm | `server/src/api/brief.rs`, `proactive.rs` | the reminder about an open offer | a name for "a reminder a module offers" (F) |
| 9 | server → fleet | `server/src/fleet/`, `api/fleet.rs`, `app.rs`, `problem.rs` | the control room's own work is in the server | that folder moves into the module: background work and an outside call for a module (F) |
| 10 | server → shop | `server/src/shop_facts.rs` | the first-steps list and the sample rows ask the shop | a name for "what is still missing here" (F) |
| 11 | server → studio | `server/src/api/studio.rs`, `studio_brand.rs` | drawing and its queue are the server's | a module's own route that answers with a file (F) |

## Modules that cannot be left out of a build: 5, still 5

| module | where | why |
|---|---|---|
| blocks | `modules/all/src/lib.rs`, 28 test files of core and engine | it is the basic set of page blocks; every page needs it |
| crm | the server, leads, appointments, channels | rows 1, 2, 3 and 8 |
| fleet | the server | row 9 |
| faq | `modules/all/Cargo.toml` only | no code needs it; see below |
| knowledge | `modules/all/Cargo.toml` only | the same |

**faq and knowledge are one line each, and that line was not changed.** Every build for a customer names its features (`--no-default-features --features …`, in `deploy/deploy.sh`, `deploy/Dockerfile`, `justfile`, `release-image.yml`, `scripts/there-and-back`, and the list for karbaft.ir). The day the two become features, each of those lists that does not name them builds a site without its questions and its knowledge, and nothing turns red. It is safe only when all the lists change in the same step, and which customers get the two is not decided here.

## Tests that needed a module they are not about

With `redirects`, `seo`, `journeys` and `aliases` left out together, 12 server tests in 8 files were red. Three causes:

- 9 tests in 6 files apply every pack, or the showcase pack, which lists modules the build is without. The ones that walk the packs now take those this build can hold (`tests/common/packs_here.rs`); only a module whose feature is off is a reason to leave a pack out. The two about a paid deal and the one about the showcase page run when the showcase's modules are there, as their neighbours did.
- 1 (`entitlement`) switches on `journeys` and asked only for `licenses`.
- 2 (`names_list`) compare with a list made with exactly one set of features, and did not ask for all of that set.

With every feature on, nothing is left out: the same tests run on the same packs. A module that is really deleted, not only switched off, still has to be taken out of `names.txt` and out of the packs that list it, by hand; a condition on a feature that no longer exists is an error in clippy.

## The server's tests without one module, measured

The whole test run of `karb-server` with every other module in it, on this branch:

| Left out | Red at first | Now |
|---|---|---|
| licenses, journeys, studio, work, mcp, charges, content and channels together | 0 of 1,792 | 0 |
| journeys, redirects, seo and aliases together | 12 of 1,860 | 0 |
| shop | 1 of 1,633 | 0 |
| appointments | 3 of 1,582 | 0 |
| leads | 17 of 1,560 | 0 |

No red was a fault of the program. Each test was about that module, or applied a pack that lists it, and now runs only where the module
is built in; two got a second half for a build without it (`an_empty_container_renders_nothing`, and the sample call of `work.rules`).
After the repair only the files that had been red were run again, not the whole list. With all modules in, the number of tests is the same as before.

**`leads` is the module that everything stands on:** every business pack lists it, so a build without it can apply none of them. That is
a fact about the packs, not about the tests.

## No build of CI runs fewer tests

The commands are those of `.github/workflows/ci.yml` at 8a78d4726, each listed with `-- --list` on both sides. Counted are the tests a
build contains, by name; the lists are equal but for the one new test.

| Part of CI | 8a78d4726 | here |
|---|---|---|
| test: default features, whole workspace | 4,794 | 4,795 |
| without-leads: `karb-server`, no features | 1,299 | 1,299 |
| release: `karb-server` with `leads` | 1,386 | 1,386 |
| release: the module list without features | 3 | 3 |
| cad: mcp, charges, content and channels, 18 named files | 180 | 180 |
| cad: every feature, 3 named files | 67 | 67 |
| cad: the cad module | 0 | 0 |

- Of the 180, `karb-server` has 175 instead of 177: the two tests of `channels_retention.rs` now belong to `karb-modules` and run in the same command.
- The new conditions bite only in builds that CI does not make (one default module left out, the others in).
- `a_full_build_leaves_no_pack_out` holds the list in `packs_here.rs`: with every module in, no pack may be skipped.
- `cargo test -p karb-module-cad` has had no test to run, before and here.
