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
- A row is already there when an existing row of the type has equal values for
  every key in the seed's `data` (a `null` equals a missing field). Its id is
  reused and nothing is written, so a second apply adds nothing. Keep `data` to
  what identifies the row; an owner-edited field in it makes the row new again.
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
  {"type": "booking_settings", "key": "site", "data": {"key": "site", "online": true}}
]
```

A page with a `{"type": "booking", ...}` block (slug `nobat`) and a menu link
in `chrome` complete a clinic pack. See `crates/server/tests/fixtures/clinic-pack/`.
