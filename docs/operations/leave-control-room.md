# Control room leaves the server: the doors, and the first step

**Status, 28 December 2026, after the founder's decision of 18:03: the table is done and the work has stopped.** The first step was already written when the word came. It is kept, not handed over and not to be joined: `169d53c4320cc72c4ff34b1d1e1729fe25574617` on `claude/exciting-newton-f1f1xz`, one commit on `8cd97d6ab`. Its full run was stopped half-way: 357 groups had passed, the four `fleet` test files among them, and none had failed; the rest was not run. When the queue is short again it needs that run whole, then a second session's.

Row "Control room" of [`LEAVES.md`](../architecture/LEAVES.md), counted on `train/v0.18.47` `8cd97d6ab`: 2,616 lines, 23 doors, 8 calls. It goes to the `fleet` module. The list is a lower bound: names reached through methods are not seen.

```bash
LEAVES_ROW="Control room" cargo test -p karb-core --test leaves_map -- --nocapture
```

## The 23 doors

| Where it ends | Doors | Names | What it takes |
|---|---|---|---|
| **Closed by the first step, kept on its branch** | 10 | `supervise_on`; `SmsSender`, `CapabilityError`, `brand: current`; `LINE_FA`, `LINE_AR`, `LINE_EN`, `LINE_PT`, `INTAKE_HEADER`, `INTAKE_DISCARDED` | no new kernel name, see below |
| The server answering a visitor at `/demo/<trade>` | 4 | `public: base_ctx`, `fallback`, `not_found`, `server_error` | a module's `PublicPage` draws a page or says "not found"; this door also sends the visitor on to the demo, so either the server keeps the answer and the control room only decides, or `PublicPage` learns to redirect |
| The server answering a signed-in person at `/v1/fleet/*` | 3 | `CurrentUser`, `Decision`, `Problem` | the server checks who asks and hands plain values over, as `api/visits.rs` does for visitor numbers. `Problem` also stands once in the check-in. A module has no signed-in routes of its own |
| Asks for a kernel name | 4 | `to_db`, `SettingsGroup`, `ControlRoomConfig`, `FleetHost` | `to_db`: the stored form of a time, already asked of `F` in `visitor-numbers.md`. `SettingsGroup`: the trait that `ModuleBuilder::settings` wants. The other two: a module reading its own part of the site's config |
| The live list of changes | 1 | `events: Event` | the poller acts at once when a person accepts a request. The server can hand it the ids of changed requests; no name needed |
| Closes last | 1 | `AppState` | falls when the rows above are done: database, clock, ids, commands, settings, maintenance |

None of the 23 is only another spelling of something `core::sdk` hands out.

## The first step (on its branch, not in `dev`)

| What | Doors | How |
|---|---|---|
| The server starts the two background tasks | 1 | `poller` and `demo_checker` give back a name and the work; `app.rs` puts them on the task board |
| The text to a new site's owner | 3 | the control room says what it needs (`OwnerText`: whose name, can it send, send). `app.rs` answers with the site's SMS providers and brand |
| What a sample site says about itself | 6 | the four lines and the answer header stand in `karb-fleet-proto` (`sample.rs`), the contract two programs already share. `sample_site.rs` gives them out under the same names |

Counted after it: **doors 23 to 13, lines 2,616 to 2,614, calls 8 to 6.** "Packs and samples" falls to 5,703 lines and 33 calls, "Page builder and look" to 243 calls. "Stays: server", which has no limit, grows by 30 lines: the sender of the text and the start of the tasks now stand there.

To stay under the old number of lines, three things that stood twice stand once: the system acting with one permission, the "not found" answer of `/v1/fleet/*`, and the list of the four sample lines.

**Unchanged:** what is stored, the texts, the names of the tasks, and what the host agent sends and gets back: no type, signature or path of the protocol was touched, `sample.rs` is a new file beside them. In the tests only the way of calling changed (`fleet_jobs.rs`), no expectation.

**For the reader of licences:** `karb-fleet-proto` is Apache-2.0 and the server AGPL-3.0, so these six short texts now stand in the more open one.

## Next, without a new kernel name

1. `/v1/fleet/*`: the server keeps session and permission, the control room gets plain values. Closes `CurrentUser` and `Decision`; `Problem` when the check-in follows.
2. `/demo/<trade>`: the control room decides, the server answers. Closes four.
3. The ids of changed requests handed in. Closes `Event`.
