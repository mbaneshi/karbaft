# The shop on the owner's door: a trial

Branch `claude/leave-shop-2`: `claude/leave-shop-1` (`5d69e902c`) put onto the
door's head `claude/owner-work-names` `0b0d47dac`. A trial by the door's first
user outside its author. Not for a version.

## 1. Does the shop need anything more from the server?

For **what waits** and **what is missing**: no. `WaitingCounts` (with `rights`)
and `Readiness::missing` carry both; `brief.rs`, `readiness.rs` and `app.rs` ask
every module and name none. The shop's table is already language first.

To get rid of `server/shop_facts.rs`: yes. The door does not carry the two lines
of the owner's first-steps list (first product, delivery) or the rows the
delivery check reads. On the bare door `api/onboarding.rs` and `pack.rs` still
call the file. This branch adds `sdk::SetupStep`, `Readiness::setup_steps` and
`Readiness::sample_rows`; that is the separate question for F and the founder,
in five lines in `2026-12-28-leave-shop-1.md` (its numbers are for the old head).

Lines that still name the shop in the server, about other things:
`home_links.rs`, `action.rs`, `colleagues.rs`, `pack_demo.rs`, `home.rs`, and
`status.rs` (`REQUEST_MODULES`: who takes requests, close to "what waits").

## 2. Which server lines leave (against `0b0d47dac`)

| Measure | Before | After |
|---|---|---|
| `server/shop_facts.rs` | 74 | deleted |
| Server source lines, diff | | +34 -123 |
| `SERVER_TO_MODULE_LINES` | 127 | 118 |
| Map, Shop row (lines / doors / calls) | 74 / 0 / 3 | row removed (nothing left) |
| Map, Dashboard shell (lines / doors) | 5,456 / 65 | 5,440 / 63 |
| Map, Packs and samples (doors) | 39 | 38 |
| Map, Stays: server | 7,937 | 7,936 |

## 3. What rises (none edited upwards)

- **Map, Packs and samples, lines 5,712 -> 5,714** (`pack.rs`: one call became a
  loop). `leaves_map` is red for this; the page keeps 5,712.
- **`SDK_NAMES` 98 -> 99** (`SetupStep`). `debt_guard` is red for this; the
  number stays 98.
- **Kernel lines 43,595 -> 43,621** (+26). Written as a claim file in
  `crates/core/line-budget/`, the ordinary way; remove it with the new names.
- `Stays: kernel` in the map, 21,666 -> 21,692: a row without a limit.

Numbers that fell are written down (the map, `SERVER_TO_MODULE_LINES`,
`boundary_ratchet.json`).

## 4. Where the door was awkward

1. Its module text says the server builds the setup checklist from the answers.
   The checklist (`api/onboarding.rs`) asks neither question: not `missing`, not
   the counts. A module that registers both still has no line there.
2. `Missing` has no name for a step and no "done", so it cannot be a list line;
   and it also closes public pages and refuses sales, so nothing else can be
   put into it.
3. One `readiness` per module: a second missing thing cannot be said.
4. `WaitingCounts::rights` repeats each line's `read` (the shop writes
   `shop_request:read` twice); a slip drops the line with only a log entry.
5. The caller decides about the switch itself, and there are two (stored row,
   live copy); the setup list used both.
6. A finished row cannot stay in `LEAVES.md` at zero: a row needs a file.

## The two tests that were red on the old head

Both pass on this head (`karb-module-shop`, every target green), so the bare
door was not run for them.

## Behaviour

As in the earlier note: one difference. A build without the shop, on a database
that once ran with it, no longer lists "first product" (its button led to a
screen that build does not have).

## Test results

The server suite did not run to the end: the work was stopped, and no result is claimed for it.
