# 0018 — Own infra cost is solved outside ground · two-way · amended 2026-12-06

**Decision.** The owner's own infrastructure bill (about ten apps on Supabase, Directus, Next.js and Umami) is cut by migrating servers, outside `ground`. Moving those sites onto `ground` (cost inventory, importers, redirects: the old M6) is parked until after wave 1.
**Why.** Cost was the original driver of wave 0, but a server move cuts the bill sooner and doesn't wait for `ground` to reach feature parity with each site. Tying the two together made `ground`'s roadmap serve a migration instead of a real business. The proof for wave 0 is now the surveying office: its site live on `ground` with real leads.
**Consequences.** Wave 0 is no longer measured by the owner's infra bill. RAM per site is still measured (`docs/metrics.md`). Importers and redirects wait in `PARKING.md`. Reversible: un-parking the migration later costs nothing already built.

**Amendment (2026-12-06, same day).** The park is lifted in one respect.

**Our own sites join `ground` as proof consumers** when a row's modules fit them, instead of all waiting until after wave 1. The cost lever is unchanged: plain server moves, outside `ground`, can happen at any time.

Order (superseded the same day by the platform spec: aiautobiz.ir and the small content sites first, houshkar.ir after payments; the surveying office becomes a client after Phase S):
1. **The surveying office** (row 1a, deadline unchanged).
2. **Sample customer 7**, once 1a is live. It uses content, intake, Bale, metrics, search and the scheduler, and drives row 1b. Its licence catalogue and rule engine stay a sample customer 7 module, never kernel.
3. **Sample customer 1** (static content).
4. **Sample customer 10 and webcad**, after storage, payments and auth exist.

Server roles:
- **The site `host`** hosts everything public: client sites, demos, the product site, and our own sites as they move.
- **The operations `host`** runs our own operations under the aiautobiz name: our dashboard, the agent, Bale bots, scrapers, the SMS bridge and scheduled jobs. It takes no new public websites; it has about 2.3 GB of free RAM and 7.6 GB of free disk.
- **`build-host`** is the lab and staging. Nothing public depends on it in the end.

**Amendment (2026-12-07, FD-17).** Every one of our own websites moves to `ground`, one at a time, ordered by how much of its needs paying customers share. `karbaft.ir` is first, as customer zero (FD-12a); `mbaneshi.ir` follows once multilingual content has an ADR. Each site runs in shadow at a preview host, is compared URL by URL, and cuts over through an `rfc-flow` deploy. The cost lever is still the server move, outside `ground`.
