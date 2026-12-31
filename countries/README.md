# Country profiles

A country is data plus adapters, not branches in the program (spec: `docs/superpowers/specs/2026-12-26-country-profiles-and-provisioning.md`).

`countries/<CC>/profile.toml` holds what is the same for every site of a country: its lane, timezone,
phone code, languages, legal footer fields and mail recipe. A customer's own details (name, host, brand,
pack) go in a customer file kept outside the repository; see `customer.toml.example`.

The program also reads `[country]` and `[phone]` at build time (`crates/countries`): how a typed number is
read. A new or changed file takes effect with a release; a file that lacks a key stops the build.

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

**The currency key.** The profile's `[money] currency` is the site's currency, and it is fixed for good: the first command that opens a new database stores it, a missing key means rial, and nothing changes it afterwards (ADR 0609, decision 2). So the script asks the program first, on a throwaway config in a throwaway folder, whether it accepts `currency = "<profile currency>"`:

- accepted: the key is written into the site config before anything touches the real database, and the output says so;
- not accepted: the script stops before anything is made, with one sentence (this program cannot make a EUR site, and a site made now would stay rial for ever; exit 6). `--accept-rial` goes on anyway, for a site that will never show a price;
- a rial profile (`IRR`) never gets the key, as before: a program that does not know it refuses to start on any `currency` line, which would also close the way back to an older program. The bare way back (start the older program on the upgraded database) is to v0.18.35 only: v0.18.34 does not start on a database that went through the migration of #1376. To v0.18.34 only the backup from before the upgrade works, and its config file is separate from the database;
- after the site is made the script reads the stored currency back (it needs `sqlite3`) and compares it with the profile; a difference is an error (exit 7), and the only repair is to make the site again.

**Later:** `karb-ctl provision --no-start` would let step 5 skip the set-aside of the first data folder. It is done when a second site needs it.

It never changes DNS, never installs a web-server block, never restarts the web server, and never reads
or prints a secret. Running it against a real server is a named step for the operator.

## Test

`deploy/test-provision.sh` runs the whole thing in a temporary root, with a stand-in `karb-ctl`. With
`KARB_BIN=/path/to/karb` it also runs the real program for the migrate and pack steps.
