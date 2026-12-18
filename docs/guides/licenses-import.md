# Loading the licence catalogue (export, import, derive)

How the licence catalogue gets from rah-andaz's database into a KarBaft site, and what the module works out from it. Plan: `docs/superpowers/plans/2026-12-18-licenses-import-v2.md`. Applying any of this to a real site (the rah-andaz preview on arvan-box) needs the founder's go.

## The three steps

1. **Export** (on the machine that holds `rah-andaz.sqlite`; the file is opened read-only and only the licence tables are read):

   ```sh
   python3 scripts/export-licenses.py <rah-andaz.sqlite> licences.jsonl
   ```

   One line per batch of 200 licences. Each licence carries its items (kind, label, description, amount) and, since v2, per inquiry the authority that answers it (`answered_by`), the `gateway` and the `mode` (online or offline), and per licence `receiver_types`. **The last line carries `"derive": true`.** Add `--no-derive` to leave that out, and `--oracle oracle.json` to also write rah-andaz's own derived values for the parity test below.

2. **Import** (the file must be readable by the site's service user):

   ```sh
   karb data import --config <site.toml> --command licenses.import --input licences.jsonl
   # on arvan-box: sudo karb-ctl exec <site> -- data import --config /etc/karb/<site>.toml --command licenses.import --input <file>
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

## Proof that the derivation is right

`crates/modules/licenses/tests/rahandaz_parity.rs` imports the whole real catalogue, derives, and compares with what rah-andaz itself stored. CI cannot hold the 4,902 licences, so the test is ignored by default and run by hand:

```sh
python3 scripts/export-licenses.py <rah-andaz.sqlite> licences.jsonl --oracle oracle.json
KARB_RAHANDAZ_JSONL=licences.jsonl KARB_RAHANDAZ_ORACLE=oracle.json \
  cargo test -p karb-module-licenses --test rahandaz_parity -- --ignored --nocapture
```

Result on 2026-12-18 (debug build, laptop): base kit 9 of 9, families 1,931 with the same partition, authorities 81 of 81, applicant flags 0 differing out of 4,902; the whole import with derive took 6.2 s and deriving again took 0.94 s and changed nothing. The rules themselves are covered in CI by `tests/derive.rs` on small invented catalogues.

## Reading it back

`licenses::items(read, id)` (a plain read function over a read snapshot, no command) returns a licence with its items and the v2 fields: per item the gateway, the mode, the authority that answers and whether it is in the base kit; per licence who may apply (`receiver_types` and the three flags) and the size of its family (itself included; 0 when derive has not run or it has nothing to compare). A site that never imported the new fields or never derived gets the raw fields and "no family, no base kit", not an error. The journeys module uses it for the base-kit stage, the by-authority checks and "N other licences share these requirements".
