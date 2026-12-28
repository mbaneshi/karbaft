# One test build for several check machines: measurement

Measured on 28 December 2026 on one Linux container (x86_64, 4 cores, 15 GB RAM, no swap),
rustc and cargo 1.99.1, with the check's settings: `.github/ci-cargo.toml` as
`.cargo/config.toml`, `CARGO_PROFILE_{DEV,TEST}_DEBUG=0`, `..._STRIP=symbols`,
`CARGO_INCREMENTAL=0`, 4 build jobs, default features.

| | tree A (asked) | tree B (optional) |
|---|---|---|
| tree | `08924f46761075074c267faeef46bf2fba7a303e` | `b1cdf3f3e83ccdc6fa418114fcbd0ddbff45f7e5` |
| commit | `5c00a525` | `af1c242fa` |
| `cargo test --no-run`, fresh target folder | 524 s | 410 s |
| test programs (+ karb, karb-hub, karb-agent) | 430 (387 integration, 40 lib, 3 bin) | 209 (166, 40, 3) |
| of which `crates/server` | 186 | 41 |
| size of test programs | 15,626,904,736 B | 5,059,561,072 B |
| size of the 3 binaries | 115,704,232 B | 115,700,392 B |
| packed, zstd -3 --long=30 | 2,905,780,503 B | 979,196,756 B |
| pack / unpack | 39 s / 26 s | 13 s / 7 s |
| `cargo test`, same selection | 1219 s | 1063 s |
| names: ok / ignored / failed | 4735 / 12 / 0 (of 4747) | 4728 / 12 / 0 (of 4740) |

The selection is `--workspace --locked --lib --bins --test '*'`: what the parts
`tests-a-d`, `tests-e-o`, `tests-p-z` and `tests-unit` run together. The other parts of
the check (without leads, release, cad, mcp, all features, clippy, browser suites) build
other things and are **not** covered by this one build. Tree A's test target folder was
17 GB. Packing and unpacking were timed with a warm file cache.

Packing, tree A (15.74 GB in):

| | bytes | pack s | unpack s |
|---|---|---|---|
| zstd -1 -T0 | 5,560,095,063 | 27 | 26 |
| zstd -3 -T0 | 4,997,428,929 | 26 | 26 |
| zstd -3 -T0 --long=30 | 2,905,780,503 | 39 | 26 |
| zstd -9 -T0 --long=30 | 2,664,105,688 | 69 | 26 |
| gzip -1 | 5,834,194,517 | 261 | 126 |
| gzip -6 | 5,248,133,529 | 858 | 118 |

`zstd` was not installed on the container; it was added with apt for this.

## 2. Running the carried programs

No cargo and no toolchain (their folders hidden in a private mount namespace), target
folder hidden, 4 programs at once with 2 test threads each. Results compared by name with
the `cargo test` run.

| scenario | what is there besides the programs | tree A: names differing / programs not ending 0 | wall |
|---|---|---|---|
| A | nothing (source tree hidden, empty package folders as working folders) | 380 / 88 | 431 s |
| B | source tree at the same absolute path | 8 / 4 | 505 s |
| C | B, and karb, karb-hub, karb-agent at the path they were built at | **0 / 0** | 501 s |
| D | as C, but the source tree at another path | 374 / 87 | 399 s |

Tree B: A only, 378 names differ, 39 programs, 360 s. **B, C and D were not measured for
tree B** (stopped to free the machine).

So a runner needs: a checkout of the same tree **at the same absolute path**, and the three
binaries at the **same absolute target path**. With both, every name had the same result as
under cargo (tree A).

- Why the path: the tests use `env!("CARGO_MANIFEST_DIR")`, fixed at build time. Setting
  the variable at run time does not change it. At run time they read `packs/`, `themes/`,
  `sites/`, `brand/`, `showcases/`, `design/`, `docs/architecture/SYSTEM_MAP.md`,
  `web/dashboard` sources and e2e fixtures, `crates/*/tests/fixtures`, migrations and
  Rust sources. In scenario A, 76 of the 88 programs' output says a file was not found.
- The binaries (`env!("CARGO_BIN_EXE_…")`): the 8 names that differ in B are in
  `raw/tree-08924f46/B.diff.txt` (hub `version`; server `brand_cli`, `entitlement`, `recipe`).
- Embedded folders (`rust-embed`, with `debug-embed`) travel inside the programs.
- Doc tests cannot be carried: rustdoc compiles and runs them. There is one, and it is
  marked ignored; `cargo test --doc` took 13 s over 40 crates with the libraries built.
- `crates/docs` `sandbox` prints no summary line under cargo either (13 names, all read).
- The binaries also hold `git describe` and the commit id (`build.rs`), which two commits
  with the same tree do not share.

Not checked: a fresh checkout without `web/dashboard/build` and `node_modules` (C had both);
whether any test in A or D passed only because it found nothing to look at.

Times in the table are not comparable with the 1219 s of `cargo test`, which runs programs
one after another. Fewer, bigger programs (tree B) pack three times smaller, but plain
`cargo test` was only 13% faster, with different test layouts in one process each; the
check's `scripts/ci-test` was not timed on either tree.

## 3. Getting a build from one machine to another

