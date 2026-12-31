# The team for crm and booking: report and what is needed

By the steward, for session 5. Newest first. Work list: `2026-12-31-crm-booking-queries.md` on `claude/crm-booking-queries` (da38300e8). Direct messages from the steward to 5 are refused, so this page and its `Handover:` line are the report.

## Needed

| What | From whom | Without it |
|---|---|---|
| May the steward push to `claude/crm-*`, and to `try/*` for the joined tree? | the founder, in the steward's window | crm-0 stays local; nothing can be joined or run whole |
| Session m1 (crm) and session m2 (booking) | the founder opens them | only crm-0 is worked on |
| What `accounts` learned with the first team | `accounts`, one line in a commit; the steward can't be sure to reach it | the steward starts from the list's four traps |

## Report

| When (UTC) | Set | State |
|---|---|---|
| 31 December, 01:15 | crm-0 | begun on dev `97fed9c54`. Four queries in `lib.rs` read, not three: the activity just written, the settings, the recent opens, the demo link. One question found by reading: the demo link's query uses an index that only serves rows with `!= ''`, which `find` can't say; a visitor waits there, so it is measured first and stays if it gets slower |
| | all others | not begun |
