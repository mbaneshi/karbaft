# Parking lot

New ideas land here the moment they appear: recorded, not built. Something moves out of this file only when it becomes the current rung of the build ladder (see [`VISION.md`](VISION.md)).

| Date | Idea | Why it's interesting |
|---|---|---|
| 2026-12-06 | WASM plugin runtime (e.g. extism) | Plugins in any language, installed at runtime. Compile-time crate plugins cover our needs until a third party wants to write one. |
| 2026-12-06 | Kanidm as identity provider (OIDC/SSO) | Adopt when the first adopted tool needs single sign-on. |
| 2026-12-06 | Bulk-move the owner's remaining sites (dideeno, mbaneshi, iranmaam and the rest) onto `karb`: importers for MDX and Directus content, redirects | Partly un-parked: rah-andaz, farzanica, filetransfer and webcad join as proof consumers in order ([ADR 0018](docs/adr/0018-own-infra-cost.md), amended). The rest wait until their modules exist; server moves cut cost meanwhile. |
| 2026-12-06 | Sign or HMAC the event-log head with a key held outside the DB | Closes the full-rewrite and tail-truncation gap in ADR 0005; until then operators anchor the head printed by `karb audit verify`. |
| 2026-12-06 | Lead retention purge job: delete leads older than `RETENTION_DAYS` (730) | Waits for the Phase W scheduler (S1-R3). Must also deal with lead PII inside the hash-chained `event_log` (before/after) and the `revisions` of deleted leads, or the purge is cosmetic. |
| 2026-12-06 | Shared platform Bale bot across sites | Per-site `getUpdates` polling consumes other sites' updates, so one bot token can serve one site only (S1-R4). Route updates through the control plane in S3/S5. |
| 2026-12-06 | ALTCHA proof-of-work on public forms (self-hosted) | Moved from the wave-0 spec to Phase W (S1-R5); today a honeypot plus 5 submissions per IP per 10 minutes. |
| 2026-12-06 | Server-side Jalali dates on the blog listing | Posts store ISO dates; the public blog should show Jalali dates rendered on the server, not in the browser. |
| 2026-12-07 | Owner chat with the agent over Bale | S2 builds the dashboard chat panel only (S2-R6). Bale chat comes after Phase S. |
| 2026-12-07 | Per-skill agent autonomy | S2 queues every agent write into a changeset (S2-R2). Autonomy per skill needs skills as data, which is Phase W. |
| 2026-12-07 | Agent conversations on the Party timeline | Conversations live in deletable `agent_message` rows plus a metadata-only `agent.turn` event (S2-R4). Backfill once Party exists in Phase W. |
| 2026-12-07 | Provider gateway with metering and caps | S2 calls AvalAI directly with the site's own key (S2-R1). The gateway belongs to the control plane (S3/S5) and speaks the same protocol. |
| 2026-12-07 | Transaction-threaded changeset apply | Approval runs commands one by one (S2-R3), so a write landing mid-apply can leave status `partial`. Thread one transaction through `Commands::run` later. |

## Pluggable database for customer data (2026-12-08, FD-24)
A config-selected second engine (e.g. Postgres) for a customer site. Parked: each customer keeps its own SQLite; the control room (box 2) may use Postgres on its own without the engine supporting it. **Returns when** one real customer outgrows a single SQLite file (the ERP stage). Until then all SQL stays behind the stores.

## Sign-in codes in Bale, by opt-in (2026-12-13, FD-46)
A member who has proved their number by SMS presses Start on the bot and gets later codes in Bale, free. Designed in `docs/superpowers/specs/2026-12-13-bale-code-channel-design.md`. Parked: the founder chose SMS for now; building it means opening the platform bot to the public for two commands and adding a credential between the hub and each site; and Bale's documentation leaves open whether a free bot's message reaches someone who has been silent. **Returns when** Bale messages to members are wanted (site ready, trial reminders). Start with probe (d) in `docs/runbooks/bale-hub-live-probe.md`.
