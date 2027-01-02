# The foundation: where it stands

The branch `base` was cut from `0988a658e` (v0.18.63) on 2 January 2027. The decision is FD-B1 in
[`FOUNDER_DECISIONS.md`](../architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md). The design is private and is not
copied here; a session gets the card of its step from the founder.

| Step | What | State |
|---|---|---|
| 1 | One file of tables, and clearing away | under way |
| 2 | Currencies from data | not begun |
| 3 | The rial's name, and a price in any currency | not begun |
| 4 | Iran's file, like any other country's | not begun |
| 5 | Language apart from country | not begun |
| 6 | Party | not begun |
| 7 | Sign-in | not begun |
| 8 | E-mail | not begun |
| 9 | Capacity | not begun |
| 10 | Parts of a module | not begun |
| 11 | Modules write only through the kernel's door | not begun |
| 12 | Four trials | not begun |
| 13 | The lock | not begun |

Order: 1, 2, 3, then 4 with 10, 5, 6, 7 with 11, 8 with 9, 12, 13. Even two steps that go together enter `base` one by one.

## A step is done when

- `scripts/boundary-check` and every test are green: server, dashboard, both browser suites.
- A new site comes up from nothing with each of the eleven packs.
- The step's numbers in `crates/core/tests/debt_guard.rs` are new, and have only fallen.
- `docs/guides/new-karb.md` says what a maker of a module now has to do otherwise.
- This page says what changed, the numbers before and after, and what is left.

## What a new site looks like

`scripts/fresh-site` makes a site from nothing and writes it down as text. Both files are made again by every step
that changes a table, so its pull request shows exactly what changed:

- [`fresh-site-shape.txt`](fresh-site-shape.txt): every table, column, rule, index and trigger with every module built
  in, and the rows a site begins with.
- [`fresh-site-packs.txt`](fresh-site-packs.txt): each pack with its demo data: the rows in each table, and each public page.

## Step 1

Five of six parts are done.

1. `base`, and the tools that check a change know it. The name stands in `scripts/trunk-branch`; `ci-merge`, `ci-verdict`,
   `mac-check`, `check-share` and `new-issue` read it there. A workflow's trigger can't read a file, so `ci.yml` holds
   the name too, and `scripts/test-ci-light.sh` is red when the two differ. At the lock the file says `dev` again.
2. This page, FD-B1, and the two files a new session reads first (`.claude/CLAUDE.md`, `KERNEL.md`).
3. The picture of a new site before the change, and counts of what nothing counted:

| Number | Before | After |
|---|---|---|
| Queries in the server, `SERVER_QUERIES` | 34 | 33 |
| Queries in the packs, `PACKS_QUERIES` | 28 | |
| Lines of code that name the rial, `RIAL_LINES` | 726 | |
| Files of the dashboard that name it, `RIAL_FILES_IN_THE_DASHBOARD` | 114 | |
| Lines of code that name Tehran, `TEHRAN_LINES` | 23 | |
| Files that make the kernel's tables | 40 | 1 |
| Tables of a new site, every module built in | 176 | 172 |
| Lines outside the kernel whose SQL writes, `SQL_WRITES_OUTSIDE_THE_KERNEL` | 84 | 81 |
| SQLite-only SQL in the modules, `MODULE_SQLITE_ONLY_QUERIES` | 335 | 330 |
| Kernel lines in a circle, `LINES_IN_A_CIRCLE` | 9,692 | 8,792 |

4. The kernel's tables stand in one file, `crates/core/migrations/20270102060000_tables.sql`, and the engine's in one text
   (`SETUP` in `crates/engine/src/schema.rs`, still shape number 6, with an empty ladder above it). **A new site is the
   same as before:** both pictures above did not change by a line, and the database's own answers about its 177 tables and
   views are the same. Four statements are gone that only turned an older site's rows into new ones; they did nothing on a
   new site.
   - Gone with the forty files, since they begin from one of them: `upgrade_fixture.rs` with its seed and its guide,
     `staff_upgrade.rs`, `payment_permission.rs`, four tests of `entitlement.rs`, one of the engine's `schema.rs`.
   - Aside until the lock: the kernel's half of `frozen_migrations.rs` (the hub's half runs) and the migration test of
     `names_list.rs` (its names and shapes run).
   - New: `one_file_of_tables.rs`. One file makes the tables, and a database made from another text is refused untouched.

5. What only served older versions is gone, a commit each. After each one the picture of a new site lacked the named
   thing and nothing else, and every page of the eleven packs kept its words:
   - the table `audit`; the marks of modules that were off at an upgrade; the excuse from the readiness check for an
     upgrade;
   - the tables `crm_outreach_seal`, `crm_outreach_followup` and `crm_no_backfill`. `crm_outreach_followup_opportunity`
     is alive and stays;
   - the sales stages `demo` and `won`, with the card of old stages. The count of won deals, `demo_url` and the stage
     `demo_prepared` stay. The page of the sales numbers lost a card, so its reference pictures change in part 6;
   - the two tests of rows that waited under v0.18.35. The comparison of stored shapes in `names_list.rs`,
     `there-and-back` and `upgrade-check` stand aside until the lock.
   - **Not done:** `WRITES_PLACE_KEYS` is still off. Turned on, two tests besides `only_read.rs` are red, both kept copies
     of a list that then names the three keys: `the_page_and_theme_schemas_are_unchanged` and
     `the_layout_catalogue_is_stable`. It waits for the founder's word.
   - Alive, and it stays: `OLD_GROUPS` (names of today's settings), `--off-modules`, the upgrade of a stored setting when it
     is read (`crates/core/src/settings/mod.rs`).

Left: two rows of the guide, the picture after, and the whole test (6).
