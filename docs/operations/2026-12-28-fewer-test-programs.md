# Fewer test programs: what changed and what it gives

28 December 2026, session 15, branch `claude/dazzling-faraday-siblc4`, on `df675dcc8` (bundle 4). For session 5, who times
the landing. No pull request.

The test files stay where they are. `crates/core` and `crates/server` name their programs themselves (`autotests = false`);
a few programs in `tests/programs/` hold most files as modules, and files that change process-wide things keep a program
of their own.

## Numbers

One container with 4 cores, CI's build settings, before → after. Where a step was timed twice, both are given.

| | core | server |
|---|---|---|
| Programs | 88 → 14 | 184 → 41 |
| Build of its own code | 84.6, 77.9 → 52.0, 49.5 s | 183.7, 174.6 → 97.4, 98.6 s |
| After one changed line in core | 73.7, 78.2 → 53.2, 49.1 s | 175.8 → 98.6 s |
| After one changed line in server | | 171.6 → 102.3 s |
| After one changed line in one test | 1.0 → 4.1, 4.6 s | 1.6 → 4.4 s |
| Running the tests | 43.6, 43.7 → 34.4, 33.7 s | 392.3, 376.8 → 394.5, 397.8 s |
| Disk | 896 → 260 MB | 12.8 → 3.0 GB |
| Build and run together | about -32 % | about **-12 to -13 %** |

The server part is under the 15 % line: the build is almost halved, the run is about 3 % longer. Changing one test costs
about 3 seconds more than before.

## The same tests as before

`scripts/test-names` lists every test of a leg. Before and after are the same, name by name:

| Leg | Tests | Programs |
|---|---|---|
| workspace (test) | 4,727 | 426 → 209 |
| without-leads | 1,279 | 184 → 41 |
| release | 1,366 | 184 → 41 |
| cad features | 4,778 | 426 → 209 |

`crates/docs` `sandbox` has its own `main`, was not in these lists and is not touched here; its 13 tests are the difference
to the 4,740 that `ci-test` counts. The script reads them now.

## Whole, twice, in company

| Run | Result |
|---|---|
| `scripts/ci-test --workspace --locked`, twice | 4,728 passed, 0 failed, 12 ignored, both times |
| `cargo test --workspace --locked --no-fail-fast`, twice | 4,715 passed, 0 failed, 13 ignored, both times |

(`ci-test` counts the 13 of `sandbox`; plain cargo also counts one ignored example in the documentation.) `ci-test` gives each file its own process, as
before; plain `cargo test` runs the files of one program together. **No test was green in one and red in the other.** The
files that were, when everything was put together, keep their own program: 9 in core, 32 in server.

Also green on the merged tree: `fmt`; clippy as the lint job runs it, with `mcp`, without leads and with `cad`; the cad
leg's named files (173 tests, the same number as in the old list); the `--all-features` step. **Compared by name but not
run:** the without-leads and release legs.

## Somebody adds a test file and does not enter it

`scripts/test-programs` finds it, and `scripts/ci-test` asks it first and runs nothing until it is right. Planted
`crates/server/tests/zz_planted.rs`:

    FAIL crates/server: tests/zz_planted.rs is in no test program, so its tests never run. Add these two lines to one of
         tests/programs/server_a.rs, tests/programs/server_b.rs, ...:
             #[path = "../zz_planted.rs"]
             mod zz_planted;
         If it changes process-wide things (brand, views, pieces, block types, the log), give it a
         program of its own instead, in crates/server/Cargo.toml:
             [[test]]
             name = "zz_planted"
    a test file is in no program (above); nothing was run

A file entered twice is refused too. **What it does not catch:** somebody who only ever types `cargo test` sees nothing
until CI runs `ci-test`.

## Before it lands

- `cargo test --test NAME` no longer finds a file that is inside a program. `scripts/ci-test -p karb-server --test NAME`
  still does. Six test files (`settings_form`, `upgrade_fixture`, `catalogue_snapshots`, `field_messages`,
  `theme_preview`, `views`) still tell the reader to use the old command; I left them, since what the tests say is not mine
  to change here.
- The CI workflow is not changed; no name in it had to be.
- A test file that reaches dev in the meantime must be entered; the guard names it.
