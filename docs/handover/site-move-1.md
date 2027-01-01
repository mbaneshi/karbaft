# Move 1: changeset.rs is karb-site's (base train/14 35f1038d1)

For F2. Ruling: `docs/answers.md` on `claude/f-answers`, 1 January 09:45 and 09:46 UTC.

**What moved.** `core/changeset.rs` to `crates/site` (`karb-site`); its tests with it. A move: no migration, no stored
shape, name, address, permission or served byte meant to change. Server and engine depend on the library; no door, no
`sdk` name. Approval is the same `begin_write` transaction, each op authorized as the approver.

**Read these.**
- `crates/site/src/store/mod.rs`: every statement, with `Why here:` on the two writes. The three reads of a page name
  `site_page` now, where the kernel's code filled in the page type's table; the same table.
- `debt_guard.rs`, `OPENED_FOR_SITE`: the nine kernel functions now `pub`, only caller `karb-site`. It is a reading of
  text: the three methods are seen by the names their receivers go by (`entities`, `def`), not by type.
- `karb_core::changeset_op` is a `pub` module now (the type `Op` was already public as `changeset::Op`).
- Guard lists that named the old file: `table_writers` (writer `site`), `error_words` (it scans `karb-site` too),
  `PAGE_BUILDER_TIES` (the line is gone).
- Two reads of the table `changeset` in `engine` stood before; they are listed now (`ASKS_THE_CHANGESET_TABLE`).

**Not here.** `changeset_op.rs`, `site/` and `page.rs` stay (`page.rs` for good, reason in `LEAVES.md`).
`library::{prepare, validate}` are closed again by move 2.

**One transaction, proven by a plant.** Committing after each op inside `approve_in` turns `changeset_theme::a_failing_second_op_leaves_nothing_applied`
red; the plant was taken out again.

**Run.** `cargo test -p karb-site && scripts/boundary-check`
