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
3. **"Same answer on every machine": held by rounding and a test, no library** (`core/tests/edge.rs`, F's three rules).
   A verdict is given on the ratio rounded down to two decimals (`reads`); no pair of greys and no preset's veil verdict
   stands near enough the threshold for a last bit to move it; what is stored is the typed number, byte for byte.
   **Not covered:** an arbitrary pair of colours could still stand on the edge (not all 2^48 pairs were tried), and
   rounding alone only moves an edge. The existing comparisons in `derive.rs` are untouched.
4. The guard reads text. It cannot see what a dependency does, nor whether something is a "business rule".
5. Not moved: CSS writing.

## Part B with the crate (estimate, not built)
The refusal stays in the kernel: about 75 more lines in the look row (about 18,800, still under today's 18,840), and
the kernel's circle still rises (17,942 to about 18,048): the crate does not change that.

## The other pieces that want this row (engine-spec, 2026-12-28; counted and read, no code)
Lines of the row's own files, from the map's start `67052936f` to each head. `style_labels.rs` is new and is counted here.

| Piece | Row lines | Pure, could stand in the crate | Stays in kernel or server | Why it stays |
|---|---|---|---|---|
| Line A `01ed37cf2` | +783 | about 200: shadow, underline, rail and sequence CSS | about 580: `text_fill_css` (122), block list, step words, page tools | they read `PageDoc`/`Node`, the database, or hold words a person reads |
| Drift `775982ebc`, beyond line A | +260 (by difference) | none without changing it | all: `Room` and the walk (`drift_uses`, `drift_node`) | the walk reads blocks; `Room` is built on `SpaceStep`, which stays with `theme/scale.rs` |
| Form fields `d699d31ed`, beyond line A | +17 | none | +17 | page and form code |
| Page weight `1539f18b1` | +474 (no row today) | about 355: `weigh`, `judge`, types, reading of tags | about 120: the warning's text (61), upload sizes (50) | words a person reads; the database. Its author counts 420 to the crate, with the text |
| My measures (already in the trial's count) | +550 without the crate | all but the walk and colour lookup | 89 | they read the page and the look |
| Part B, the refusal (built on `claude/unreadable-not-saved-look`) | +74, and 2 doors (87 to 89) | none | 74 | it refuses a save |

**The one number on each side**, all of the above in (estimates; nothing was merged or built together):

- **With the crate: about 19,770** (+930 over today's 18,840).
- **Without it: about 21,000** (+2,160).

The crate takes about 1,200 lines off the growth. **It does not stop the row from growing:** with everything in, the row
is above today's number either way. The about 200 lines of CSS writing were picked by their signatures, not moved.

Part B, prepared, not for merging: the kernel's circle rises 17,942 to 18,048; `Stays: kernel` +31 (the hook in
`entity/mod.rs`). The dashboard now words the three refusals in fa, en and pt. **FD-84's one click is built** (dashboard): the box shows the refusal with a button, the strong veil or remove
the picture; checked in a browser at 360 and 1280. To correct: the editor's note under a box with a picture still
says the veil guarantees readability, which the soft veil does not.
Not run for this head: the full server tests (they wait
for the final place) and the browser test suite.

## Could the lines that stay be born outside the kernel and the server? (read, nothing built)
**Where "outside" is.** `crates/modules/blocks` is not it: it is a module (can be switched off) holding the block
catalogue's data, and `LEAVES.md` sends the page builder to a **shared program**. No such crate exists. It would use
`karb-core`; the server would use it; neither the kernel nor it could call the server.

| Piece | Could be born there | Needs these names (outside `core::sdk` = a door) | Can't, because |
|---|---|---|---|
| Shadow, underline, rail, sequence CSS (206) | today, in `karb-look` | none: step names and selectors in, CSS out | – |
| The warning's text (61) | today, once the new crate exists | `sdk::Lang`, `sdk::jalali`, `karb_look::finding`, the pure `Weight` | the upload sizes beside it need the database and `storage::media::pick` (not in the SDK): server |
| `text_fill_css` (122) | yes, with doors | `site::{PageDoc, Block, Surface, Band}`, `site::theme::ThemeSettings`, `theme::{derive, Input, Mode}` | – |
| Drift's walk, glow on shadow | only with `StyleUse` | `site::{PageDoc, Section, Block, Style}`, `theme::scale::{SpaceStep, Hover}` | they return `StyleUse`, a type of `server/style.rs` with some 30 uses elsewhere in the server: it has to move first |
| Page tools: the changes they compute | yes, with doors | `site::{Page, Block, is_container}`, `site::change::{ChangeOp, apply}` | the command and its database part need `AppState`: server |
| Step words and step enums | no | – | the kernel's page type itself asks them (`site/node.rs`) |
| Block list and its boot check | no | – | the kernel's install checks it (`site/blocks.rs`) |
| The refusal (74) | no | – | the kernel's save of a page calls it |

**Answer.** About 270 lines (the CSS writers and the warning's text) could be born outside without a new door. The page
walks could be born outside only by opening doors on the page's types, which moves lines and leaves the row's other
number up: by the map's own rule that is a move in name only. For the rest the order is: **first the page's type (and
`StyleUse`), then the pieces.** And the shared-program crate has to exist, with its doors counted, before anything is
born in it: today `leaves_map` reads only `server`, `core` and `look`.
