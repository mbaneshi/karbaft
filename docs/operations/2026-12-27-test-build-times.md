# Build, link and run time of the main Rust tests (2026-12-27)

Measured on tree `577a713830f72693f70e60a0d0250445f231e79c` (dev b812767b8) in a cloud
container: 4 cores, 15 GB of memory, CI's settings (no debug symbols, stripped, no
incremental build, `.github/ci-cargo.toml`). One run each.

## The group as scripts/mac-check runs it, in five parts

| Part | Build and link | Tests run | Whole part | Passed |
|---|---|---|---|---|
| tests-a-d | 131 s | 126 s | 257 s | 1,228 |
| tests-e-o | 132 s | 210 s | 343 s | 1,477 |
| tests-p-z | 134 s | 175 s | 309 s | 1,404 |
| tests-unit | 96 s | 3 s | 99 s | 605 |
| tests-doc | 76 s | about 6 s | 82 s | not counted by the script |
| **Sum** | **569 s** | **about 520 s** | **1,090 s** | **4,714** |

mac-check touches every file before each part, so our own crates are compiled again each time.

## The same test programs built in one go

`cargo test --no-run --workspace --locked --timings`, dependencies already built, all our
own files touched: **179 s**, against 493 s for the first four parts above (doc tests are
not in this build).

Every link was timed through a wrapper around `cc`:

| | |
|---|---|
| Links | 431 |
| Link time, added up | 165 s (0.38 s each) |
| Time during which at least one link ran | 98 s of the 179 s |

Cargo's own time per unit, added up (up to four run at once, link time included):

| Units | Count | Time |
|---|---|---|
| Test programs of karb-server | 184 | 301 s |
| Test programs of karb-core | 87 | 81 s |
| Test programs of the other crates | 154 | 149 s |
| Libraries | 40 | 131 s |
| Programs | 3 | 5 s |

So linking is about a quarter of the added-up time (165 of about 667 s). Most of a test
program's cost is compiling it, not linking it. The counts include each crate's unit-test
program. How much fewer, larger programs would save is not measured here.

## How to repeat it

Build once, then `git ls-files -z | xargs -0 touch -c`, then the command above. For the
links, set `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER` to a script that runs `cc "$@"`
and writes down its start and end.
