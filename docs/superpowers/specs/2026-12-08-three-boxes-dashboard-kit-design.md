# Three boxes, the dashboard kit and the two power dashboards

**Status:** approved by the founder in conversation, 2026-12-08 ("exactly", "yes, of course"); recorded as FD-24 and FD-25. **Builds on:** `2026-12-07-rangnameh-composer-design.md` (Rangnameh, FD-18), ADR 0021 (token structure), `2026-12-07-capability-layer-design.md` (C6 analytics, C7 data browser), FD-4 (control plane deferred), FD-6 (one SQLite per business). **Changes:** Rangnameh's build order (the dashboard is built before the public blocks).

## Intent

The founder wants two dashboards a business owner uses every day, at full strength but safely: one about **visitors** (what they read, click, how long they stay, from which device and city) and one about **data** (every table, column and row, with editing that cannot break the business). Both need a real component system, so the design system starts now and starts with the dashboard.

Before any of that, one boundary has to be explicit: **the engine, the Karbaft company and each customer are three different things.** Our own site karbaft.ir is a customer like any other, and must stay one.

## Goals

1. **Three boxes, one rule** (below), written into the architecture so every future feature says which box it lives in.
2. **One token source** feeding the public site and the dashboard, with readability checked automatically.
3. **A dashboard kit:** the app frame, the basic controls and the data components, each designed once, phone first, Persian RTL, both colour modes, keyboard and screen-reader ready.
4. **Visitor dashboard ("Bazdid")** with devices, time on page, clicks, cities, sources, live visitors and daily visitor paths, and no cookie and no stored IP or browser identity.
5. **Data dashboard ("Daftar")** showing every table and column, with safe editing, masked personal data, a read-only query box and per-row history.
6. **Faster parallel delivery:** shared seams land first, so lanes add files instead of editing the same ones (the wave-1 lesson: about 20 conflicts per merge on shared literals and lists).

## Non-goals

- The control-room UI (box 2). It stays the `ground-ctl` command-line tool until several paying customers (FD-4).
- A second database engine for customer data (parked; see Part 0).
- Cross-site visitor tracking, advertising IDs, fingerprinting that lasts longer than a day, or any third-party analytics.
- Raw table editing for customers.

## Anti-goals (failure even if it works)

- A bug or a wrong setting lets one customer see another's data.
- Analytics that can recognise a visitor on a later day, or that leaves an IP address or browser identity on disk.
- An edit from the data dashboard that skips validation, the event log or the outbox (kernel invariants K1–K3 must keep passing).
- Our brand or our marketing pages shipped inside every customer's binary.
- Two lanes editing the same shared file in the same wave.

## Part 0: three boxes and the data rule (FD-24)

| Box | What | Who uses it | Brand | Data |
|---|---|---|---|---|
| **1. Engine (`ground`)** | The open-source program | Anyone who runs it | Neutral: never names Karbaft | None of its own |
| **2. Control room (Karbaft operator)** | All customer sites, versions and updates, prices, manual credit, provider accounts, health across sites | Karbaft staff only | Karbaft, internal | Central; **Postgres** when built, with **row-level security** once staff or resellers need partial views |
| **3. Customer space** | Each business's public site and its dashboard. karbaft.ir is one of these | The business and its visitors | Site: the customer's brand. Dashboard: Karbaft | **Its own SQLite file**, as today (FD-6) |

**The rule:** box 2 never opens a customer's database. It talks to each site through that site's API (version, health, usage, credit). So:
- the engine never has to support a second database;
- isolation between customers is physical (separate files), not a policy that can be mistyped;
- one customer is backed up, restored, moved or deleted as one file;
- the same site runs on our cloud and on a mini PC in the shop.

**Parked:** a pluggable database for customer data. It returns only for one real customer who outgrows a single SQLite file (the later ERP stage). Until then all SQL stays behind the stores, so that swap stays a project rather than a rewrite.

### Separation fixes (box 1 stops naming box 3)

