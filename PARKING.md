# Parking lot

New ideas land here the moment they appear: recorded, not built. Something moves out of this file only when it becomes the current rung of the build ladder (see [`VISION.md`](VISION.md)).

| Date | Idea | Why it's interesting |
|---|---|---|
| 2026-12-06 | WASM plugin runtime (e.g. extism) | Plugins in any language, installed at runtime. Compile-time crate plugins cover our needs until a third party wants to write one. |
| 2026-12-06 | Kanidm as identity provider (OIDC/SSO) | Adopt when the first adopted tool needs single sign-on. |
| 2026-12-06 | Bulk-move the owner's remaining sites (dideeno, mbaneshi, iranmaam and the rest) onto `karb`: importers for MDX and Directus content, redirects | Partly un-parked: rah-andaz, farzanica, filetransfer and webcad join as proof consumers in order ([ADR 0018](docs/adr/0018-own-infra-cost.md), amended). The rest wait until their modules exist; server moves cut cost meanwhile. |
| 2026-12-06 | Sign or HMAC the event-log head with a key held outside the DB | Closes the full-rewrite and tail-truncation gap in ADR 0005; until then operators anchor the head printed by `karb audit verify`. |
| 2026-12-06 | ALTCHA proof-of-work on public forms (self-hosted) | Moved from the wave-0 spec to Phase W (S1-R5); today a honeypot plus 5 submissions per IP per 10 minutes. |
| 2026-12-07 | Per-skill agent autonomy | S2 queues every agent write into a changeset (S2-R2). Autonomy per skill needs skills as data, which is Phase W. |
| 2026-12-07 | Agent conversations on the Party timeline | Conversations live in deletable `agent_message` rows plus a metadata-only `agent.turn` event (S2-R4). Backfill once Party exists in Phase W. |
| 2026-12-07 | Transaction-threaded changeset apply | Approval runs commands one by one (S2-R3), so a write landing mid-apply can leave status `partial`. Thread one transaction through `Commands::run` later. |
| 2026-12-14 | In-app feedback, feature requests and bug reports, ending up as GitHub issues | Owners (and maybe visitors) reach us from inside the product, and their requests join the same list as the rest of the work. Not designed yet. Two constraints already known: the repo is public, so reports carry personal data and need a human or redaction step before they become issues; GitHub is a foreign service, so a report is first stored in karb (the control room on karbaft.ir) and copied to GitHub as an optional, server-side extra. |

## Karbaft on Android: a separate phone app (2026-12-17)
Already tracked as #337 (companion app: SMS gateway, notification capture), #342 (owner app, Cafe Bazaar and Myket) and the phone side of #344/#380. One design that joins them: `docs/superpowers/specs/2026-12-17-android-owner-app-design.md`. Parked: "Later" in #345 and not urgent (the founder's words). First slice if picked up: replace the third-party SMS gateway app with our own, dialling out to the site with a heartbeat, which fixes the single-VPN and silent-phone failures of #356. **Returns when** #345's P1 and P2 are done and the founder has settled the brand question (#380).

## Pluggable database for customer data (2026-12-08, FD-24)
A config-selected second engine (e.g. Postgres) for a customer site. Parked: each customer keeps its own SQLite; the control room (box 2) may use Postgres on its own without the engine supporting it. **Returns when** one real customer outgrows a single SQLite file (the ERP stage). Until then all SQL stays behind the stores.

## Sign-in codes in Bale, by opt-in (2026-12-13, FD-46)
A member who has proved their number by SMS presses Start on the bot and gets later codes in Bale, free. Designed in `docs/superpowers/specs/2026-12-13-bale-code-channel-design.md`. Parked: the founder chose SMS for now; building it means opening the platform bot to the public for two commands and adding a credential between the hub and each site; and Bale's documentation leaves open whether a free bot's message reaches someone who has been silent. **Returns when** Bale messages to members are wanted (site ready, trial reminders). Start with probe (d) in `docs/runbooks/bale-hub-live-probe.md`.

