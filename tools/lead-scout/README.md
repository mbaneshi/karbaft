# lead-scout

A userland tool that builds a lawful, provenance-tagged list of businesses (dental
clinics, surveying and engineering offices, salons, restaurants, law offices, mobile
shops, handicrafts shops) in Shiraz and the wider Fars province,
written as a **CRM import CSV** (CRM v1 spec). What to look for is an *industry*
profile and where is an *area*, both data in `src/profiles.ts`: a new trade or region
is one entry there, and the CRM sees only the `category` text.
It lives outside the engine: it talks to a site only through the CSV it produces.

Discovery only. It does not verify contacts, qualify leads or contact anyone.

## Usage

```sh
cd tools/lead-scout
bun install
bun run scout                 # Shiraz rows → out/leads.csv + out/report.json
bun run scout --scope fars    # every named clinic in Fars province
bun run scout --industry surveying   # surveying offices (also: engineering, salon, restaurant,
                                     # law, mobile-shop, handicrafts; default: dental)
bun run scout --presence      # opt-in: homepage digital-presence check
bun run scout --print-query   # show the Overpass query
bun test                      # the gate
```

Options: `--industry <id>` (`dental` by default), `--cache <file>` (default
`.cache/overpass-fars.json` for dental, `.cache/overpass-fars-<industry>.json` for the
others, so industries never read each other's cache), `--refresh` (re-run the query),
`--endpoint <url>` (another public Overpass instance when the main one is down),
`--out <dir>` (default `out/` for dental, `out/<industry>/` for the others). `.cache/`
and `out/` are gitignored: generated lists stay out of git. The same data gives the
same CSV: rows are sorted by their stable `source_ref`, whatever order Overpass answers in.

The tags of every industry but dental are a starting point and have not been checked
against the live Overpass service; OSM coverage of Iranian offices is uneven, so a
short result says little about the market.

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
- **Fail closed on sources:** only rows whose every recorded source is open (today
  `osm`) are exported. A row with any other source (`exiryab`, `divar`, `overture`, an
  unknown one) or with no recorded source is left out and counted (`skipped_restricted`,
  `skipped_no_provenance`, and `restricted_by_source` in the report). find-clinic merges
  sources into one row and keeps no per-field origin, so a restricted source cannot be
  peeled off a row. ExirYab's terms forbid reuse without written permission. To let a
  source through, record the grant on the command line:
  `--permission exiryab="written reply 2026-12-23"` (repeatable). The reference goes into
  the row's `usage_restrictions` and into the report. Only the dental data lives in
  find-clinic, so `--industry` other than dental is refused with `--from-clinic-db`.
- **Never exported:** mobile numbers, find-clinic `status` and `notes` (private
  sales notes).
- **Read-only:** the database is opened read-only and never written.
- **Counts only:** the console prints one JSON line of counts, no row data. Keep
  the output directory under `out/` (gitignored); it holds business contact data.

Import steps: dashboard CSV import → preview → certain duplicates are skipped,
possible duplicates are decided by a person. Importing into the live CRM needs the
founder's go.

## The client loop (find → audit → file)

```sh
bun run scout --presence --out out/loop                      # find, then look at each business's own homepage
bun run prospects --out out/loop --campaign scout:dental:shiraz --asset-tag first-contact
karb data import --config site.toml --command crm.import --input out/loop/prospects.jsonl
```

`prospects` turns `leads.csv` + `report.json` into `prospects.jsonl`, the input of
the site's `crm.import` command. The file's format is in
`docs/guides/crm-import-file.md`; a file written by hand or by another tool is
imported the same way. The site then, for each business: files it once
(the same `source_ref` is the same business; a shared phone, site or name in the
same city is left for a person), stores the audit and a score from 0 to 100, opens
one deal, and writes a first message from the approved message asset named by
`--asset-tag`. The asset's text may use `{business}` and `{finding}`; `{finding}`
becomes one fixed sentence for the audit's main gap.

- **Nothing is sent.** Each message is an ordinary outreach draft: it waits in the
  inbox, and a person approves or rejects it there.
- **Never twice.** A business gets one first message. One that was contacted, said
  no (`do_not_contact`), was rejected by a person, or whose deal moved on gets none.
- **What the audit reads:** `robots.txt` and the homepage of the business's own
  site, one site at a time with a pause, 10 s and 512 KiB at most. It keeps five
  yes/no flags (secure connection, phone-ready, online booking, a way to ask,
  social links) and no text from the page. Addresses that are not on the public
  internet, carry a login or a port, or redirect to such a place are not requested.
- **On a schedule:** `schedule/client-loop.sh` is one whole run and removes its
  files when it ends; `schedule/client-loop.service` and `.timer` run it weekly.
  Switching the timer on for a live site needs the founder's go.

## The daily finder (the part that may run by itself)

```sh
bun run src/daily.ts --settings finder.json --state state.json --out out/daily
```

`schedule/daily-finder.sh` runs it and hands the result to the site's `crm.import`;
`daily-finder.service` and `.timer` run that once a day. A host without bun runs the finder as one file
(`bun build --compile --target=bun-linux-x64 src/daily.ts --outfile daily-finder`)
with `FINDER_BIN` set to it. It writes to no one and uses
no model. Settings (one file per site, see `schedule/finder.example.json`):

| Setting | Meaning |
| --- | --- |
| `enabled` | `false` unless a person switches it on; off asks nothing |
| `targets` | list of `{trade, city}`; a trade is an industry id above |
| `per_day` | new businesses handed over a day, 10 by default, 50 at most |
| `asset_tag` | the approved first message; empty (the default) writes no draft |
| `max_refusals` | refusals in a row before the map is no longer asked (3) |

- **One source:** OpenStreetMap through `overpass-api.de`, one query per trade and
  run, 30 s apart, no retry. Every business carries the ODbL line and the date.
- **Only new or changed** entries are handed over; those with a landline come first,
  then those with a website. What is missing is named in the deal's next action.
- **One finding:** the deal says one plain sentence about the site, with its date
  (`src/finding.ts`): no site listed on the map, does not open from our machine, too
  slow, certificate not accepted, refused the look, not checked, not set for phones,
  no secure connection, or no online booking (only for trades that book a time).
- **Refused:** after `max_refusals` the run fails and says so; remove `stopped` from
  the state file to start again. The state holds source ids and fingerprints only.
- A notice on the dashboard for a stopped source is not built yet.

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
   candidate: until it is verified and added to `OPEN_SOURCES` in `src/policy.ts`, rows
   that carry it are held back like any other restricted source.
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
