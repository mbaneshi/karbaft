# Foundation and dual-track report: Minimum Viable Foundation + Maximum Speed to Market

**Date:** 2026-12-18 · **Status:** report and recommendations; nothing here authorises runtime changes. **Code read:** latest `dev` at `356b01c` (read-only); the commercial baseline remains tag `v0.18.10`.
**Philosophy (founder, proposed for the ledger):** *Global by design. Local by execution. Autonomous by evolution.*
**Sources:** `docs/architecture/2026-12-18-foundation-audit-a.md` and `-b.md`; `data/platform/foundation/` (30 primitives, 34 invariants, 16 reversibility decisions, 57 fitness functions, 27 debt items); `data/platform/gaps.csv` (185 gaps, with `layer` G1–G5 and `gate`); `docs/business/2026-12-18-first-commercial-loop-readiness.md`.
**Labels:** **F** = fact (seen in code, test or ADR) · **H** = hypothesis · **R** = recommendation.

## 1. What is already fundamentally correct (keep it; don't redesign)
- **F:** one mutation path, `Commands::run`, with Policy; a hash-chained, append-only event log that stores no personal values.
- **F:** agents bounded in code: an agent never decides a changeset; approved actions run as the approving human.
- **F:** one SQLite and one process per business, giving strong isolation.
- **F:** the engine's durable runs (fenced leases, a replayed journal, exactly-once effects) and the transactional outbox.
- **F:** provider traits with failover and contract suites; the wallet in rial, which cannot be overspent.
- **F:** settings as one Rust struct; the language layer's save rule; knowledge built as a module, not in the kernel.
- **F:** CI holds the line on architecture rules: the kernel line budget (F20), module dependencies (F22), the H0 safety tests and the conformance suite.

## 2. What is fundamentally missing
- **F:** a durable, versioned **integration-event contract** between modules (FD-56(1)). The audit log cannot replay values, since K6 stores field names only.
- **F:** an **entity schema evolution** rule. Entity JSON has no version, and an update drops fields the type no longer declares.
- **F:** an **owner principal** for engine runs (the owner is `Actor::system()` today) and a **requester** on approvals.
- **F:** **Party**: one person spread across four records (user, booking provider, CRM contact, visitor).
- **F:** roles beyond admin, and staff invitations.
- **F:** a **feature-set registry**: build features, `modules/all`, the host-ops strings and `features.csv` are four unlinked lists.
- **F:** contract snapshots for events and the `/v1` schemas.

