# The next two modules by this way

By `accounts`, 28 December. No code. Counted by the guard's own definitions on
`claude/leads-without-sql`; the hooks were read, not run.

**In short:** `redirects`, then `seo`. Neither needs a new SDK name. Both need
new kernel lines: **the 395 lines do not carry them.** And before a second
module: today's `RecordHook` fully serves **none** of the 19 types still on the
old hook.

## What the 19 old-hook types take from the connection

| Type (module) | Reads records or settings | Writes a record | Own side rows | Else |
|---|---|---|---|---|
| `Composition` (kernel) | yes | | | |
| `Alias` (aliases) | yes | | | |
| `RedirectRule` (redirects) | yes | | | |
| `SeoMeta` (seo) | yes | | | |
| `SeoSite` (seo) | yes | | | |
| `Request` (shop) | yes | | | tells the owner |
| `Order` (shop) | yes | yes, its own row | a number counter | tells the owner; language; country, currency |
| `PaymentClaim` (shop) | yes | yes, its own row and the order | | tells the owner |
| `Lease` (charges) | yes | yes, its own row | | |
| `Contact` (crm) | | yes, a business | | |
| `OfferReply` (crm) | yes | yes, replies (also removes one) | | the site's day |
| `Demo` (fleet) | yes | yes, its own row | a check table | |
| `Opportunity` (crm) | | | stage history, next step | |
| `OutreachDraft` (crm) | | | takes a seal; follow-up marks | |
| `OutreachSettings` (crm) | | | takes a seal | |
| `Thread` (channels) | | | takes a seal | |
| `Message` (channels) | | | takes a seal | |
| `Booking` (appointments) | | | occupancy | timers |
| `Source` (knowledge) | | | a full-text index | |

Counted: reading 11; writing a record 6; own side rows 9; telling the owner 3;
language 1; timers 1. Most want something else than the handle gives, so by 5's
rule **the hook's shape is looked at once on paper**. The order that unblocks
most with least:

1. Read the module's own records: enough for `Alias`, `RedirectRule`,
   `SeoMeta`, `SeoSite`, and with `tell_owner` for `Request`.
2. Write the row being created, before it is committed (6 types).
3. Own side rows, including "take one once" for the seals. `SideTable` has no
   delete and one text key: it does not carry the seals as they are.

## The two modules

| | `redirects` | `seo` |
|---|---|---|
| Raw queries | 1 | 6 |
| SQLite-only lines | 0 | 0 |
| Storage types named | 7 | 9 |
| Old-hook types that fall | 1 | 2 |
| Tables of its own, DDL, triggers | none seen | none seen |

Together: raw queries 363 → 356, storage types 292 → 276, old hooks 19 → 16.

**Every query has a word already.** All rules, all metas, the tags
`ORDER BY created_at, id`: `find` (its default order, ties by `id`). The count
of organisation rows: `count`. No new SDK name: `Find`, `Records`, `Read` are
exported.

**What is missing, both in the kernel:**

- `RecordHook::records()`. It was left out because no hook needed it.
- A read for the public pages. `lookup`, `inject` and `noindex_keys` are handed
  a pool, and a `Read` begun from a pool holds **no** records.

Neither is built, so neither is measured. About 3 lines of the 398 are unused.

**One shared way, not a copy.** `follow_up.rs` has a `Store` trait and a macro
so that `Tx` and `Read` share a way. These two modules would need the same over
the hook and `Read`. The kernel should give it once.

## Why not the smaller ones first

`aliases` (2 queries) and `work` (1) each keep a unique index on a field inside
`data`. Without SQL the record must be able to declare a unique field: a new
declaration, more than the two above need.
