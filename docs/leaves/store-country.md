# The stored country: the repair

Session `provision-fixes`, 28 December, on `claude/store-country` (from `d0d7891c7`). No migration, no new name, +0 kernel lines.

1. **Who reads the stored row** (`v0.18.35` and `d0d7891c7`): only `country_in` (sign-in codes, phone fields, messages, shop address) and `messages_go_out` (its `sms` key). Nothing outside the kernel reads the row itself.
2. **A value that is neither `IR` nor `PT`:** both versions read it, without a word, as Iran.
3. **No version can write one:** the type has two values, the config loader refuses a third before the database is opened (`v0.18.35` too), and every start rewrites the row from the config. So no "read first, write later" is needed for this repair.
4. **A wrong `PT` in a site today:** none can come from this code. A row says `PT` only if that site's config said `PT`; only a config typed wrong by a person could be at fault. Nothing was changed.
5. **One thing kept against your words:** a *missing* country (no config key, no row) is still Iran. That is how every Iranian site is stored; refusing it would stop them.

**Now:** the writer stores the chosen country's own code, taken from the type, so no list is repeated that could fall behind; a stored row that is unknown or unreadable is refused with a sentence, and an unreadable one lets no message out. Tests: `crates/core/tests/store_country.rs`; the two "refused" tests are red on today's code. A third country cannot reach the writer until the country file exists, so no test drives it.