## Knowledge-site archetype, first consumer: engines (2026-12-14)
A site whose product is structured, cited knowledge rather than pages and leads. The first case is [engines](https://github.com/mbaneshi/engines), an interactive knowledge base of machines (system → component → failure → symptom → test → repair). It needs five capabilities karb lacks, and each has a likely second consumer here: **typed relations** between entities (CRM contact ↔ company, shop product ↔ accessory), **citations on individual fields** (knowledge, agent answers), **Persian + English content**, **interactive island blocks** in server-rendered pages (calculators, maps, multi-step forms) and a **git content importer** (overlaps the MDX importer above). Parked: engines builds them in its own repo as a karb-shaped module (same manifest, entity and command contracts), with no dependency on karb crates while the SDK boundary still moves. **Returns when** a karb site needs one of the five; that consumer is the second one, and the capability is proposed for the kernel from the engines implementation.

## UI system: the five-year feature list (2026-12-14)
Foundation, modern UX, creativity, AI generation and ownership features for the UI system, each tagged exists / in a spec / new: [`docs/ui-five-year-features.md`](docs/ui-five-year-features.md). Parked: notes only, nothing approved. **Returns when** the founder picks 3–5 of them for a design spec.

## A meta description for each page (2026-12-18)
The default theme (#452) writes the site tagline into a `description` block, so every page of a site carries the same description: on karbaft.ir the homepage and the dental page share the same five words. A page cannot set its own, because there is no field for it; a template can override the block, but not per page. Idea: a short optional summary on pages (and posts) that fills the block, with the tagline as the fallback. The content engine draft (FD-49, #362) adds SEO fields to posts but not to pages. Parked: it is not needed until search results matter for many pages, and a new page field is probably a kernel change that needs the founder's `core-change` label (not checked). **Returns when** the SEO and blog lane is worked or the founder asks for it.

## Left the parking lot (built; checked 2026-12-14)
- Lead retention purge job (parked 2026-12-06): built as `retention::sweep`, daily (`crates/core/src/retention.rs`, H0-4).
- Shared platform Bale bot across sites (parked 2026-12-06): built as the shared hub `karb-hub` (FD-30, #125).
- Server-side Jalali dates on the blog listing (parked 2026-12-06): built as the `jalali` template filter (`crates/server/src/render.rs`).
- Owner chat with the agent over Bale (parked 2026-12-07): built as `POST /v1/bot/chat` through the hub (#127).
- Provider gateway with metering and caps (parked 2026-12-07): built as in-engine instead of a control plane: the prepaid wallet (FD-20) and `karb-engine`'s gateway and budgets.

## Continuous market-intelligence engine (2026-12-18, FD-54)
Scheduled and event-driven intelligence agents that monitor competitors, prices, markets, regulation and technology, detect changes, verify them and propose updates to prices, content and the roadmap. They are approved for **planning only**: specs `docs/business/2026-12-18-market-intelligence-strategy.md` and `…-intelligence-workflow-spec.md`, registries in `data/business/intelligence/`, epic #534 (market intelligence). Parked: monitoring, schedulers, crawlers and runtime agents are future engineering under FD-42 (AI last), and would widen the engine's durable runs, budgets and approvals (ADR 0025) rather than add a system. Foreign web fetching needs FD-21's terms (optional, metered, Iranian fallback). **Returns when** the AI stage of FD-42 starts and the manual intelligence reports have proved which watches repeat.

## Pricing engine, quotes and billing (2026-12-18, FD-53)
A price-book store, a calculator and quote generator, signed entitlements, subscriptions and renewals, run metering, and a foreign payment adapter. Planning only: `docs/business/2026-12-18-pricing-standard.md` §15, epics #521 (tiers and commercial pages) and #524 (pricing standard). **Returns when** the first prices are approved and #200 (feature gates and tiers) is scheduled.
