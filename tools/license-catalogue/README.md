# license-catalogue

Builds `data/licenses/`: every business license title on the national licensing
portal (درگاه ملی مجوزهای کشور, mojavez.ir), as data. It feeds the license →
business-family taxonomy (#259) and the "find your license" search (#264).
Epic: #257.

Titles, tags and issuing bodies only: no personal data. Nothing in the engine
reads this yet.

## Source

The portal's own public search endpoint (`POST /api/1.0/g4bv2/nlp/nama/search`,
the call its search box makes; `robots.txt` disallows nothing). No official
export was found. The portal refuses connections from outside Iran, so the
fetcher runs on a host with Iranian egress.

## Refresh

```sh
cd tools/license-catalogue
bun install
ssh arvan-box sh -s < fetch.sh > .cache/raw-pages.jsonl   # ~1 min, 1 request/s, 100 rows a page
bun run normalize --fetched-at "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
bun test                                                  # the gate
```

`normalize` validates every row, drops duplicate codes, sorts by code, prints a
diff against the committed snapshot (added / removed / retitled), and writes:

- `data/licenses/mojavez.jsonl`: one license per line, `{code, portal_id, title, tags[], issuers[{code,name}], announcement}`.
- `data/licenses/meta.json`: source, fetch time, the portal's reported total, row count, gap, and counts by first issuer.

It exits with code 2 if the row count differs from the portal's total or any row
fails validation, so a partial fetch is never committed silently.

## Notes for the taxonomy (#259)

- One business often appears as several licenses, one per stage: e.g. a dental
  clinic has a "principle approval" (موافقت اصولی) and an "operating licence"
  (بهره‌برداری). These belong to the same family.
- Many titles are not businesses that want a site (training for government
  staff, nuclear and banking permits, …). The taxonomy needs an explicit
  `out-of-scope` bucket next to `generic`.
- The portal's own tags are rich (about 15 per title) and are the best signal
  for grouping.

## Families (#259, #271)

`data/licenses/families.json` holds the family rules, the use-case catalogue and a product sheet per family. `bun run families` classifies every license and writes `data/licenses/assignments.jsonl` and `coverage.json`. Re-run it after changing the rules or refreshing the catalogue; `bun test` fails if they are stale. Design: `docs/superpowers/specs/2026-12-14-license-families-design.md`.
