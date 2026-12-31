# The next cut of the row "Page builder and look"

Branch `claude/page-draw`, on `claude/page-leaves` `7db2cb692` (which holds `claude/karb-sheet` `13a5ddc68`,
`claude/public-cut` `7250eb56f` and the brand, `claude/row-brand-6` `c20956cf1`), with `dev` `63894ae23` merged in.
The order is `claude/row-page-builder-order` `5c26a26da`, as F ruled on `claude/f-answers` (read up to `5f4a1f5c8`).

## Step 1: `dev` merged

No conflict. `dev` brings the dashboard's charges pages and a release note; nothing in Rust. The leaves numbers are
unchanged: Page builder and look 7,271 lines, 68 doors, 111 calls.

Checked on the merged tree (its own target, debug without debug info): `scripts/boundary-check`; `cargo fmt --all
--check`; clippy with `-D warnings` for all targets (default, `-p karb-server --no-default-features`, `--workspace
--features mcp`); the leads build; `scripts/ci-test -p karb-server --locked --no-default-features`: 1,297 passed, 9
failed, 2 ignored with a placeholder for the dashboard build, and the two files that failed (`admin`, `fleet_demos`)
pass whole (11 and 23) with a built dashboard copied from another worktree. CI's full run was not run here.
