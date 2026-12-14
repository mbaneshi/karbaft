# Pack format (`pack.json`)

A pack seeds a site: `karb pack apply <name-or-dir> [--dry-run]`. It only
adds what is missing; the owner's edits are kept. Top-level keys: `id`,
`version`, `theme`, `brain`, `site`, `chrome`, `pages`, `posts`, `plans`,
`seed`. Images live in `media/` next to `pack.json` (see `crates/server/src/pack.rs`).

## Seed rows

`seed` ships rows of any entity type, so an industry pack can carry its setup
as data (a clinic: its location, doctors, services and weekly hours). Rows are
created in order through `<type>.create` as the pack's actor, so validation,
hooks and events apply. If the type's module is absent or disabled, apply stops
with `pack needs module <id>` before writing anything.

- `key` names the row inside the pack. A string value exactly `"@<key>"` becomes
  the id of the row seeded (or found) under that key. The key must come earlier;
  an unknown one is an error before any write.
- **Identity.** Each `(pack id, key)` is recorded in the `pack_seed` table with
  the row it made or found. A key already recorded is never seeded again: if the
  owner edited the row, the edit stays (its id is reused for `@key`); if the
  owner deleted it, it is not recreated, and neither is a new row that refers to
  it with `@key`. So re-applying a pack never duplicates or resurrects rows.
- Only for a key not recorded yet (a site seeded before the ledger existed) is
  a row found by data: an existing row of the type with equal values for every
  key in the seed's `data` (a `null` equals a missing field) is taken as that
  row and recorded. Keep `data` to what identifies the row; for a singleton such
  as `booking_settings`, that is just `{"key": "site"}`.
- **No personal data.** Types that hold personal data (any type with a
  retention rule or intake fields, e.g. `booking`, `lead`) cannot be seeded:
  apply stops with `pack may not seed personal data: <type>` before any write.
- **Partial failure.** Checks (modules, keys, `@key` references, personal
  data, media) run before any write. A row that then fails its own validation
  stops apply with the error, and the rows created before it stay (each is its
  own command, recorded in the ledger). Fix the pack and apply again: the rows
  already made are kept and apply continues from the failed one.
- A dry run prints `+ seed <type> <key>` (would add) or `= seed <type> <key>` (there).
- Not for seeding a settings group; those have their own keys (`site`, `chrome`, `brain`).

```json
"seed": [
  {"type": "location", "key": "clinic", "data": {"name": "کلینیک", "timezone": "Asia/Tehran"}},
  {"type": "provider", "key": "dr", "data": {"name": "دکتر نمونه", "location": "@clinic"}},
  {"type": "service", "key": "visit", "data": {"name": "ویزیت", "duration_min": 30,
    "location": "@clinic", "start_step_min": 15, "buffer_after_min": 10}},
  {"type": "provider_service", "key": "dr-visit", "data": {"provider": "@dr", "service": "@visit"}},
  {"type": "availability_rule", "key": "dr-sat-am", "data": {"provider": "@dr",
    "weekday": "sat", "start": "09:00", "end": "13:00"}},
  {"type": "booking_settings", "key": "site", "data": {"key": "site"}}
]
```

A page with a `{"type": "booking", ...}` block (slug `nobat`) and a menu link
in `chrome` complete a clinic pack. See `crates/server/tests/fixtures/clinic-pack/`.
