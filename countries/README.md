# Country profiles

A country is data plus adapters, not branches in the program (spec: `docs/superpowers/specs/2026-12-26-country-profiles-and-provisioning.md`).

`countries/<CC>/profile.toml` holds what is the same for every site of a country: its lane, timezone,
phone code, languages, legal footer fields and mail recipe. A customer's own details (name, host, brand,
pack) go in a customer file kept outside the repository; see `customer.toml.example`.

## What a profile may hold

Data only. **Never** a key, a password, a person's name, a company number, an address or an e-mail. Those
belong to the customer's company and are typed on the server by the people who own them.

## Provisioning

`deploy/karb-provision --country PT --customer FILE --binary PATH` makes one site from a profile and a
customer file, using `karb-ctl`. It is safe to run twice: the second run says it has nothing to change.
`--dry-run` prints the plan and changes nothing. The steps, in order:

1. checks (profile, customer file, binary, name, host, port);
2. the site config, written before the first start (lane and country cannot change afterwards);
3. the line in the instance list;
4. the instance itself (`karb-ctl provision`);
5. for a site that was just made: the data folder is set aside, the database is migrated, the brand
   folder is placed and the starter pack is applied *before* the site's first start with content, then
   the site starts (a pack does not apply to a site that already has content);
6. a web-server block is **written to a staging file, not installed**;
7. it prints the DNS and mail records to add, and the command for the owner's one-time setup link.

**The order must stay as it is:** config, then migrate, then pack. The site's currency will be fixed by the first command that runs on a new database, so nothing may start the site or touch its database before the config is written.

**The dashboard languages key.** The profile lists `dashboard_offered`; the script writes it into the config as `dashboard_languages` only after asking the program: a program that does not know the key refuses to start on it (unknown keys are refused). **Rollback point:** to go back to an older program, remove that line from the site's config first, then roll back.

**The currency key is never written today.** Newer programs accept an optional `currency` key in the site config, but a program that does not know it refuses to start on it, even for `IRR`, so a rial site must not get one while a way back to an older program is wanted. The bare way back (start the older program on the upgraded database) is to v0.18.35 only: v0.18.34 does not start on a database that went through the migration of #1376. To v0.18.34 only the backup from before the upgrade works, and its config file is separate from the database, so the key rule protects both ways. The profile's `currency` is documentation. When euro opens, the script writes the key for non-rial profiles only, after asking the program as it does for `dashboard_languages`.

**Later:** `karb-ctl provision --no-start` would let step 5 skip the set-aside of the first data folder. It is done when a second site needs it.

It never changes DNS, never installs a web-server block, never restarts the web server, and never reads
or prints a secret. Running it against a real server is a named step for the operator.

## Test

`deploy/test-provision.sh` runs the whole thing in a temporary root, with a stand-in `karb-ctl`. With
`KARB_BIN=/path/to/karb` it also runs the real program for the migrate and pack steps.
