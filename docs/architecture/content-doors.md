# Three doors the content plan lacks

**F has answered (28 December): 1 yes, with a condition; 2 no door; 3 C for now.** The answers stand in each part. The name in 1 waits for the founder, with three others.

Written for F before anything was built. Read on `dev` `67052936f` with the week plan's move on top (`claude/leave-content-1-on-dev`, #1461: the week plan moves to its module). What is left of the row "Content plan" in the server: 221 lines, 9 closed names. This page asks for **one** new name on `Tx`, **no** door for the bot, and **one** choice about the send.

| What is missing | Left because of it | Proposal |
|---|---|---|
| 1. An event logged with its values | `content_plan.rs`, 157 lines | a new name, one that several rows need |
| 2. Whether the site has a bot | one field of one answer | no door: the screen can already ask |
| 3. A send made once, in the background | `content_deliver.rs`, 64 lines | F chooses between three |

## 1. An event logged with its values

**Today.** `Tx::audit` logs field names only. The plan's three events hold values: `created` (post, channel, day), `moved` (day before and after), `cancelled` (what was taken out). A test holds them (`adding_moving_and_cancelling_leave_their_events`). None is personal.

**Who else needs it.** In the server: the morning brief, a colleague's alerts, the studio's export, the engine's alarms, the SMS alarm. In the kernel: members and plans (`docs/lists/doors-members-and-plans.tsv` on the branch `steward`).

**The name:** `tx.audit_values(ctx, audit, before, after, words)`, beside `audit`. Ready on `claude/audit-values`, without a caller.

- **F's condition:** a list of allowed keys isn't enough, because an allowed key can carry free text. So a text value is kept only if it is an id, a day (`2026-12-28`) or one of `words`, which stand in the module's code. Numbers, yes/no and null are free. Lists and nested values are not.
- `audit.changed` is the list of allowed keys, so there is no second list. A removal keeps its list of names, as F asked.
- **Anything else is refused:** the command fails and nothing of it stays, as with `Tx::commit`. The error names the key, never the value.
- It counts as an event for `Tx::commit`, like `audit`.

### Two things F has to see again

**a. The same rule for `Entity::AUDIT_VALUES` breaks things as it stands.** I have not touched it. Today those lists hold free text on purpose:

| What would happen | Where |
|---|---|
| the check "a piece version is never edited" compares before and after **in the log**; without the text both look the same and it lets an edit through | `core/src/site/library.rs`, `on_updated` |
| Daftar shows an entity's field, and its history, only if it is on that list; titles and names would turn into dots or stand empty | `daftar/src/catalogue.rs`, `history.rs` |
| fleet reads an old value back out of the log | `fleet/src/lib.rs`, `on_updated` |

About 150 of the listed fields hold text, by a rough count over 34 entities and settings; some of them are ids and days and would pass. The list has two jobs: what the log keeps, and what Daftar shows. **Proposal:** first separate the two, then a rule for the log, and until then the new method has the strict rule alone. Which of the fields are personal (a business's `phone`, `address`, `notes` in crm are on the list) is worth a look of its own, before the rule.

**b. A moment in time is neither an id nor a day.** Two of the five named users log one: the morning brief (`until`) and the SMS alarm (`since`). As worded, the rule refuses them. I kept the wording. Either a moment joins the days (it says as little about a person), or those two log it differently.

**Not proposed:** making the plan an entity. It would log by itself, but `moved` and `cancelled` would become `updated` and `deleted`, and the table would change its shape.

**What falls:** `content_plan.rs` whole: its 157 lines and the 6 names only it uses (`Commands`, `WriteTx`, `begin_write_in`, `NewEvent`, `append`, `ModuleRegistry`). The site's day is open already (`sdk::zone_in`).

## 2. Whether the site has a bot

**Today.** `content.plan.week` answers `bot: true/false` from `config.bale`; one screen reads it, to say that no bot is set up.

**F: no door.** `GET /v1/site/info` already says `bale_bot`, from the same place, and the dashboard has the call (`siteInfo`). The screen reads it there and the field leaves the command's answer. The answer of a command is a contract, so the screen changes first and the field goes a version later. The screen's part is ready for 13 on `claude/plan-asks-the-site-for-its-bot`.

**When a door would be right:** when a module's *decision* depends on it, not a sentence on a screen. Booking has such a case for SMS, and it is answered on a connection (`sdk::messages_go_out`). A question about Bale would belong beside it.

## 3. A send made once, in the background

**Today.** `content.publication.claim` takes one queued send and marks it `sending`; the server calls the messenger once; `content.publication.finish` writes `sent`, `refused` or `unclear`. Nothing is sent again by itself, because customers read the channel. The two commands are the module's; the server holds only the loop and the call.

**Why not the outbox as it is.** It promises *at least* once: it tries again when a provider is down, and when a run ends before the result is written.

| | What it is | For | Against |
|---|---|---|---|
| **A** | the outbox learns "once" | one sender for everything | a new stored mark: a migration, which is stopped now, and two versions (FD-72) |
| **B** | a module declares its two commands, the kernel makes the call between them: `SendOnce { claim, finish }` | nothing new is stored; no module ever holds a messenger; the loop is the one of today | one more name, one more way to register; the 64 lines move into the kernel, they don't vanish |
| **C** | it stays in the server | costs nothing | the row never reaches zero, and the server keeps naming two of the module's commands |

**F: C for now. When the second user comes (signed notices), ask again; F then leans towards A, not B: "once" as a property of the message in the one queue.**

My advice had been C, then B. One user is thin for a lasting name. The signed notices (`notice_deliver.rs` on `claude/tender-tesla-k25k7k-notices`, not in `dev`) have the same claim, call, finish, but call an address over HTTPS, so they would share the loop and not the call. A only if the outbox gets a new column for another reason.

## Found on the way: a Bale message could go out twice

Repaired in #1463 (a Bale message without an answer is not sent again), a draft. It waits for the founder, because the owner sees something else afterwards.