- **S1:** the `karbaft` pack leaves the binary. Generic starter packs (`professional`) stay embedded. `ground pack apply --pack <name|path>` also accepts a directory with a `pack.json`. Our site's pack lives in the repo and is applied by path.
- **S2:** an `[operator]` config section (`name`, default "the operator"). Dashboard copy such as the prices hint reads it from a new `/v1/site/info` endpoint instead of naming Karbaft.
- **S3:** baseline §1 gains the three-box table. The PR template gains one line: "Box: engine / control room / customer".
- **S4:** `/v1/version` (signed-in) returns the running version and build. The dashboard frame shows it. "Update available" waits for box 2; the operator sees every site's version through `ground-ctl status`.

## Part 1: tokens first, shared (Rangnameh R1, reordered)

R1 is as in the Rangnameh spec (DTCG source, derivation, contrast gate, `theme` v2, Orosi). One change: the generator emits **two manifests from one structure** from day one:
- **customer site:** derived from the owner's brand;
- **Karbaft dashboard:** fixed, with a `density` switch: `comfortable` for owners, `compact` for the later control room.

The dashboard consumes the generated CSS variables and TypeScript module. No hard-coded colour, size or radius remains in `web/dashboard` (a CI grep enforces it).

## Part 2: the dashboard kit (DK, new; before Rangnameh R2)

**Frame:**
- app shell: top bar, side menu that becomes a drawer under 768 px, breadcrumbs, page header with actions, footer;
- **version indicator** (S4);
- account menu;
- colour-mode toggle.

**Basics:**
- button (primary, secondary, quiet, danger; loading state) and link;
- text input, number, select and combobox, checkbox and toggle;
- **Jalali date and date-range picker**;
- tabs, dialog, sheet (bottom sheet on phones), toast, tooltip;
- empty state, skeleton, error panel, badge, avatar.

**Data components:**
- **data table:**
  - keyset paging; sort; filter chips; column picker;
  - sticky first column; row selection;
  - on phones, each row becomes a card;
- **charts:** line, bar, stacked bar, donut, sparkline. Hand-built SVG, vendored, with no chart library loaded from outside;
- stat card with trend;
- **Iran map:** province level, vendored SVG;
- JSON / diff viewer for history.

**Rules:**
- Every component reads tokens only and works RTL at 360 px and 1280 px.
- Touch targets are at least 44 px; every component has a visible focus ring and an axe-clean story.
- Gates in CI:
  - vitest for behaviour;
  - Playwright screenshots (360 and 1280, light and dark);
  - axe.
- Headless primitives: build in-house unless a library passes ADR 0021's RTL-keyboard and Persian-calendar check. The builder runs that check and records it.
- **Registries** (the speed-up seam): routes declare their own menu entry, messages live per feature (`messages/<feature>.ts`), API calls live per feature (`api/<feature>.ts`). The shell assembles the menu from the registry, so adding a screen never edits `+layout.svelte`, `messages.ts` or `api.ts`.

## Part 3: visitor dashboard, "Bazdid" (analytics v2)

**What is collected:**

| Signal | How | Stored |
|---|---|---|
| Page view, path, source | Server-side, as today | Daily counts (existing `pageview_daily`) |
| Device class (phone, tablet, desktop, bot), OS family, browser family | Parsed from the user agent at request time | Counts per day; the user-agent string is discarded |
| Screen-width bucket | Beacon | Counts |
| Time on page | Beacon on `pagehide`/`visibilitychange` (seconds visible) | Sum and count per day and path, plus a histogram bucket |
| Clicks | Beacon for links, buttons and elements marked `data-track="<name>"` | Counts per day, path and target label (text truncated, never form values) |
| City and province | Vendored IP-to-city database looked up in memory | Counts; the address is discarded at once |
| **Daily visitor path** | Visitor key = `HMAC(daily_salt, site ∥ IP ∥ user agent)`. The salt is random, kept **only in memory**, and replaced at local midnight, so a key cannot be linked across days or recomputed after a restart | Session rows (key, entry, ordered paths, duration, exit), **kept 30 days**, then only their aggregates remain |
| Live now | Keys seen in the last 5 minutes, in memory | Never stored |

