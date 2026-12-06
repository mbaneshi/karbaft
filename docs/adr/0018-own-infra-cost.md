# 0018 — Own infra cost is solved outside ground · two-way

**Decision.** The owner's own infrastructure bill (about ten apps on Supabase, Directus, Next.js and Umami) is cut by migrating servers, outside `ground`. Moving those sites onto `ground` (cost inventory, importers, redirects: the old M6) is parked until after wave 1.
**Why.** Cost was the original driver of wave 0, but a server move cuts the bill sooner and doesn't wait for `ground` to reach feature parity with each site. Tying the two together made `ground`'s roadmap serve a migration instead of a real business. The proof for wave 0 is now the surveying office: its site live on `ground` with real leads.
**Consequences.** Wave 0 is no longer measured by the owner's infra bill. RAM per site is still measured (`docs/metrics.md`). Importers and redirects wait in `PARKING.md`. Reversible: un-parking the migration later costs nothing already built.
