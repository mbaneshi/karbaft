# Roadmap method

> **Read as a method, not as today's plan (note of 2026-12-25).** How capabilities are rated still holds. The order of work is set by the founder's decision FD-65 (2026-12-26), which replaces FD-42 and FD-43 ([list](../architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md)). The wave table below is history: booking, the shop and wallet payments were built before their wave. What exists today is in the [README](../../README.md).

The build order is decided by a repeatable method, not by taste. Anyone who runs it on the same evidence should get the same order.

## Archetypes

Businesses are grouped by how they operate (revenue model, customer interaction, inventory, tax obligation, payment pattern), not by trade name. A clinic and a law office are closer, software-wise, than a clinic and a pharmacy.

| Code | Archetype | Examples |
|---|---|---|
| A1 | Professional and project services | surveyor, lawyer, accountant, architect |
| A2 | Appointment-based services | clinic, salon, gym, training center |
| A3 | Walk-in retail | supermarket, pharmacy, stationery |
| A4 | Food and hospitality | restaurant, café, pastry shop |
| A5 | Online sellers | Instagram shops, online stores |
| A6 | Distribution and wholesale | distributors, bazaar wholesalers |
| A7 | Small manufacturing and workshops | furniture workshop, clothing production |

## The matrix

[`matrix.csv`](matrix.csv) rates each capability for each archetype: `2` core, `1` useful, `0` not needed. `reach` is the number of archetypes where it's core.

- **Layers:** `L1` = Iranian drivers and channels, `L2` = capability modules. The kernel (`L0`) is tracked in [`KERNEL.md`](../../KERNEL.md).
- **Every cell is a hypothesis.** The `evidence` column records what backs it (for example "4 of 5 interviewed confirmed", or "manual experiment, 2 weeks").
- **Channel and API capabilities are verified before anything is designed on them.**

## Integrations registry

[`integrations.csv`](integrations.csv) lists every external vendor, one row each ([ADR 0023](../adr/0023-integration-taxonomy.md)). It records where a vendor lives, not its priority; priority stays in `matrix.csv`, linked through `matrix_id`.

- **`kind`:** `capability` (port + adapter), `channel` (we publish to it), `source` (it sends us leads or messages), `display` (theme block only), `none` (kept for the record, not an integration). A vendor can be two kinds, such as `capability+source`.
- **`direction`:** `out`, `in`, `both`, or `pull` (the vendor fetches a feed from the site).
- **`official_api`:** `yes`, `own` (our own service), or `unverified`. Nothing is designed on an `unverified` row.
- **`status`:** `parked`, `planned`, `built`, `replaced` or `rejected` (with the decision that rejected it in `notes`). A row leaves `parked` only when `consumer` names a real site or customer.
- **`onprem`:** what happens without internet: `queue` (work waits and resumes), `degrade` (the feature is off, the site keeps working) or `local` (no network needed).

## Priority

```
priority = (reach × value × unlock × own_use) / effort_weeks
```

- `value` is 1–3; a legal requirement such as Moadian is 3. `unlock` counts the capabilities that depend on this one. `own_use` is 2 if our own sites or businesses need it, otherwise 1.
- **Rank with it, don't decide with it.** If a capability's rank flips when one input moves by ±1, treat it as a tie and let dependencies or our own need break it.
- **Hard rule:** the order follows the dependency graph (`depends_on`). Nothing is built before its prerequisites, whatever its score.

## Waves

Each wave completes one archetype and is done only when a real business of that archetype is live on it.

| Wave | Builds | Exit test |
|---|---|---|
| 0 | M1 walking skeleton (done), then **row 1a** of [`PRIMITIVES.md`](../PRIMITIVES.md), the go-live scope: content, media, menu, sitemap (Markdown canonical); thin intake (form → Party + source + simple anti-spam); lead list in the dashboard; one Bale message per new lead (saved first, notified after; a failed message warns, never loses the lead) | By 2027-01-03 the surveying office site runs on `karb` and has recorded one real lead; otherwise cut row 1a in half |
| 0 (after go-live) | **Row 1b**: outbox (templates, retry, consent), phone OTP login, scheduler, full activity timeline, public blocks | The surveying office runs fully on row 1, with row 1a's shortcuts replaced |
| 1 | **Row 2**: changesets and approval, workflow, agent runtime, metrics (analytics plugin replaces Umami), Persian search | The same businesses run with an agent that replies and follows up |
| 2+ | **Row 3** onward (payments, booking, store, finance, tax), ordered by the matrix | A real business of that archetype is live |

Growth comes before the back office: small businesses pay for more customers before they pay for bookkeeping.

On 2026-12-06 row 1 replaced the earlier milestones M2–M5, split into 1a (due by the deadline) and 1b (after go-live), and the first proof moved from our own sites to the surveying office. Our own sites join `karb` as proof consumers when a row's modules fit them: sample customer 7 right after the surveying office, then sample customer 1, then sample customer 10 and webcad. Our own infra cost is still cut by moving servers, outside `karb` ([ADR 0018](../adr/0018-own-infra-cost.md), amended).

## Evidence first, then automation

- **Manual before automatic.** Before the growth layer is built, leads for the surveying office are gathered by hand for two weeks (Divar, Neshan, Bale, professional network). Each lead is logged with its source, response time and outcome. Steps that proved repetitive become the spec. Steps that never repeated aren't built.
- **Interviews run during the previous wave**, not as a gate after it: five real businesses per archetype.

## Rules for the growth layer

- **Never scrape Divar** or any other platform. Official APIs only.
- **No promotional SMS without opt-in,** and always an unsubscribe.
- **Lead and customer data is personal data:** a retention rule, audit on every export, and redaction before any AI call.
- External tools (such as an existing lead engine) stay userland and talk to the kernel through its API. They aren't ported.
