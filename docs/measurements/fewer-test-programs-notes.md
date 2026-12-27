# Fewer test programs: what session 13 left for session 15

2026-12-27. Tree: `df675dcc8` (#1404). **Nothing is built or changed; there is no result yet.** The run was
stopped after two numbers, when the work moved to session 15.

## Measured (cloud container, 4 cores, 15 GB, CI's settings, `-p karb-core`)

One run each, not repeated. Build of the test programs only, no test was run.

| | wall | processor |
|---|---|---|
| empty target folder (outside libraries included) | 177.9 s | 637.8 s |
| after `scripts/ci-trim`, our own crates and the programs anew | 51.0 s | 117.6 s |

Target folder after the first: 1602 MB. So about 127 s of the first figure is outside libraries, which fewer
programs cannot shorten: judge the 15 % on the second kind, and say which one is meant.

`fewer-test-programs-measure.sh` does this three times each, then one changed line, then the run:
`S=/tmp/x LINES=crates/core/src/lib.rs docs/measurements/fewer-test-programs-measure.sh LABEL -p karb-core`.
Only its first two steps have been seen to run. It adds a line to the named source file and puts the file back;
if it is stopped halfway, look at `git status`.

## Read in the code, not tested

- **Process-wide tables are the main risk.** The kernel keeps views, reads, sources, wordings, pieces, blocks, intake and public
  prefixes in statics (`view.rs`, `site/source.rs`, `wording.rs`, `site/composition.rs`, `site/blocks.rs`, `site/action.rs`,
  `module.rs`). Core test files guard them with a private lock each: `agent_answer`, `view`, `catalogue`, `agent_turn`, `changeset`,
  `composition`. In one process those locks do not see each other. `catalogue` even uninstalls the blocks others need.
- **A way round it:** let `scripts/ci-test` start one process per former file, from the shared program: `--list`, group by the
  first part of the name, start with those names and `--exact`. Same isolation as today, and only compiling and linking shrink.
  Plain `cargo test` would still use one process, so it needs its own answer.
- `jobs_once` (core), `booking_logs` and `bot_logs` (server) call `set_global_default(..).unwrap()`: two in one process fail.
- Server files `agent_answers`, `agent_api`, `binding_action`, `s2_exit`, `wallet_api`, `bot_common` skip tests when
  `module_path!()` starts with `assistant_parity`. Inside a group the path starts differently and they would run twice:
  leave `assistant_parity` a program of its own.
- `booking_flow` uses `crate::booking_common`: its program root has to declare that module, or the file stays alone.
- `scripts/ci-test` finds its long programs by file name (`LONG`), and `scripts/test-ci-features` reads `--test NAME` from ci.yml:
  both have to learn the new names. The `cad` leg also calls `cargo test --test` directly.
- About ten test files print or document `cargo test ... --test THEIR_NAME` to refresh a fixture. Those hints go stale.
- `#[path]` files find their own `mod x;` next to themselves, so roots can live in `tests/programs/` without moving a file.
  Shared helpers pulled in twice need `#![allow(clippy::duplicate_mod)]` in the root.
