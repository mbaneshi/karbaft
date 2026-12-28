# Two worked examples on `outbox` (2026-12-28, for sv and F). Read from `dev`'s code, not run. Nothing built.

**First fact:** a release that carries a migration takes the keep-everything way back with it. An older program
refuses a database with a migration it does not know (STORED_SHAPES rule 4), and the repaired `rollback` asks the
same. That holds even for a nullable column the old program would never look at. So: no migration in either case.

## 1. Who owns a message (a module to ask before sending)
- **Shape:** not a column on `outbox`. A new table `outbox_owner(outbox_id, owner)`, created if missing at start,
  outside the migration list. Modules already make tables this way; whether the kernel may is **F's call**.
  Holds a module name, no personal data.
- **No row = no check.** Every row v0.18.37 wrote, and any it writes after a way back, goes out as before.

| Release | Reads | Writes |
|---|---|---|
| R | asks the owner when a row is there | nothing |
| R+1 | same | the owner row, in the same transaction as the message |

- **Back from R+1 to R:** checked as before. **Back below R:** the table is ignored and the message is sent
  **without asking**. So R+1 waits until no site can go below R.
- **Tests:** a row written by v0.18.37 still goes out; R holds back a row whose owner says no.

## 2. "Stopped on purpose"
- **Shape:** no new status value (the CHECK would need the table rebuilt). Stopped = `status='failed'`,
  `body=''`, `last_error='stopped'`.

| Release | Reads | Writes |
|---|---|---|
| R | leaves such rows out of the failed list and count, or names them stopped | nothing |
| R+1 | same | the three values, only where the row is still `pending` and not leased |

- **On an older program (back to v0.18.37):** never sent (only `pending` is); retry refused (no text); the address
  is forgotten after 7 days like any failure. It **shows as a failed message** and is counted as one. Harmless.
- **Why not a `stopped` value:** an older program clears text and address only for `sent` and `failed`
  (`retention.rs`, `forget_recipients`), so a stopped customer message would be **kept for ever**.
- **Lost:** the text goes at the moment of stopping, so a stop cannot be undone.
- **Tests:** v0.18.37's retry refuses the row; its retention forgets the address; R does not count it as a failure.

**Not checked:** what `crm`'s two joins on `outbox` should show for a stopped row.
