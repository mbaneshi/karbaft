# The morning brief: what a module would miss

Read on `claude/settings-group` (eb2f075e9). Nothing has moved, and 5 has said
not now: too much is missing and no owner module is chosen. "Also waits" comes
from searching the files of the two rows for the same calls, not from a full read.

What would move: group `brief` (the stored name stays), `server/brief.rs`,
`server/api/brief.rs`, the `brief.send` job. `proactive.rs` is not counted.

Already there, so not missing: queueing a message (`sdk::outbox::enqueue`) and
telling the owner (`sdk::notify`). The first list said otherwise.

| Missing for a module | Notices and inbox | Agent and brief (besides the brief) |
|---|---|---|
| Writing an event that belongs to no record | `core/inbox.rs` writes one | `engine_alerts.rs`, `core/bot_link.rs` write one |
| The owner's linked Bale chat and SMS number | not found (`core/notify.rs` reads its own settings) | not found |
| A count of every inbox source and each module's waiting counts | the inbox is the source itself | not found |
| The site's base address | not found | `api/bot.rs` |
| Whether messenger and SMS are set up | `core/notify.rs` asks | not found |
| Reading `event_log`, `outbox`, `users`, `roles` through the kernel | `core/inbox.rs` (`event_log`), `sms_alarm.rs` (`event_log`) | `engine_alerts.rs` (`event_log`, `outbox`) |

For F: the first and the last are the two that more than one row waits for.

The brief's own, no other row found: a named read of its channel for the home
overview, and its wrapper around `outbox.send` (it drops stale briefs first),
which must not move unchanged.