- **The beacon:** one small inline script, vendored, no cookie, no `localStorage` id. It sends with `navigator.sendBeacon` to the site's own origin (`POST /a/e`), is rate-limited, and ignores bots. With JavaScript off, server-side counts still work.
- **Honouring choices:** `Sec-GPC: 1` or `DNT: 1` gives counts only, with no session key.
- **Privacy notice:** updated in the same PR to describe the daily path and the 30-day limit, in plain Persian.
- **Dashboard screens:**
  - overview: visitors, views, average time, bounce, trend;
  - pages; sources; devices; places (map); clicks;
  - paths: top entry → next → exit flows;
  - live.
- **Filters:** date range (Jalali); compare to the previous period.

## Part 4: data dashboard, "Daftar"

**Catalogue:** every table and column from `sqlite_schema` and `pragma table_info`, joined with the entity registry. Each table is classified:
- **business entity:** editable through commands;
- **infrastructure:** read-only;
- **personal:** masked.

Unknown tables are read-only by default.

**Browse:**
- data table with keyset paging, sort, filters per column type, search, and a column picker;
- foreign-key links open the related row;
- row detail shows the **history** of that row, from the `revisions` table (full field values, ruling 5), linked to its events.

**Edit through the safe door:**
- create, update and delete go through the same commands the rest of the system uses (validation, permissions, event log and outbox in one transaction). Agents can propose such edits only as changesets;
- bulk edits are a changeset with a preview.

**Personal data:**
- personal columns are masked, **safe by default** (ruling 1 below);
- **Reveal** shows the value and writes a `data.revealed` event (table, row, column; never the value);
- **export** (CSV) needs `data:export`, writes `data.exported` and follows ADR 0017.

**Query box:**
- read-only connection (`open_read_only` plus `PRAGMA query_only`); only `SELECT`, `WITH` and `EXPLAIN`;
- 2-second timeout, 1,000-row cap;
- every query is recorded as an event (ruling 3: the SQL with its literals stripped, plus a hash; never the results);
- needs `data:query`, owner only, never available to agents;
- **personal columns are not masked inside the query box**, which is why it is owner-only and audited.

**Operator emergency edit:** CLI only (`ground data put`). It takes a backup first, records the event, and is not in any customer UI.

## Build order and waves (the roadmap)

**Merge rules for every wave:**
- One lane = one worktree = one folder area.
- Contracts (API shapes and component props as types) merge first.
- Merges go smallest first, each only on green CI.
- Lanes merge `dev` daily.

