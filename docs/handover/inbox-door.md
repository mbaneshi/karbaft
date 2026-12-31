# read.inbox, and Notices as a shared program

`/v1/inbox` and `/v1/outbox/failures` are now two addresses of `crates/notices`
(`karb-notices`, id `notices`): always built in, on `karb_core::sdk` only, named
by the server in the build list alone. `api/inbox.rs` and `api/outbox.rs` are gone.

**The door:** `read.inbox(&req)`. `Asked` (`core/asked.rs`, not exported) lets a
`Request` hand its caller's context to the kernel without the module holding it.
`InboxView` and `Waits` moved to `inbox_item.rs` so no kernel circle closes.
`outbox::not_gone_out` takes the same kind of asker.

**For the kernel's reader:**

- New: `Who::Staff` (any person signed in, no right asked), `Request::holds_inbox`,
  `Read::inbox`.
- An address under `/v1` now receives the query of its request. It never did
  before, here or on `dev`.
- `?limit=` that is no number: 422 where it was 400.
- The outbox list is now sent `no-store`.

**LEAVES.md:** the row "Notices and inbox" is gone. `core/asked.rs`,
`core/inbox.rs` and `core/notify.rs` stay in the kernel and
`server/sms_alarm.rs` in the server, so both "Stays" numbers rise.

**Tests changed:** `addresses.rs` names the one `Who::Staff` address;
`command_list.rs` names the new built-in part; `operator_home.rs` asks the whole
site for the inbox; `role_reads.rs` and `views.rs` also read the two addresses
from the crate. One test added, for the limit.

**Only a note:** the agent will want the inbox from a command's `Db::read`, which
holds none today.

## After F and F2 read `470cba183` (both yes)

- A query that cannot be read is now refused (422) on every address, not taken
  as none. With `BTreeMap<String, String>` no input found so far fails to read,
  so no test sends one.
- One closed test: `read.inbox` and `not_gone_out` are called by
  `crates/notices` alone, `Who::Staff` has `/v1/inbox` alone, and the failed
  messages are asked of `Who::Person(["outbox:retry"])`.
- `core/inbox.rs`, `notify.rs` and `asked.rs` stand under "Stays: kernel".
- Addresses under this handler that receive their query for the first time:
  `public` (robots, rss, sitemap) and `crm` (two). None reads it.
- Our dashboard asks `/v1/outbox/failures?limit=` with a number. Other callers
  were not looked for.