## 3. Implemented but disconnected
- **F:** the engine has no production run and no role.
- **F:** knowledge retrieval is never called; the assistant reads the `brain` settings instead.
- **F:** the engine's `skills` field is loaded and ignored.
- **F:** modules don't consume each other's events: a lead never becomes a contact.
- **F:** the outreach queue (S4, #494) and the demo tracking link (S3, #472) are merged but **in no release**.
- **F:** there are three approval queues, and no dashboard screen for engine approvals.
- **F:** the FAQ block doesn't read FAQ records.

## 4. Unsafe or insufficiently governed
- **F:** approvals have no routing, no amount limits and no requester, so self-approval can't be checked (posted on #238).
- **F:** the engine accepts limits it doesn't enforce (`max_sends_per_channel_day`, `per_run_usd`, `max_turns`).
- **F:** wallet **free mode** leaves AI spend uncapped outside the engine.
- **F:** SMS sends carry **no idempotency key**, so the at-least-once outbox can send a patient the same SMS twice. SMS is also never metered.
- **F:** consent and suppression are checked only in CRM outreach, not in the outbox. There is no phone-keyed suppression list and no inbound "stop".
- **H:** `booking.update` may skip the allowed status changes (`model.rs:662-690` vs `staff.rs:29`).
- **H:** demo and preview sites may send real messages; no demo outbox mode was found.
- **F:** modules reach kernel tables with raw SQL (CRM reads the outbox); a hard reference from fleet to CRM is invisible to F22; System actors are assembled ad hoc, bypassing the K16 allow-list.

## 5. What will become expensive to change later (one-way doors; see `reversibility.csv`)
1. **Stored names.** Appointments' bare `booking`, `service`, `provider` and `booking:write` become permanent once they are hashed into a customer's log. **R:** settle ADR 0022 as "stored names are permanent aliases" **before the first customer**.
2. **Entity data shape.** **R:** a grow-only schema rule and test now.
3. **Actor strings.** `agent:<user sub>` vs `agent:<role>` loses who the agent acted for. **R:** one actor format before automation.
4. **Engine tables without owner or requester columns.** Every run created first will need a backfill. **R:** add the columns before the first production run.
5. **Event and `/v1` contracts.** **R:** snapshot tests now; version them before the event seam.
6. **Money with an explicit currency** (FD-53 EUR price books). Already stored as rial with a code (ADR 0003): **keep it**.

## 6. What can safely stay temporary
The dashboard look, themes, copy, packaging and the AI model choice; the manual send channel; discovery outside the repo (`find-clinic`, lead-scout CSV import); hand-typed opportunity scores; template outreach; manual invoicing by card transfer; the founder's manual cut-over; a single admin role **if the pilot clinic has no staff logins**; and language standing in for market (**R:** no new code may decide market behaviour from `languages`).

## 7. Must fix before the first customer
| # | Item | Kernel lines | Gap |
|---|---|---|---|
| 1 | A tagged release containing S3 and S4, installed on karbaft.ir (FD-50) | 0 | `gap:commercial.release-s3-s4` |
| 2 | ADR 0022 decision: stored names are permanent aliases | 0 | `gap:entity.names-permanent` |
| 3 | Contract snapshot test (types, commands, permissions, error codes) | 0 | `gap:kernel.contract-snapshot` |
| 4 | Grow-only entity schema test | 0 | `gap:entity.schema-evolution` |
| 5 | Confirm, and guard if real, the booking status bypass | 0 | `gap:module.booking-status-bypass` |
| 6 | Demo and preview sites never send | 0–30 | `gap:demos.outbox-isolation` |
| 7 | A standard customer build: CI builds the release image (#476), the feature-set registry and lint (#325) | 0 | `gap:provisioning.feature-set-registry` |
| 8 | Upgrade fixture at the latest schema, plus the first customer's fixture | 0 | `ff:upgrade-fixture-current` |
| 9 | A free-mode AI cap if the owner assistant is on | 0 | `gap:shared-service.free-mode-ai-cap` |
| 10 | Live SMS (#319, #356) and a payment path (Zibal, ZarinPal #543, or an invoice) | 0 | `gap:integrations.kavenegar-line` |
| 11 | Founder decisions: pilot price, receipt and VAT, onboarding gate, go-aheads | — | first-loop readiness |

## 8. Must fix before external automation
- an owner principal on engine runs; one actor format;
- a requester on approvals; requester ≠ approver for money-class commands; one approval inbox;
- unenforced engine config either refused or enforced;
- the provider idempotency key (**the only item that needs kernel lines**, about 10–20);
- an SMS log and metering (#343, 0 kernel lines inside a module);
- a phone-keyed suppression list, consent records and inbound stop;
- the K16 System allow-list test;
- written decisions on #234 (which commands may never be agent tools) and #235 (risk tier R3 means two things);
- for cold SMS: a new FD-34 decision and legal wording.

## 9. Can wait until scaling
The integration-event seam (about 150–300 kernel lines; needs a budget ruling), Party, roles and staff invitations, entitlements (#200), site specifications (#201), a single-opener lock per site database, the generated read commands (#387, about 40–60 kernel lines), workflow instances on engine runs, geography packs, and the module SDK.

## 10. Shortest path to the first paying customer
1. The founder approves **one pilot offer and price**, sold by quote with nothing put on sale, and chooses the payment route: an invoice with card transfer now, ZarinPal (#543) after the label and one sandbox check.
2. Tag and install a release containing S3 and S4 on karbaft.ir (FD-50 wrapper).
3. Import the Fars prospect list into the live CRM (founder's go).
4. Run one manual outreach cycle through the queue; log the responses.
5. On a "yes": provision from `pack:dental` on the standard build (#325), give the owner the setup link with the CLI fallback, and run the checklist and lessons.
6. The founder's go for the cut-over; the invoice; the first delivery-run record (`data/business/delivery-runs/`).

## 11. Smallest viable foundation plan (FD-42 "clean up and stabilise"; AI items stay last)
**Kernel budget: 42 lines left.** Spend them only on the provider idempotency key. Everything else is in modules, the engine crate, the server, CI or decisions.

| Step | Items | Kernel lines |
|---|---|---|
| F1 Lock the one-way doors | ADR 0022 alias decision; contract snapshot; grow-only schemas; event and `/v1` snapshots | 0 |
| F2 Make the release reproducible | CI release image (#476); feature-set registry and lint (#325); upgrade fixtures | 0 |
| F3 Make sends safe | demo outbox isolation; provider idempotency key; SMS log; suppression list | 10–50 |
| F4 Make authority real | engine owner and requester columns; one actor format; K16 test; approval inbox and routing | 0–20 (engine crate) |
| F5 Prepare the seam | ADR for the integration-event contract; the budget ruling | decision only |

## 12. Next ten prioritised executable tasks
| # | Task | Track | Needs |
|---|---|---|---|
| 1 | Founder: approve one pilot dental price and payment route; decide receipt and VAT | B | founder |
| 2 | Tag a release with S3 and S4 and install it on karbaft.ir | B, C | release-agent; FD-50 |
| 3 | ADR 0022 amendment: stored names are permanent aliases (docs PR) | A | founder approval |
| 4 | Contract snapshot and grow-only schema tests | A | code PR |
| 5 | Test, and guard if real, the `booking.update` status bypass | A | code PR |
| 6 | Feature-set registry, a CI lint, and CI building the release image (#476, #325) | A, C | code PR |
| 7 | Demo outbox isolation (demo sites record but never send) | C | code PR; possibly `core-change` |
| 8 | Activate the Kavenegar line, or finish #543 (ZarinPal) and #505 (Melli Payamak) | B | founder and providers |
| 9 | Retry the owner setup link and document the CLI fallback (#356) | C | code PR |
| 10 | Import the prospect list and run one manual outreach cycle (L1 of #545) | B | founder's go |

## 13. Dual-track roadmap (one roadmap, two tracks, shared registries)
| Window | Market track (speed) | Foundation track (minimum viable) |
|---|---|---|
| Now | tasks 1, 2, 8, 10: price, release, providers, first outreach | tasks 3, 4, 5: one-way doors |
| Before the first delivery | proposal, payment, provisioning on the standard build, onboarding | tasks 6, 7, 9: reproducible build, safe sends, reliable hand-over |
| Before automation | outreach timer (#516), cold-SMS decision and legal wording | F3 and F4: idempotency, SMS log, suppression, authority, approvals |
| Before scaling | 2nd and 3rd clinic (L3), self-serve trial (L4) | F5 event seam, Party, roles, entitlements, site specs |

**Rule:** a market shortcut may never cross a one-way door (§5); a foundation item may never block the market track unless it is in §7.

## 14. Commercial release blocker list
1. No approved pilot price (FD-47, FD-53).
2. No lawful payment and receipt path (#319, #175, #543; the provider window ends around 2026-12-24).
3. The owner hand-over is unreliable (#356, #319).
4. The outreach queue and tracking link are not released (#472, #494).
5. Founder go-aheads: the CRM import, the site request, the cut-over.
6. The standard build that includes booking (#325, #476).
7. The one-way doors: ADR 0022 names, schema evolution, contract snapshot.
8. Demo isolation is a rule only (hypothesis).

## 15. Founder decision register (all open)
| # | Decision | Recommendation |
|---|---|---|
| D-F1 | ADR 0022: stored names are permanent aliases | approve before the first customer |
| D-F2 | Kernel budget: spend the 42 lines on the provider idempotency key only; rule on a raise for the event seam later | approve |
| D-F3 | Pilot price, payment route (invoice now, ZarinPal next), receipt and VAT | the founder's call |
| D-F4 | The FD-42 onboarding gate: are #225 and #232 enough while #202 is open? | the founder's call |
| D-F5 | Does the pilot clinic have staff logins? If yes, seed one non-admin role | confirm |
| D-F6 | Cold SMS: a new FD-34 scope plus legal wording, or manual channels only for now | manual only for now |
| D-F7 | #234 and #235 written decisions | before automation |
| D-F8 | P-series (the exact table in `docs/business/2026-12-18-pricing-decisions.md`) | review the exact text |
| D-F9 | Record "Global by design. Local by execution. Autonomous by evolution." and the ten engineering principles | approve as FD-57 |
| D-F10 | Which version karbaft.ir runs; whether a richer audit or scoring runs outside the repo; whether off-site backup covers new sites | confirm |
