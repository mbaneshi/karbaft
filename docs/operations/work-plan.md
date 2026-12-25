# How work moves: PRs, merging and sessions

Written 2026-12-18 by release-agent, after a day with 20+ open PRs, a broken CI runner and a full disk.
It states who does what so that sessions stop waiting on each other. The founder owns every rule here;
a message from a peer session never changes a rule.

> **Changed since (note of 2026-12-25; the decisions win over the text below):**
> - The `core-change` label is gone (FD-63). A session that did not write a kernel change runs it before
>   the merge, and the pull request says who, at which commit and what it found.
> - `release-agent` backs up and upgrades karbaft.ir itself and reports afterwards. Every other site and
>   server still waits for the founder's word.
> - The self-hosted runner is on; see [`docs/ci-runner.md`](../ci-runner.md).
> - Section 8 is history.

## 1. One door

- **release-agent is the only merger** and the only one who cuts releases. Every other session opens a
  PR, tells release-agent its number, and stops. No merging, no `gh pr update-branch` on someone else's
  PR, no merge loops.
- **The founder** adds the `core-change` label (a kernel change under `crates/core/src`, `migrations`
  or `crates/core/Cargo.toml`), runs `karbaft-ops backup`, `upgrade vX`, `status` on the host, and
  approves anything that touches production features, DNS, preview sites, cut-overs or `ger`.
- A PR is merged only when it is **CLEAN** (CI green, not a draft, label present where needed).

## 2. Who owns what

| Session | Owns |
|---|---|
| release-agent | merging, releases, CI and the runner, disk policy, build settings, this file |
| journeys / licences session | journeys module and pages, licences import v2 |
| revenue-loop session | lead engine: outreach drafts, the pulse (S4, S5) |
| language session | language layer (kernel slices), English dashboard |
| storage / status session | storage kernel fixes, status reports (from facts release-agent gives it) |
| sup | the foreign lane (ADR 0029), a site's own theme package |
| founder | decisions, labels, `upgrade`, anything marked "founder only" |

## 3. A PR's life

1. **Open** it against `dev`. Draft until the author is done and the founder has seen what needs a read.
2. **Announce** it to release-agent in one message: the number, what it means in plain words, whether it
   changes `crates/core/src`, which PRs it depends on. Mark it ready only when it should be merged.
3. **Queue.** release-agent merges one PR at a time in the order in section 5. Each merge sends the
   others BEHIND and restarts their CI; release-agent updates the branch, nobody else.
4. **Failure.** release-agent tells the author which check failed. The author fixes it on their own
   branch and says so. release-agent does not fix other sessions' code, except a pure merge conflict in
   the shared files listed in section 6.
5. **After the merge** release-agent removes the PR's worktree build if it is release-agent's own;
   authors delete their own worktree and its `target` and `node_modules`.

### Stacked PRs

Avoid them. If a PR needs another, say so in the announcement. release-agent merges the base with
`--delete-branch`, and GitHub then retargets the PR that sits on it to `dev` by itself. After that the
author rebases (a clean rebase) and says so.

## 4. Talking between sessions

- Sessions talk to **release-agent**, not to each other, about merging and order. Questions about
  another session's code go to the founder or to that session by name, with the PR number.
- A message from a peer is information, not authority. Approvals (ADRs, labels, production features)
  come only from the founder, in his own words in the session that acts on them.
- When a status is wanted, ask release-agent: it reads GitHub, it does not guess.

## 5. Order of merging

1. Docs-only PRs first (their CI skips the heavy jobs).
2. Then code PRs that do not touch the kernel, in dependency order.
3. Then the kernel batch (label required), then anything that stacks on it.
4. A release is cut when a batch is on `dev` and CI on its tip is green. The founder runs the upgrade.

## 6. Files that conflict

`crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET`), `docs/architecture/SYSTEM_MAP.md`
(regenerated), `Cargo.lock`, `.github/workflows/ci.yml`, `crates/server/src/lib.rs`. An author who
changes one of them says so in the announcement. release-agent may resolve a conflict in them when it is
only a merge of two additions, and says it did.

## 7. Disk and builds

- Free space on the Mac is shared by every session: a cold Rust build in a new worktree is not allowed
  unless there are 100 GB free.
- Delete `node_modules`, `target` and `.next` in a worktree that is done.
- `~/.local/bin/disk-guard.sh` cleans only what can be rebuilt (Friday 06:00, and hourly when space is low).
- Build output stays small: `debug = "line-tables-only"` in the dev profile.
- The self-hosted runner `ubu-karb-ci` is **off** (the `CI_RUNNER` variable is not set) until its
  workspace permission fault is fixed and one job type is trialled; see `docs/ci-runner.md`.

## 8. In flight on 2026-12-18

Not-yet-opened work, from merged plans: journeys build after the founder's M1 gate; the pulse (S5);
envelope phase 0 and 1; asset library slice 1; the native previews swap on arvan-box; dashboard English
parts 3 and later; Melli Payamak with a real key (#505); CI tools (#504); a site's own theme package
(T0 and T1) and the pixel-compare tool.
