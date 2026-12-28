# Three doors the content plan lacks

For F, before anything is built. Read on `dev` `67052936f` with the week plan's move on top (`claude/leave-content-1-on-dev`, #1461: the week plan moves to its module). What is left of the row "Content plan" in the server: 221 lines, 9 closed names. This page asks for **one** new name on `Tx`, **no** door for the bot, and **one** choice about the send.

| What is missing | Left because of it | Proposal |
|---|---|---|
| 1. An event logged with its values | `content_plan.rs`, 157 lines | a new name, one that several rows need |
| 2. Whether the site has a bot | one field of one answer | no door: the screen can already ask |
| 3. A send made once, in the background | `content_deliver.rs`, 64 lines | F chooses between three |

## 1. An event logged with its values

**Today.** `Tx::audit` logs field names only. The plan's three events hold values: `created` (post, channel, day), `moved` (day before and after), `cancelled` (what was taken out). A test holds them (`adding_moving_and_cancelling_leave_their_events`). None is personal.

**Who else needs it.** In the server: the morning brief, a colleague's alerts, the studio's export, the engine's alarms, the SMS alarm. In the kernel: members and plans (`docs/lists/doors-members-and-plans.tsv` on the branch `steward`).

**Proposal.** One method beside `audit`, for example `tx.audit_values(ctx, event, before, after, allow)`:

- `allow` is a fixed list in the module's code: only these keys keep their value, every other changed field is logged by name. That is what `eventlog::safe_payload` does for entities today (`Entity::AUDIT_VALUES`), so the kernel gets no second rule about personal data.
- It counts as an event for `Tx::commit`, like `audit`.

**One difference to decide.** `safe_payload` gives no list of changed names for a removal; `content_plan.cancelled` has one today. Either the plan's log loses that list from then on, or the method keeps it. Old rows stay as they are.

**Not proposed:** making the plan an entity. It would log by itself, but `moved` and `cancelled` would become `updated` and `deleted`, and the table would change its shape.

**What falls:** `content_plan.rs` whole: its 157 lines and the 6 names only it uses (`Commands`, `WriteTx`, `begin_write_in`, `NewEvent`, `append`, `ModuleRegistry`). The site's day is open already (`sdk::zone_in`).

## 2. Whether the site has a bot

**Today.** `content.plan.week` answers `bot: true/false` from `config.bale`; one screen reads it, to say that no bot is set up.

**Proposal: no door.** `GET /v1/site` already says `bale_bot`, from the same place, and the dashboard has the call (`siteInfo`). The screen reads it there and the field leaves the command's answer. The answer of a command is a contract, so the screen changes first and the field goes a version later.

**When a door would be right:** when a module's *decision* depends on it, not a sentence on a screen. Booking has such a case for SMS, and it is answered on a connection (`sdk::messages_go_out`). A question about Bale would belong beside it.

## 3. A send made once, in the background

**Today.** `content.publication.claim` takes one queued send and marks it `sending`; the server calls the messenger once; `content.publication.finish` writes `sent`, `refused` or `unclear`. Nothing is sent again by itself, because customers read the channel. The two commands are the module's; the server holds only the loop and the call.

**Why not the outbox as it is.** It promises *at least* once: it tries again when a provider is down, and when a run ends before the result is written.

| | What it is | For | Against |
|---|---|---|---|
| **A** | the outbox learns "once" | one sender for everything | a new stored mark: a migration, which is stopped now, and two versions (FD-72) |
| **B** | a module declares its two commands, the kernel makes the call between them: `SendOnce { claim, finish }` | nothing new is stored; no module ever holds a messenger; the loop is the one of today | one more name, one more way to register; the 64 lines move into the kernel, they don't vanish |
| **C** | it stays in the server | costs nothing | the row never reaches zero, and the server keeps naming two of the module's commands |

**Advice: C until a second module needs it, then B.** One user is thin for a lasting name. The signed notices (`notice_deliver.rs` on `claude/tender-tesla-k25k7k-notices`, not in `dev`) have the same claim, call, finish, but call an address over HTTPS, so they would share the loop and not the call. A only if the outbox gets a new column for another reason.

## Found on the way: a Bale message may go out twice

Read in the code, not tried. When an SMS provider doesn't answer in time, the outbox stops and records "not known" (`22c9be81b`, 27 December). Bale was not part of that change: `providers/bale` still reports a timeout as `Unavailable`, "worth a retry", so the outbox sends the message again though the first may have arrived. Content is not touched: it treats both as `unclear`. The repair is small (a timeout or a cut-off answer becomes `Unknown`, no connection at all stays `Unavailable`), but it changes what an owner gets when Bale is slow, so it is a piece of its own.

## Questions for F

1. Is `audit_values` with a fixed list the name the other rows need too, and does a removal keep its list of names?
2. Is "no door" right for the bot?
3. The send: C for now, or B at once?
