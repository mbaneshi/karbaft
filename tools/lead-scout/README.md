# lead-scout

A userland tool that builds a lawful, provenance-tagged list of dental clinics in
Shiraz and the wider Fars province, written as a **CRM import CSV** (CRM v1 spec).
It lives outside the engine: it talks to a site only through the CSV it produces.

Discovery only. It does not verify contacts, qualify leads or contact anyone.

## Usage

```sh
cd tools/lead-scout
bun install
bun run scout                 # Shiraz rows → out/leads.csv + out/report.json
bun run scout --scope fars    # every named clinic in Fars province
bun run scout --presence      # opt-in: homepage digital-presence check
bun run scout --print-query   # show the Overpass query
bun test                      # the gate
```

Options: `--cache <file>` (default `.cache/overpass-fars.json`), `--refresh` (re-run the
query), `--endpoint <url>` (another public Overpass instance when the main one is
down), `--out <dir>` (default `out/`). `.cache/` and `out/` are gitignored: generated
lists stay out of git.

## From find-clinic

```sh
bun run scout --from-clinic-db ~/find-clinic/data/clinics.db --city شیراز --out out/clinicdb
```

Reads the founder's private `find-clinic` SQLite database and writes the same CRM
import CSV (`leads.csv` + `report.json`). Filters: `--city`, `--province`,
`--kinds clinic,office` (the default; other kinds are skipped).

- **Exported:** the business landline only, `source=import`,
  `source_ref=find-clinic:<id>`, and `usage_restrictions` naming the upstream
  sources. Rows that came from OpenStreetMap carry the ODbL sentence.
- **Never exported:** mobile numbers, find-clinic `status` and `notes` (private
  sales notes).
- **Skipped whole:** any business with a record from a source whose terms forbid reuse
  (`RESTRICTED_SOURCES` in `src/clinicdb.ts`), even when an open source lists it too,
  because find-clinic does not record which source filled which field. The report
  counts them as `skipped_restricted_source`. Remove a source from the list only when
  written permission is recorded.
- **Read-only:** the database is opened read-only and never written.
- **Counts only:** the console prints one JSON line of counts, no row data. Keep
  the output directory under `out/` (gitignored); it holds business contact data.

Import steps: dashboard CSV import → preview → certain duplicates are skipped,
possible duplicates are decided by a person. Importing into the live CRM needs the
founder's go.

## Output

`out/leads.csv`: the CRM import contract, in this column order:

| Business columns | Contact columns (optional, always empty here) |
| --- | --- |
| `name, category, city, district, address, website, phone, source, source_ref, collected_at, verification, usage_restrictions, notes` | `contact_name, contact_role, contact_phone, contact_email, contact_source, contact_consent` |

- `source=osm`, `source_ref=osm:<node|way|relation>/<id>`, `collected_at` = the OSM
  data timestamp, `verification=unverified`, `usage_restrictions` names the ODbL.
- `phone` is the business landline only, E.164. `notes` carries `name_en` and lat/lon.

`out/report.json`: counts, the exact query, certain and possible duplicates,
per-row extras (names, position, social links from OSM tags) and, with `--presence`,
the digital-presence results.

## Duplicates (CRM v1 rule)

- **Certain:** the same `source_ref` (stable OSM id). Dropped and reported.
- **Possible:** the same phone, website domain, or name + city. Listed in the report
  for a human to decide. **Never merged.**

## Digital presence (`--presence`, opt-in)

For each row with a website: one `robots.txt` request, then the homepage only (if
allowed), 10 s timeout, 512 KiB cap, one site at a time with a pause, a generic
User-Agent. Fields: `has_website`, `https`, `mobile_viewport`, `booking_hint`,
`social_links`, and a 0–5 `score`. Nothing else is extracted from the page: no
names, phone numbers or emails.

## Sources and licences

1. **OpenStreetMap via the Overpass API** (in use). Data © OpenStreetMap contributors,
   ODbL 1.0: any use must credit OpenStreetMap; a derived database shared publicly
   must stay under the ODbL. One query per run, cached; a busy server is an error,
   never a retry loop.
2. **Other directories**: not used until their source and licence are verified and
   written down here. Overture Maps Places (CDLA-Permissive-2.0 / Apache-2.0) is a
   candidate for a later version.
3. **Clinic websites**: homepage only, for the presence score.
4. **Manual rows**: add them to the CSV with `source=manual`.

## Rules

- **No Google Maps scraping.** No scraping of directories whose terms forbid it.
- **No outreach.** This tool never sends a message, call, SMS or email.
- **No personal data.** OSM `mobile`, `email` and `operator` tags are ignored, and
  mobile numbers in `phone` are dropped (on a map listing they are usually a
  practitioner's own phone). Contacts are added later, in the CRM, with a consent note.
- Business names are kept as published on the map. Some include the practitioner's
  name, because that is the practice's trading name.
