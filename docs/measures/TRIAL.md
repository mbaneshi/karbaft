# `karb-look`: the trial, counted (engine-spec, 2026-12-28)

Branch `claude/measure-crate-trial`, from `train/v0.18.44` `8a78d4726`. Not for merging before the founder's yes.
The name is a proposal. One commit per step, for 13: `c024be85` color, `e3fbb38b` see-through,
`9a7dbbdd` findings and veil, `5fa8e216` free value.

| | before | after |
|---|---|---|
| Row "Page builder and look", lines | 18,840 | 18,722 (18,633 after steps 1 and 2; step 3 adds 89) |
| New row "Stays: look, pure" | – | 743 |
| Doors, calls of the look row | 87, 247 | 87, 247 |
| `crates/core/src`, lines | 43,302 | 43,184 |
| Kernel circle, `SDK_NAMES` | 17,942, 93 | the same (their tests pass unchanged) |
| Build of `karb-core` (4 alternating rounds, 4 CPUs) | 30.2 s | 28.1 s with both crates: no difference beyond noise (24–34 s) |
| Dockerfile | | no line needed: it copies `crates/` whole (`docker_embeds` green) |
| Dependencies | | `serde`, `serde_json`, both in core already; `Cargo.lock` only adds the crate |

No behaviour differs, as far as tests reach: `color.rs` moved unchanged (a 100% rename), nothing asks the new measures,
core and `karb-look` 100 suites 1,312 tests, `karb-server` with `mcp,charges,content,channels` 190 suites 1,919
tests, 0 failed; clippy clean. Browser tests were not run.

## Guards
- `look_crate.rs` (new, in `boundary-check`): only `serde` and `serde_json`; only `[package]`, `[dependencies]`,
  `[lints.rust]`; no build script; no `std` file, network, clock, thread, lock or environment path, no `static`,
  no `HashMap`/`HashSet`, no grouped or renamed `std`, no `karb_` name.
  Red with each planted: a third library, the kernel as dependency, a file read, a `HashSet`, a `static`,
  `use std::{fs, io}`.
- `leaves_map.rs` now reads `look` too.
- Stored forms: `names_list` makes each written form of a free value from the type. They are listed one by one as `+`
  in `shapes_allowed.txt` (a wildcard would hide a rename). Red with `text.muted` renamed and with `Len`'s field renamed.

## Not as ordered, or not covered
1. **`theme/scale.rs` did not move. It is not a plain move:** it derives `schemars`, holds the Persian words a person
   reads (`x-labels`), reads `design/tokens` with `include_str!` and uses the theme's `Input`. Each breaks the rule.
2. **Of the contrast measures only `color.rs` was pure and apart.** The rest of them are private helpers inside
   `derive.rs`, and `gradient_contrast` is A's new code, not kernel code.
3. **"Same answer on every machine" is not proven.** `color.rs` uses `powf`, `cbrt`, `sin`, `cos`, `atan2`, whose last
   bit Rust does not fix across platforms. It matters only where a result sits on a rounding edge. It does so today,
   in `dev`. Closing it means a third library (`libm`) or our own functions.
4. The guard reads text. It cannot see what a dependency does, nor whether something is a "business rule".
5. Not moved: CSS writing.

## Part B with the crate (estimate, not built)
The refusal stays in the kernel: about 75 more lines in the look row (about 18,800, still under today's 18,840), and
the kernel's circle still rises (17,942 to about 18,048): the crate does not change that.
