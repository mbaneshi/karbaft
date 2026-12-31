# The assistant's own tables through the kernel, by use (31 December 2026)

Old program beside new, made-up data, a stand-in model on the same machine (no real provider). **All 43 steps gave the same result.**

| | Commit | Target folder | SHA-256 of `karb` |
|---|---|---|---|
| old | `c87c124a2` | `tgt-old` | `7a919af4a460a145061110f5f65830165b1fb0a7aafa13c52c7d47510d2a33c9` |
| new | `eee4bf586` | `tgt-new` | `6395b77b38e73d2d374f29687d2f54c153bfd79376c5c807c692e6c153e2390e` |

Debug builds, default features. Old is the merge base of the two: `6b7ac1d96` is not an ancestor of `eee4bf586`, so it was not used.

Compared after each step: the answers; what the model was asked; the assistant's, engine's, proposal, FAQ and event log tables without times and hashes, ids renumbered; at the end, the schema.

| Pressed | Result, the same on both |
|---|---|
| A talk, a second turn, that turn sent again | Answered; the resend gave the same answer. |
| Two messages at once in one talk | Both answered; the history holds each with its reply, in order. |
| Assistant proposals: approve, approve again, then refuse it | Approved once; the later presses answer `approval.decided`. |
| Refuse, refuse again, then approve | Refused once; the later presses answer `approval.decided`. |
| Two approvals at once | One approved, one `approval.decided`. |
| Approve after expiry | `approval.expired`. |
| Agents paused | A talk answers `agent.paused`; released after. |
| Engine agent run: approval given, refused, lapsed, pressed twice, twice at once | One decision each; the run ends. |
| Budget used up, on an engine agent run | The run ends `over_budget` with no model call; a raise leaves it so; the next run works. |
| Killed mid-turn (assistant), then restarted | The same turn is taken up after the lease and finishes. |
| Killed in the model call (engine run), then restarted | The run is taken up, parks, is approved and ends. |
| Old program on the file the new one wrote | Opens it, lists the talks, talks, proposes and approves; `karb audit verify` passes (237 events). |

The assistant's turns were not used to press the budget: the engine's money limits apply to engine runs, by the run's kind, in both.

Approvals were made to lapse by setting the expiry time in the database.

## Withdrawal of an out-of-date brief

The same two builds, a stand-in Bale on the same machine. A brief was queued, then the day was turned by moving the site's time zone forward.

| The brief when the day turns | Old | New |
|---|---|---|
| Being sent | Removed, though it arrived | Kept, then shows as sent |
| Waiting to retry, or left mid-send by a restart | Removed at once | Kept by that pass, removed by one about two minutes later; never sent |
| Failed | Text removed; "send again" refused | The same |
| Sent | Text removed | The same |

What a person sees differently: a brief that is on its way when the day turns now stays in the messages and shows as sent, where before it disappeared although it had arrived.

"Being sent" was made with a second process on the same data, the first one still waiting for the messenger.
