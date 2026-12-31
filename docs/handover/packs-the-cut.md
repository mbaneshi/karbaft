# Packs and samples: the cut

By k1, 31 December, on `train/b2` `ecb8cdad3`. From reading the code; nothing was moved or run. A move needs the founder's yes.

**Yes, most of it can go without a new door:** about 5,500 of 5,741 lines into a library, `crates/packs`. About 210 lines are not a tool and stay. Two limits: it uses `karb-core` far beyond the sdk (3), and until the "Page builder" row moves, it is tied to that row's names.

## 1. The cut

**A library, not a program of its own.** `karb-ctl` runs `<release>/karb pack apply` as the site's user, with exactly the modules of that release. A second program would have to carry the same modules and be installed beside it. So `karb` keeps the commands, and the library holds the work.

| Order | What goes | Lines, about | In its way |
|---|---|---|---|
| 1 | `opening.rs`, `sample_text.rs` | 280 | nothing: they name neither server nor kernel |
| 2 | the pack as a document: reading, looks, details, filling, `recipe.rs`, `demo.json` | 1,700 | `brand::current().fill` (`brand.rs`, 499 lines, names nothing of the server: hand the filled-in words over) · `PhoneSettings` in `Pack` |
| 3 | `home.rs`, `home_links.rs` | 1,040 | `language::parse`, `available`, `retired` |
| 4 | applying and taking away: the rest of `pack.rs` and `pack_demo.rs`, `pack_demo_remove.rs` | 2,300 | `AppState`: the library names what it needs in a trait `Host`, which `AppState` fulfils |
| 5 | of `sample_site.rs`: the marker, the setting, the switch | 160 | step 4 |

**Stays in `karb`:** the commands and what they print (`main.rs:1319`), opening the site (`capabilities`, `build_state`), and of `sample_site.rs` what stands in front of visitors: `gate`, `noindex`, the closed form (about 210 lines). `is_sample` and `forms_closed` are asked by the server and come from the library.
Each step deletes the old code. `karb-server` hands the library's names on, so the tests keep their `use` lines.

## 2. Who calls it today

| Who | What |
|---|---|
| Command line, `main.rs` | `pack apply`, `demo-remove`, `directions`; `home export` |
| `deploy/karb-ctl` | `pack apply` `:2261`, `directions` `:2305`, `home export` `:997`; it also reads `--help` to see what a release can do (`:2275`, `:2316`), so the help text is part of the contract |
| `deploy/karb-job-runner` (new sites) | through `karb-ctl` |
| `scripts/upgrade-check` | `pack apply` with the old and the new program |
| The running server | `app.rs`, `addresses.rs` (sample or not), `api/onboarding.rs` (sample text), `readiness.rs` and `app.rs` (`FLEET_MODULE`), `wording*.rs` and `fleet/demos.rs` (the sample sentence) |
| Tests | about 40 files of `crates/server/tests` |

## 3. `karb-core` beyond the sdk

Yes, as `karb-daftar` does. Exactly:

- **Of the kernel:** `command::Commands`, `module::ModuleRegistry`, `settings::{SettingsStore, Registry}`, `entity::EntityDef`, `db::begin_write_in`, `clock::Clock`, `ids::IdGen`, the pool.
- **Of rows that leave the core later:** `settings::site::SiteSettings`, `settings::languages::Languages`, `site::{Page, Post, ChromeSettings, acts_of}`, `site::theme::ThemeSettings`, `site::composition::PieceDef`, `site::library::{install_batch, sync}`, `site::node::{style_problems, refuse_place_writes}`, `storage::{Kind, SITE_SUBJECT}` with `put_small`, `agent::Brain`.

The second line changes its `use` lines when those rows go. For `F`: is a tool on `karb-core` allowed, with this list held by a guard that only falls?

## 4. The 31 queries

I wrote that all 31 go over any record's table. That was wrong: 13 do.

| Same question | Where | Count |
|---|---|---|
| all rows of a type | `home.rs:376` `home_links.rs:81` `:198` `pack.rs:1323` `:2060` `pack_demo_remove.rs:380` | 6 |
| one row by id | `pack.rs:1932` `pack_demo_remove.rs:84` `:156` | 3 |
| rows whose field is X | `pack.rs:373` `pack_demo_remove.rs:208` | 2 |
| how many rows | `pack.rs:1462` `:1875` | 2 |
| is the table there | `home_links.rs:102` `pack.rs:1313` `:1868` | 3 |
| the pack's own ledger, `pack_seed` | `pack.rs:1851` `:1902` `:1917` `pack_demo_remove.rs:252` | 4 |
| all settings | `home.rs:231` `pack.rs:1339` | 2 |
| the event log | `home.rs:207` `pack_demo_remove.rs:168` `:257` | 3 |
| translations | `home.rs:246` `home_links.rs:152` `pack_demo_remove.rs:189` | 3 |
| one of a kind: a plan, a product with its category, who holds a row | `pack.rs:1741` `home_links.rs:109` `pack_demo_remove.rs:228` | 3 |

The first 13 are four questions, which `Records` and `Find` answer by type. Three things to keep: the order (by id, or by creation), `home`'s one snapshot for everything, and rows of a module that is off.
Moving the files does not lower the number: the SQL moves with them. That is a second job, after the move. Until then "no SQL outside the kernel" is not reached for this row.

## 5. The test of sameness

Written and green on today's code first; then no line of it changes.

- **Made-up packs:** one small, one with everything (looks, pictures, languages, seed rows that point at each other, imports, plans, sample people, phone bar), and one that must be refused. Beside them, the packs in `packs/`.
- **The runs,** each with the old and the new program from the same empty folder: dry run · apply · the same again · apply over an owner's edits · apply with sample people · take away as a dry run · take away · take away again · `home export` twice · a refused pack.
- **Compared each time:** every line printed and the exit code · all tables as a text dump, the event log and its chain included · the site's folder: marker, pictures, exported tree. A dry run and a refusal must leave the dump as it was.
- **"Byte for byte" means the dump, not the database file,** whose pages may lie differently.
- **Clock and ids:** `AppState` holds both openly, so a test can fix them. Whether every write takes them from there is not checked. If not, or with two real programs: ids and times are numbered in the order they first appear, on both sides alike.
- **Also equal:** `--help` of the four commands.

Existing tests of this row: `pack_targets`, `pack_demo`, `pack_vars`, `home_export`, `demo_remove`, `demo_packs` (114 tests). They stay as they are.

## For the founder

May the row be moved in these five steps into a library that `karb` uses? Nothing visible changes, and no customer site is touched. If less is wanted at first: step 1 is a sample of the way.
