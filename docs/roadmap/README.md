# Roadmap method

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
| 0 | M1 walking skeleton (done), then **row 1** of [`PRIMITIVES.md`](../PRIMITIVES.md): identity + OTP, content, media, party + timeline, intake, outbox, scheduler, public blocks, List and timeline UI | By 2027-01-03 the surveying office site runs on `ground` and has recorded one real lead; otherwise cut row 1 in half |
| 0b | Moving our own sites (cost inventory, importers, redirects), on row 1 | Our sites live on it, with infra cost and RAM down |
| 1 | **Row 2**: changesets and approval, workflow, agent runtime, metrics (analytics plugin replaces Umami), Persian search | The same businesses run with an agent that replies and follows up |
| 2+ | **Row 3** onward (payments, booking, store, finance, tax), ordered by the matrix | A real business of that archetype is live |

Growth comes before the back office: small businesses pay for more customers before they pay for bookkeeping.

On 2026-12-06 row 1 replaced the earlier milestones M2–M5, and the first proof moved from our own sites to the surveying office. Moving our own sites (old M6) follows as wave 0b.

## Evidence first, then automation

- **Manual before automatic.** Before the growth layer is built, leads for the surveying office are gathered by hand for two weeks (Divar, Neshan, Bale, professional network). Each lead is logged with its source, response time and outcome. Steps that proved repetitive become the spec. Steps that never repeated aren't built.
- **Interviews run during the previous wave**, not as a gate after it: five real businesses per archetype.

## Rules for the growth layer

- **Never scrape Divar** or any other platform. Official APIs only.
- **No promotional SMS without opt-in,** and always an unsubscribe.
- **Lead and customer data is personal data:** a retention rule, audit on every export, and redaction before any AI call.
- External tools (such as an existing lead engine) stay userland and talk to the kernel through its API. They aren't ported.
