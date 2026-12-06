# Kernel ledger

The kernel is the small, stable core that every site, plugin and business package builds on. It knows nothing about any one industry.

It is not designed upfront. It is extracted from real use.

**Two levels, kept apart.** The owner's content sites (wave 0) decide what belongs in the generic **CMS core**. They are all the same kind of consumer, so they can't justify **business-kernel** primitives such as money, invoices or bookings. Those wait for real businesses in later waves (A1–A7).

## Rules

- **Rule of three.** A capability is admitted only when at least three real consumers need it. Until then it lives outside the kernel.
- **One line of justification.** Each admitted primitive states what it does and why it belongs in the kernel rather than in a plugin. If that line can't be written, it isn't kernel.
- **Never break the ABI.** The public API (`/v1/...`) and event schemas change only through versioning and deprecation.
- **Size alarm.** More than about 15 primitives means application logic is leaking in.

## Admitted

| Primitive | What it does | Why it's kernel | Consumers | Admitted |
|---|---|---|---|---|

## Proposed

Primitives M1 actually needed (CMS core). Each has one consumer so far, the site settings; they are admitted when three real consumers use them.

| Primitive | What it does | Needed by | Notes |
|---|---|---|---|
| Settings registry | A Rust struct → JSON Schema with `x-label`/`x-widget` → generated dashboard form, validated, optimistic-locked | site settings (M1) | Next consumers: content types (M2), plugin settings (M3 analytics) |
| Event bus | In-process broadcast of domain events after commit | live config reload (M1) | Next: plugin hooks (M2), analytics (M3) |
| Event log | Append-only, hash-chained record of every change with before/after ([ADR 0005](docs/adr/0005-event-log.md)) | settings updates (M1) | Replaces the old `audit` table; `ground audit verify` |
| Commands + Policy | Every action is a typed Command checked by a deny-by-default Policy, with agent autonomy levels ([ADR 0006](docs/adr/0006-commands.md)) | `settings.update` (M1) | Seed of the MCP server; `GET /v1/commands` |
| Auth / session | argon2id passwords, opaque session cookie whose token is stored only as a hash | dashboard login (M1) | Phone + OTP joins in M4 |
| Ctx (Clock, IdGen) | Time and ids reach code only through a context, never globals | every write (M1) | Makes tests deterministic; no single-site assumptions |
| Persian text | `normalize_on_save` (ي/ك only) and `search_key` ([ADR 0004](docs/adr/0004-persian-text.md)) | settings strings (M1) | First search consumer: content (M2) |
