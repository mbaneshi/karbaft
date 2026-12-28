# One small crate for values, measures and findings? (engine-spec, 2026-12-28. Nothing is moved.)

**Short answer.** It can be done. Pure functions and data, `serde` and `serde_json` only, no type of the kernel.
The row "Page builder and look" then does not stay at 18,840: it **falls to 18,633** (`color.rs` has to come).
Name, a proposal only: `karb-measure`. F and the founder decide it.

## File by file (A's files at `12de5cd6`; `export`'s at `879405008`)
**`theme/color.rs` (207, on `dev` today)**
- Comes: whole, with its own tests. The other files cannot work without `Rgb`, `Oklch`, `contrast`.
- Needs: `std` only.
- Kernel and server keep their paths: `theme/mod.rs` says `pub use karb_measure::color;` where it said `pub mod color;`.
- Row: −207. This is the only fall; the rest is code that never lands.

**`theme/free.rs` (350)**
- Comes: whole. Needs `serde`, `serde_json`; one doc link to `stored_shapes` is reworded.
- The kernel names `StepOr` in `site/node.rs` when the first style key opens, not before.
- The guard for a new style key and the reading release stay in the kernel: they are about what is stored.
- A JSON schema for the editor would add `schemars` to the crate, later.

**`theme/finding.rs` (56)**
- Comes: whole. Needs only `free::Role`.
- The one shape for `export` and for me. Named by whoever asks a measure: the page's save, the weight warning.
- Open: `export` means "nearest" for a file as the most bytes it may have; mine carries the file's size.
- Settle that before anything shows it.

**`theme/see_through.rs` (77)**
- Comes, with one change: `seen` takes `dark: bool` and a lookup `Role -> Option<Rgb>` instead of `Mode`, `ModeTokens`.
- `worst_contrast`, `least_alpha`, `gradient_contrast` come as they are.
- Needs `color`, `free`.

**`theme/readable.rs` (107)**
- Comes, with one change: it takes the (text, veil) colour pairs per role instead of `Derived`, `Band`, `Mode`.
- The kernel makes those pairs from its `Derived`: about 12 lines, beside whoever asks (part B), not in A.
- Reads the page as `serde_json::Value`, as now. Reads and writes nothing.

**`server/page_weight.rs` (474, `export`)**
- Comes: `weigh`, `judge`, the warning's text and their helpers. About 50 lines stay: the call and the read of sizes.
- It uses the kernel's `persian_digits`: the caller passes it, or the crate keeps a few lines of its own.
- `storage::media::pick` and `sqlx` are used only by the part that stays.
- Row: about +50, not zero.

## What the numbers become
| | Row lines, from 18,840 |
|---|---|
| A as it is (all in `theme/`) | 19,390 (13's count) |
| A with the crate | 18,633 |
| then `page_weight` with the crate | about 18,683 |
| then part B (the refusal) | about +90 more: `site/readable.rs`, the hook in `site/page.rs`, the colour pairs |

**The crate does not settle part B.** Its refusal reads rows and sits in the save path, so it stays where the save
is: it raises the row and the kernel's circle wherever the measure lives.

## For F
- `LEAVES.md` calls a shared program a crate that uses what the kernel offers. This is the other direction: a library
  **under** the kernel, which the kernel depends on. It needs its own name and rule, and it would be the first "look"
  outside.
- Lines in the new crate are counted by no guard (`leaves_map` reads `server` and `core`).
- Tests that need the presets or `derive` stay in `crates/core/tests`.
- Not tried: no crate was made, so build time, the guards' view of a new dependency and the line counts are read
  from the code, not run.
