# Wave 1 lanes B, C, D. Short specs

## B. Lead discovery (userland tool) — owner: lead lane
**Objective:** produce a lawful, provenance-tagged list of dental clinics in Shiraz / Fars, ready for CRM CSV import.
- Lives outside the engine, in `tools/lead-scout/` (Bun + TypeScript, `bun test`). It talks to a site only by producing the CRM import CSV (contract: the column list from the CRM spec).
- **Sources, in order:**
  1. OpenStreetMap via Overpass (`amenity=dentist` / `healthcare=dentist` in the Shiraz and Fars area). ODbL: attribution kept in `source`, plus the OSM id as `source_ref`.
  2. find-clinic data, only after its source and licence are verified and written down.
  3. Clinic websites (homepage only; respect robots.txt; identify the client generically; no personal data harvested) for a **digital-presence score**: has website, HTTPS, mobile-friendly, online booking, social links.
  4. Manual rows.
- Every row records `source`, `source_ref`, `collected_at`, `verification=unverified`, `usage_restrictions`. Discovery, contact verification and qualification are separate steps (separate columns or files). No contacting anyone.
- **Never:** scraping Google Maps, or collecting personal phone numbers of individuals.
- **Acceptance:** a CSV of ≥20 Shiraz clinics with provenance; a dry-run import report against a local site; tests for parsing and dedupe keys.

## C. Dental demo and industry pack — owner: demo lane
**Objective:** a convincing demo site for a Shiraz dental clinic, built from existing blocks, themes and packs.
- `packs/dental/`: home (hero, services, doctors, gallery, FAQ, hours, contact, appointment inquiry form), about, blog with 2–3 educational posts. All **synthetic**: a fictional clinic, generic stock-free images (or placeholders), no real patient data, no clinical claims.
- Brand: a theme preset suited to clinics; Persian copy; FAQ seeded; the assistant's business profile pre-filled.
- Deployable as a separate site. The provision-on-Caddy part waits for the rename (#133) and is done by the contract owner. Until then the demo runs locally or on a preview host.
- **Acceptance:** `pack apply --pack packs/dental` builds the full demo on a fresh site; site e2e covers it; screenshots reviewed.

## D. Pricing, packages, proposals, cost model — owner: research lane (read-only, no code)
**Objective:** a one-page pricing proposal for the founder, plus a proposal template.
- Measure actual cost per customer site: VPS share (RAM per site from `docs/metrics.md`), AI (wallet ledger: rial per message), SMS (Kavenegar price), storage, backup, support time.
- Draft packages: free presence / basic site / site + CRM / managed services / content packages, with limits and usage-based AI and SMS. Prices are proposals only; the founder decides.
- A proposal template (markdown, later a pack page): services, price, limits, terms, timeline.
- **Deliverable:** `docs/business/2026-12-xx-pricing-proposal.md` (fa) for the founder's review.