Read only; nothing was uploaded or changed. **Network speed was not measured.**

Note: the request called the repository public. The session's repository listing and
`docs/ci-runner.md` say it is private. The limits below are for a private repository.
`docs.github.com` was not reachable from the session, so GitHub's figures come from web
search summaries of third-party pages and are **not verified** against GitHub's own.

- **Git**: excluded (no big files in git).
- **Actions artifacts**: included storage is reported as 500 MB (Free), 1 GB (Pro), 2 GB
  (Team). Neither tree's pack fits Free; more is billed. Not usable without spending
  (tree B's 0.98 GB would about fill Pro).
- **Actions cache**: reported 10 GB per repository, least recently used entries evicted,
  entries unread for 7 days removed. 2.9 GB fits about three trees, and it is shared with
  the `rust-cache` entries and the `passed-*` marks the workflow relies on, which it could
  push out. Written and read by workflow runs only. Tree B's pack would be a third of that.
  Not tried.
- **Our own runner host**: runners on one host can share a local folder; no transfer and no
  spending. The same-path condition above must be met (for example a container mounting
  checkout and target at fixed paths). Not tried.
- **Cloud containers**: the documentation says git goes through a proxy that accepts branch
  pushes only, and artifacts are uploaded from inside workflow runs. No store that is both
  free and already set up was found for passing gigabytes between two such containers.
  **For them: each machine builds its own.**

The number that decides it elsewhere (tree A): building took 524 s from nothing, and 217 s
with the libraries already built and only our crates compiled again (what a warm library
cache gives). Unpacking takes 26 s. So a download beats building from nothing above about
6 MB/s, and beats the warm build only above about 15 MB/s, before counting the builder's
39 s pack and upload. The 217 s was not measured for tree B.

## 4. Refusing a build that does not belong to the tree

`scripts/build-sum.py make|check <tree> <programs> <manifest>`. The sum covers: tree id
(with no changed tracked file), `rustc -vV`, hash of `ci-cargo.toml`, the `CARGO_PROFILE_*`,
`RUSTFLAGS`, `CARGO_INCREMENTAL`, `KARB_VERSION/BUILD` variables, the cargo selection, CPU
and libc, tree path and target path. `check` works these out from the runner's own checkout,
compares, then hashes every packed file and refuses missing, extra or changed ones.
It finds a wrong or damaged build; it is not a signature. It needs `rustc` on the runner
(a runner without a toolchain is refused).

Tree A, 433 files: make 19 s, check 6 to 7 s (tree B, 212 files: 1.2 s each).
Real output (`raw/tree-08924f46/sum-check.txt`):

```
$ build-sum.py make
MADE sum ad518c8c0507356e613464394177c5909389e9568a7b704d384c3f4fc606ce27 tree 08924f46761075074c267faeef46bf2fba7a303e, 433 files
(exit 0, 19.195979310 s)

$ build-sum.py check (same tree, toolchain, settings, files)
ACCEPTED sum ad518c8c0507356e613464394177c5909389e9568a7b704d384c3f4fc606ce27 tree 08924f46761075074c267faeef46bf2fba7a303e, 433 files
(exit 0, 6.747008201 s)

$ build-sum.py check, with one byte added to one program
REFUSED, no test is run:
  changed file debug/deps/send-1e8d004d71a10d77
(exit 1, 6.078273811 s)

$ build-sum.py check against a checkout of dev (tree 0ea6aeedae0e5d1f198fe66e5abfccc53d513833)
REFUSED, no test is run:
  tree: built with '08924f46761075074c267faeef46bf2fba7a303e', expected '0ea6aeedae0e5d1f198fe66e5abfccc53d513833'
  tree path: built with '/root/karb-share/tree', expected '/root/one-build/devtree'
(exit 1, .111284661 s)

$ build-sum.py check with other build settings (CARGO_PROFILE_TEST_DEBUG=1)
REFUSED, no test is run:
  settings: built with {'CARGO_INCREMENTAL': '0', 'CARGO_PROFILE_DEV_DEBUG': '0', 'CARGO_PROFILE_DEV_STRIP': 'symbols', 'CARGO_PROFILE_TEST_DEBUG': '0', 'CARGO_PROFILE_TEST_STRIP': 'symbols'}, expected {'CARGO_INCREMENTAL': '0', 'CARGO_PROFILE_DEV_DEBUG': '0', 'CARGO_PROFILE_DEV_STRIP': 'symbols', 'CARGO_PROFILE_TEST_DEBUG': '1', 'CARGO_PROFILE_TEST_STRIP': 'symbols'}
(exit 1, .089058175 s)
```

## Not measured

Tree B scenarios B, C, D, its warm rebuild and gzip sizes; network transfer and any upload;
other feature sets; `scripts/ci-test` timing; a checkout without the dashboard build.

## Files

`scripts/`: `env.sh` (settings), `list.py`, `run-carried.py`, `scenarios.sh`, `compare.py`,
`build-sum.py`, `full.sh` (tree B driver, stopped during scenario B). The paths in them are
this container's; `scenarios.sh`, `list.py` and `env.sh` were given variables for tree B
after tree A's runs.
`raw/`: per-name results (`*.tests.txt.gz`), differences (`*.diff.txt`), timings, program list.
