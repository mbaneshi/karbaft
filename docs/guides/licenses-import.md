# Loading the licence catalogue (export, import, derive)

How the licence catalogue gets from sample customer 7's database into a KarBaft site, and what the module works out from it. Plan: `docs/superpowers/plans/2026-12-18-licenses-import-v2.md`. Applying any of this to a real site (the sample customer 7 preview on the host) needs the founder's go.

## The three steps

1. **Export** (on the machine that holds `sample-customer-7.sqlite`; the file is opened read-only and only the licence tables are read):

   ```sh
   python3 scripts/export-licenses.py <sample-customer-7.sqlite> licences.jsonl \
     --sectors <sample-customer-7>/src/lib/licenses/sectors.ts
   ```

   One line per batch of 200 licences. Each licence carries its items (kind, label, description, amount) and, since v2, per inquiry the authority that answers it (`answered_by`), the `gateway` and the `mode` (online or offline), and per licence `receiver_types`. **The last line carries `"derive": true`.** Add `--no-derive` to leave that out, and `--oracle oracle.json` to also write sample customer 7's own derived values for the parity test below.

2. **Import** (the file must be readable by the site's service user):

   ```sh
   karb data import --config <site.toml> --command licenses.import --input licences.jsonl
   # on the host: sudo karb-ctl exec <site> -- data import --config /etc/karb/<site>.toml --command licenses.import --input <file>
   ```

   Each line is one transaction and a licence already stored is replaced, items included, so running the same file twice changes nothing. A bad line stops the import; the lines before it stay.

3. **Derive** happens by itself on the last line. It recomputes, in that last transaction:
   - the **base kit**: the inquiries asked by at least half of the licences that have a guide (9 on the December 2026 catalogue);
   - the **families**: licences that ask for exactly the same inquiries, conditions and documents (1,931; the largest has 824 licences). A family's id is its smallest member's licence id. A licence with none of those three kinds is in no family.

   The result lives in `licenses_check`, `licenses_family` and each licence's `family_id` in `licenses_license_meta`.

## Things to know

- **`karb data import` runs only commands that end in `.import`.** That is why derive rides on the import's last line. The separate command `licenses.derive` (owner only, never run by an agent) does the same and is reachable as `POST /v1/commands/licenses.derive` with the owner's session, not through `karb data`.
- **Always finish an import with a derive.** A partial re-import (a few licences, no `derive` line) replaces those licences and clears their `family_id`; until derive runs again they are in no family and the base kit may be stale. Re-export everything, or end your file with a line `{"licenses": [], "derive": true}`.
- **Older exports still import.** A stage 1 file has none of the new fields and no derive line: it loads as before and the derived tables stay empty.
- **Nothing is rewritten.** Text is stored byte for byte; an empty value is stored as missing.
- **Applicant flags** (person, company, foreign) are set at import from `receiver_types` by a plain substring match.

## The finder: search and filters on `/licenses` (v3)

`/licenses` searches and filters through its address, with no script: `?q=` (title, tags and issuing body), `?sector=`, `?who=person|company|foreign`, `?speed=fast|mid|slow` (up to 7 working days, 8 to 30, more), `?offline=none|some` and `?p=` for the page (`?page=` still works). With a query the results keep their relevance order; without one the lightest licences come first (fewest real requirements, then the shortest stated time, then the title).

What it reads is written by the import, per licence, into `licenses_finder`: the title, the tags and the issuer folded for Persian search (ي and ی, ك and ک, hamza and alef forms, diacritics, the zero-width non-joiner, Persian and Arabic digits), the number of real requirements (conditions, documents and inquiries, each label once, without suspension and revocation rules and click-through undertakings), the number of inquiries answered offline, and the working days stated for issuing (a month counts 22). The export carries `tags` per licence and, with `--sectors`, the sectors' names on its last line; they land in `licenses_sector`.

- **A site loaded before v3 has to be imported again** to get search in tags and issuers and the speed and offline filters. Until then the list still works, search looks in titles only, and those two filters match nothing.
- Sector assignment (which licence belongs to which sector) is still sample customer 7's own: the export reads it from that site's derived table. KarBaft stores it and does not recompute it.

Checked on the real catalogue on 2026-12-22 against sample customer 7's own code run on its own database: the folded title, tags and issuer are identical for all 4,902 licences; requirement count, offline inquiries and working days are identical for all 4,902; and for 10 sampled queries and 9 filter views the totals and the whole first page are the same, in the same order.

## The sector pages

`/sectors` lists every sector with its number of licences and the median of the stated issuing times; `/sectors/{slug}` is one sector's profile: who issues its licences, how long issuing takes, the documents and inquiries asked for most, and who may apply. Both are in the sitemap. The sector `other` (licences no rule placed) has no page. The numbers are worked out on the way from the imported catalogue; nothing extra is stored.

Checked on 2026-12-22 against sample customer 7's own profile code on its own database, for all 19 sectors: the list is identical and in the same order, and every sector's count, median, offline share, issuers, time ranges, most-asked documents and inquiries and applicant counts are identical. Not ported yet: the family map, the typical path, the fee spread and the guild split (the export does not carry what they need).

## The comparison

`/licenses/compare` puts two or three licences side by side: issuer, stated time, validity, who may apply, the number of real requirements, and in the last row only the requirements each licence has apart from the others. The picks are in the address: `?ids=a,b,c` (as on sample customer 7) or one `c.<id>=1` per box ticked on the finder, whose cards each carry a box and one button. No script; the page is `noindex`. Checked on 2026-12-22 against sample customer 7's own comparison logic for six sets of real licences: 15 of 15 columns identical.

## Proof that the derivation is right

The parity test among the module's tests (`crates/modules/licenses/tests/`) imports the whole real catalogue, derives, and compares with what sample customer 7 itself stored. CI cannot hold the 4,902 licences, so the test is ignored by default and run by hand: first export the catalogue with the export script above and `--oracle oracle.json`, then run that ignored test with its two environment variables pointing at the export and at the oracle file. The header comment of the test file gives the exact command.

Result on 2026-12-18 (debug build, laptop): base kit 9 of 9, families 1,931 with the same partition, authorities 81 of 81, applicant flags 0 differing out of 4,902; the whole import with derive took 6.2 s and deriving again took 0.94 s and changed nothing. The rules themselves are covered in CI by `tests/derive.rs` on small invented catalogues.

## Reading it back

`licenses::items(read, id)` (a plain read function over a read snapshot, no command) returns a licence with its items and the v2 fields: per item the gateway, the mode, the authority that answers and whether it is in the base kit; per licence who may apply (`receiver_types` and the three flags) and the size of its family (itself included; 0 when derive has not run or it has nothing to compare). A site that never imported the new fields or never derived gets the raw fields and "no family, no base kit", not an error. The journeys module uses it for the base-kit stage, the by-authority checks and "N other licences share these requirements".