| Wave | Lanes (parallel) | Starts when | Exit |
|---|---|---|---|
| **W0 seams** (one lane, short) | S1–S4; registries for menu, messages and API; token generator skeleton emitting CSS variables and a TS module; the contracts for Bazdid and Daftar APIs as types | now | Adding a dashboard screen touches no shared file |
| **W1 foundations** | **A** R1 tokens complete (derivation, contrast gate, theme v2, public `base.html` on tokens) · **B** DK frame and basics · **C** Bazdid backend (beacon, schema, aggregation, sessions, notice text) · **D** Daftar backend (catalogue, classification, read-only query, reveal and export events) · **E** H0-15 fixture DB and H0-16 reserved tables | W0 merged | Each lane's tests green; karbaft.ir redeployed |
| **W2 dashboards** | **B2** DK data components (table, charts, map) · then **C2** Bazdid UI · **D2** Daftar UI · **F** media and blob seam (needed by R2) · **G** H0 exit exam drills (needs a test subdomain and a second Iranian VM from the founder) | W1 merged (C2 and D2 wait for B2's table and chart) | Both dashboards live on karbaft.ir; H0 exit test passed |
| **W3 public site** | Rangnameh R2 blocks (header, nav, footer, catalogue) · R3 composer · first customer onboarding | W2 | Owner edits karbaft.ir with live preview |
| **W4 widen** | R4 polish · capability wave 2 (scheduler, knowledge base, content tools, publishing) · control room (box 2), when there are several customers | W3 | per lane |

## Rulings from the builder check (2026-12-08)

An independent builder read this document against the code. Its questions are settled here; none needed the founder.

1. **Personal columns are masked by default.** For entities, every field **not** in the existing `AUDIT_VALUES` allowlist (the fields already declared non-personal) is masked. Non-entity tables get a static per-table rule in the Daftar catalogue: `users.password_hash` and `sessions.token_hash` are never shown; `users.username`, `event_log.before/after`, `revisions` values of masked fields and `outbox.body` are masked; tables not listed are masked entirely. No new kernel constant. A field becomes visible only by being declared non-personal.
2. **"Owner only, never agents."** Today there is one role (`admin`, `*:*`), and `Actor::agent_for` keeps `*:*`. So `data:query`, `data:reveal` and `data:export` are checked **and** the handlers hard-refuse `ActorKind::Agent`, whatever the agent's permissions; the commands are not listed to agents. A test pins this. "Owner" means a human with the permission, which today is the admin role.
3. **Query events and erasure.** The event stores the SQL with every string and number literal replaced by `?`, plus a SHA-256 of the full text, so personal values never enter the append-only log.
4. **Daftar's write path:** create, update and delete only for `Entity` types through their commands. Settings, pages, wallet and other tables are read-only in Daftar, with a link to the screen that owns them. No new write commands are added by this work.
5. **Row history** reads the `revisions` table (masked by rule 1), not just event payloads, so it is complete.
6. **Client address:** Bazdid uses the same trusted-proxy rule as forms and login (`trust_proxy`, last `X-Forwarded-For` entry, `crates/server/src/forms.rs`), so the rule is the same in cloud and on-prem. A test covers a request through two proxies. If a CDN is put in front later, the hop rule is revisited before the CDN is switched on.
7. **H0 ordering:** the privacy chain (H0-2…H0-4) is merged and live, which satisfies FD-18's "after H0-4". Bazdid's session rows hold only a one-day pseudonymous key and paths; they are covered by the retention sweep (30 days) and listed in the privacy notice before the code is deployed. No customer before H0's exit test is unchanged.
8. **Storage names:** Bazdid's tables are `visit_session` and `visit_daily_*` (never the auth `sessions` table). They count as infrastructure in the kernel-invariant tests, are included in `ground backup` (the whole database is), and appear in exports only as aggregates. H0-16's reserved-table list includes `visit_*` and `pageview_*`.
9. **"Never names Karbaft" scope:** user-visible strings and embedded content. Test fixtures and doc comments switch to neutral example domains in W0 (cheap); the ADR text may name the operator.

## Approaches considered

| Approach | Verdict |
|---|---|
| Public blocks first, dashboard restyle last (Rangnameh as written) | Rejected: the two dashboards would be built twice |
| Shared Postgres with row-level security for all customers | Rejected for customer data (one policy mistake leaks across all customers; harder per-customer backup, move and delete; breaks on-prem). Kept for the control room |
| Third-party analytics script (Umami, Matomo) | Rejected: foreign runtime dependency and a second service; ours is already in the binary |
| Raw cell editing like Supabase's table editor | Rejected for customers (bypasses K1–K3); kept as an audited operator CLI |
| A chart or component library from npm | Only if vendored, RTL-correct and passing the ADR 0021 check; default is in-house SVG |

## Decided by the owner (2026-12-08)

- **FD-24:** three boxes and the data rule: per-customer SQLite, control room on Postgres (RLS when staff or resellers arrive), API between them, no second database for customer data until a customer outgrows SQLite.
- **FD-25:** full-featured dashboards, safely: daily visitor paths with an in-memory daily salt and 30-day sessions (privacy notice updated); the data dashboard shows everything, edits through commands, has an audited read-only query box and masks personal data. The dashboard kit comes before Rangnameh R2.

## Calls made by Claude (check these)

- Names "Bazdid" (visits) and "Daftar" (ledger) for the two dashboards.
- 30-day retention for session rows; live visitors are memory-only.
- GPC/DNT gives counts only.
- The query box shows unmasked personal data, but is owner-only, never available to agents, and audited per query.
- The IP-to-city database is vendored and refreshed with releases. A free database licence must allow redistribution; the builder records which one is used.
- Unknown tables are read-only.
- Version indicator: version only, until box 2 exists.

## Left to the builder

Exact component designs; chart drawing details; beacon payload format; session timeout (default 30 minutes of inactivity); which IP-to-city source; the keyset paging cursor format.
