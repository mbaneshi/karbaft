# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 1 January 2027, 01:03 Tehran. `dev` is `7d869ee3d`: v0.18.60, the lighter first visits, the keys, batch 8, the fast lists, the pure moves and the plan pages.

## Held for the night (1 January, about 01:55 Tehran; 5: "stop until I write in the morning")

- `dev` is `fad04a9ae` (#1643 in). #1648 `train/pages-draw` is at `f705bd0a5`, not yet in.
- **The proven set is ready and unpushed:** `3e22fc16b636d738814bbbce02a4ac075a195ae2`, tree `9a72e4e7`, on `85bc85de3`. Green: three clippies, unit 655, crates' tests 2,295, the two extra legs, join-current. After #1648 is in: bring `dev` in, push as `train/11`. Its text: `docs/held-set.md`.
- **The next set, half checked:** `93cba772e49e3564b4ca4ec65bf6c551cfc611cc`: channels, daftar, fleet-room-a `26aea6b3f` (waits for F), ready-once, people-only `84f834621`. Clippy without extras green; the rest to run again. Its wip commits are squashed before a push.
- **The booking set** (r1's five heads, `3bd6b439c` first) after it.
- Both commits are in `docs/held.bundle`, in case this container is gone: `git fetch origin && git fetch docs/held.bundle t11 next`.

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1643 `train/9` | batches 9 and 10 with the files door, the month and the map of sign-in, in one run | `15e60ee1d`, `51074efb` | F, F2; F also to three new names | 15: holds, sections 78, 79, 80 | whole run |

All are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

1. **The dashboard's next set**, `train/ui-2`, by the report pages' session, on #1643.
2. **The proven set**, joined by 13, on #1643 now and on `train/ui-2` when that is up; being checked. `claude/engine-store` (`eee4bf586`), `claude/licenses-writes` (`9fdca6326`, #1631), `claude/ready-roles-on-map` (`8df19d282`), the studio with the files' map (`claude/files-step-row-map` `e1e1887cd`), the home links (`7848aab77`), `claude/kernel-can` (`ff8ba3e1c`, #1642), `claude/shell-views-pin` (`ee0528dbb`). By use: provision-fixes (#1640, `claude/licenses-by-use`), 15 (sections 82 and 83). Commit `c1af85ec9817a503809fb2367396a47710b9d0ff`, tree `2177aa457da11e99b2ee48905ed5ffcbdd8cfe87`.
3. **The set after it:** `claude/channels-command` (`05705b1fa`, #1635) with `claude/shop-writes` (`6f0b0369f`), joined; r1's booking row with `claude/row-public-side`, `claude/row-cancel-limit-words` and `claude/row-stop-waits`, waiting for r1's new heads; `claude/shell-daftar` (`bdf1e4ad4`), `claude/fleet-room-a` (`078b9045d`), `claude/files-step-ready-once` (`889674d5a`).
4. The dashboard's third set, `claude/ui-3-join`.

Alone, each: `claude/files-step-gate-time` (`5a76efb28`; F: yes, 15: holds, section 77); the wallet's line of batch 9; `claude/mismatch-replay`; `claude/door-asks` (`5acc6bf00`, #1550); proof-doors; the set of the "no" (`26af769be`), which waits for the founder. `m.step` with #1613.

For `train/checks`: the lines of `sheet_crate.rs` and `error_words.rs` in `scripts/boundary-check`; three lines of CODEOWNERS (`/crates/brand/`, `/crates/sheet/`, `/crates/pages/`).

Who joins: 13 what changes behaviour, the steward the pure moves, the report pages' session the dashboard. At most three heads wait, over all.
- **Waits, a draft:** the visit reports, the sales numbers and `/usage` (#1604), for the same reason as the next line; they have no switch.
- **Waits, a draft:** the five pages as whole pieces (#1594), until a page from a document loads less (the founder's word, 31 December).
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` (left out of the pieces on purpose, a file under `.github` closes the gate: theme, markdown, views, `/crates/pages/  @mbaneshi`) and a call of `scripts/test-by-use`.

## For F2: a screen's read, in the proven set

`claude/shell-views-pin` moved the read of a screen into the kernel and was made before batch 10. By hand, in `Request::screen` (`agent_door.rs`), right after the person's right is asked:

```rust
        if reads.people_only(name) && ctx.actor.kind != ActorKind::Human {
            let reason = format!("{name} is for people only");
            return Err(CommandError::Forbidden { reason }.into());
        }
```

`end_users.rs` asks it with an agent.

## For who joins or starts now

- Start from the top of the stack, `15e60ee1d`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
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
   Then the unit tests of `karb-words` and of each crate the head touches (`cargo test --lib -p …`), and the reference pictures of each page that got something new: both let a red through on 31 December. A head that brings a command or a right: `cargo test -p karb-server --features mcp,charges,content,channels --test names_list --test charges --test api_contract`. One that adds a server test: that test with `--no-default-features` too. One that touches forms or module pages: `binding_action`. All three let a red through on 1 January.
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
