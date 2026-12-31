# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 1 January 2027, 00:17 Tehran. `dev` is `15b3d2c2f`: v0.18.60, the lighter first visits (#1623) and #1630: the keys, batch 8, the fast lists and the pure moves.

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1639 `train/plan-pages` | the plan pages, alone | `0cdaa270e`, `6a266deb` | F2, F | 15: holds, sections 63 and 75 | whole run |

All are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

Joined by 13 on #1639, each on the one before; not pushed:

2. **Batch 9** (`claude/batch-9` `a4cfa4cf2`) with the files door (`f375780a8`), without the wallet's line. 15: holds, at `a4cfa4cf2`. Commit `5279e760d902781427816345009747a0565482e4`, tree `eb65cb7a32eb4f2ad7e4cab30569be68ff712a6b`.
3. **Batch 10** (`claude/batch-10` `84e6b14f2`) with `claude/x-month` (`3cb2364d4`) and `claude/sign-in-stays` (`89cee448f`, the map; the founder's yes, 31 December 2026, 23:48, to session 5). 15: holds, at `84e6b14f2`. Commit `16921f793c09f9ebf979bdd9bdf6444469bb35f1`, tree `14fc9161f30ffbdbd64687be77dd437bbcd85ca1`. 2 and 3 go up as one request, when the founder has said yes to one changed expectation in `kernel_invariants.rs` (three commands that refuse on purpose).

4. **The dashboard's own words by language** (`claude/own-words` `eee8e122a`, #1633): final, first of the dashboard's next set, after 1 and 2; not joined yet. Its full browser suite ran at `92aa56c73` (1,112 green), not again after the join with `dev`; the repair for a piece that does not arrive comes on top of it.

5. **The dashboard's next two sets** (`claude/ui-2-join` `08cb37155`, `claude/ui-3-join` `babbbe096`): by the report pages' session, after 3.
6. **The next set:** r1's booking row (`claude/row-booking-code-c` `dfbd6238d`) with `claude/row-public-side` (`1f0ad4a9a`), `claude/row-cancel-limit-words` (`8870f40eb`) and `claude/row-stop-waits` (`df9f585b2`): joined by 13 on 3, being checked. Then `claude/licenses-writes` (`9fdca6326`, #1631), `claude/ready-roles-on-map` (`8df19d282`), `claude/engine-store` (`eee4bf586`), the home links (`7848aab77`) with the studio (`01a4cc10f`). Then `claude/channels-command` (`05705b1fa`, #1635) with `claude/shop-writes` (`6f0b0369f`, comments only), the files' map (`claude/files-step-row-map` `e1e1887cd`), and last `claude/shell-views-pin` (`ee0528dbb`), so that it can be left out. The set of the "no" (`26af769be`) goes alone and waits for the founder.

Alone, each: `claude/files-step-gate-time` (`5a76efb28`; F: yes, 15: holds), joined; the wallet's line of batch 9; `claude/mismatch-replay`; `claude/door-asks` (`5acc6bf00`, #1550); proof-doors. `m.step` with #1613.

For `train/checks`: the lines of `sheet_crate.rs` and `error_words.rs` in `scripts/boundary-check`; three lines of CODEOWNERS (`/crates/brand/`, `/crates/sheet/`, `/crates/pages/`).

Who joins: 13 what changes behaviour, the steward the pure moves, the report pages' session the dashboard. At most three heads wait, over all.
- **Waits, a draft:** the visit reports, the sales numbers and `/usage` (#1604), for the same reason as the next line; they have no switch.
- **Waits, a draft:** the five pages as whole pieces (#1594), until a page from a document loads less (the founder's word, 31 December).
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` (left out of the pieces on purpose, a file under `.github` closes the gate: theme, markdown, views, `/crates/pages/  @mbaneshi`) and a call of `scripts/test-by-use`.

## For F2: `named_read.rs` in batch 10, as 13 joined it

A read of one's own (the keys, #1630) met the kernel's own reads for a screen (batch 10). In `Reads::new`, where the kernel's screens are checked, with a test of a made-up kernel (`a_kernel_screen_of_ones_own_is_refused`, red without the line):

```rust
            // `screen` answers the kernel's on a way that asks nobody's name.
            ensure!(!r.mine, "{}: the kernel has no read of one's own", r.name);
```

`people_only` for `kernel.members` stays, and `api/views.rs` goes by `load_screen_as`.

And the two ways of a screen's read, the kernel's before the modules':

```rust
    pub async fn load_screen(
        &self,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        self.screen(None, pool, name, narrow).await
    }

    /// [`Reads::load_screen`] for the person of `ctx`.
    pub async fn load_screen_as(
        &self,
        ctx: &Ctx,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        self.screen(Some(ctx), pool, name, narrow).await
    }

    async fn screen(
        &self,
        ctx: Option<&Ctx>,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        let none = || CommandError::NotFound(name.to_owned());
        let mut read = Read::begin(pool).await?;
        if name.starts_with("kernel.") {
            let all = self.kernel.screens();
            let r = all.iter().find(|r| r.name == name).ok_or_else(none)?;
            let on = self.on.as_ref();
            let answer = self.kernel.answer(&mut read, name, narrow, on).await?;
            return Ok(r.given(&answer).context(r.name)?);
        }
        let found = self.all.get(name);
        let (owner, r) = found.filter(|(_, r)| r.screen.is_some()).ok_or_else(none)?;
```

## For who joins or starts now

- Start from the top of the stack, `0cdaa270e`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
- A head that touches a record's schema or labels: also `scripts/ci-test -p karb-server --locked --features karb-server/mcp,karb-server/charges,karb-server/content,karb-server/channels`. With `mcp` alone `api_contract` does not run. A changed description moves `API_VERSION`.
- `git ls-files | grep -E '\.(orig|rej)$'` prints nothing: a merge's leftover came in once (13's own).
- A head whose stack below is just being merged waits for the last of those merges.
- `scripts/boundary-rises` on your own branch before you name a head: exit 0. It cost four heads on 31 December.
- After a join also `cargo clippy --workspace --all-targets` also with `-p karb-server --no-default-features`, and `scripts/test-ci-features`: a test file that needs a feature no step of `ci.yml` gives runs nowhere, and the check is red. Batch 4 had both.
- `scripts/join-current` after a join and before a push. From `d1839a041` on it runs `boundary_ratchet`, `command_list`, `brand_only` and `contract_matches` too.
- Before every push of a head: `scripts/ci-test -p karb-server --locked --no-default-features`, about 8 minutes on a small machine and 17 GB of disk. It would have shown all four reds of 31 December.
- "Take the commits, not the branch" is said of `claude/upbeat-rubin-1wsjvo` only: its program files are not kept.
- New lines for an owner go into `docs/releases/v0.18.59.md`; v0.18.58's note is closed.

## What is done to a head before it is pushed

13 does it. When 13 is stuck, session 5 names one head to the steward, who does the same (the founder's yes of 31 December, about 18:00). Only one of the two at a time.

1. `git fetch`; join on the head below, or on `dev` when nothing waits. A merge below that is under way is waited for.
2. After the join: no conflict mark left, no `.orig` or `.rej` file, `cargo fmt --all --check`. Numbers by `scripts/join-counts`; a number that rises has its `Raises:` line in the join's own commit.
3. `scripts/boundary-rises` exit 0, `scripts/boundary-check`, `scripts/test-ci-features`, `scripts/check-release-note vX.Y.Z`.
4. The gate, in the checkout: `git diff --name-only origin/dev HEAD | MAC_GATE=true EVENT=pull_request bash scripts/ci-gate.sh` says `gate=true`. A file under `.github`, `scripts/ci*` or `scripts/check-*` makes it false.
5. `cargo clippy --locked --all-targets -- -D warnings` three times: `--workspace`; `--workspace --features mcp,karb-server/charges,karb-server/content,karb-server/channels`; `-p karb-server --no-default-features`.
   Then the unit tests of `karb-words` and of each crate the head touches (`cargo test --lib -p …`), and the reference pictures of each page that got something new: both let a red through on 31 December.
6. `pnpm -C web/dashboard build`, then `scripts/join-current` exit 0, the dashboard's `test`, `check`, `tokens:check`, `lint:styles`.
7. `scripts/ci-test --locked -p karb-server --no-default-features`; for a record's schema or labels also with the four features of 5; the tests of `-p karb-modules` and of every module the head touches (batch 6 was red there).
8. `docs/tools/light-checks.py` on this branch: every step of `deploy` and `boundary`.
9. Push forward only, never with force. The request: title in plain words, what and why, what a person sees, box, migrations, numbers up and down, who read it, who ran it by use and at which commit, what was not run. Head and tree to CI throughput and to 5.

Two targets fill a small disk: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` makes the files a third as large. When the machines stand empty, 7 and 8 may run beside them, and the request says so.

## Always, for the makers

- A piece that adds or moves a command, a named read or a view brings the recorded lists with it: `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`, `NAMED_READS` in `debt_guard.rs`, the list in `crates/server/tests/views.rs`.
- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
