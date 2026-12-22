# Pack format (`pack.json`)

A pack seeds a site: `karb pack apply <name-or-dir> [--dry-run]`. It only
adds what is missing; the owner's edits are kept. Top-level keys: `id`,
`version`, `modules`, `theme`, `languages`, `brain`, `site`, `chrome`, `pages`, `posts`,
`plans`, `seed`. Images live in `media/` next to `pack.json` (see `crates/server/src/pack.rs`).

## Modules

`modules` lists the modules the business uses, e.g. `["appointments", "leads"]`
for a clinic or `["shop", "leads"]` for a store (#366). Apply turns exactly
those on and every other module off, so the owner's menu shows only what the
business uses; the owner can switch the rest on under «امکانات سایت» (the full
CRM, say). Applying the pack again switches them back to the list. Every pack
in `packs/` lists its modules (the every-pack test checks it and the resulting
menu); a pack without the key (the operator's own `sites/karbaft.ir`) leaves
every module as it is.

- A name not in this build stops apply with `pack needs module <id>` before
  any write. `site` (the kernel) and `fleet` (the control room) may not be
  listed.
- `fleet` is the operator's only: a site without `[control_room]` boots with it
  off, a pack switches it off there, and on the control room a pack leaves it
  alone.
- Switches are read when the server boots: `karb-ctl pack-apply` restarts a
  running site afterwards. A dry run prints `+ module <id> on|off` for a switch
  it would make and `= module <id> on|off` for one already so.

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

## Languages

`"languages": {"base": "fa", "enabled": ["en"]}` sets the site's base language and the extra languages it may be offered in (`fa`, `ar`, `en`). It is applied first, before any text, and only when the site has no `languages` setting yet. A pack whose base language differs from the site's is refused once the site has pages or posts. Translations are not part of the pack: load them with `karb translations import` (`docs/guides/translations-file.md`).

## Vars

`karb pack apply --vars <file>` fills the pack's `{{key}}` placeholders from a file of `key=value` lines, in one pass, as data. This is how a demo is made to look like one business's site. A dry run prints each filled string under the item it lands in (`  page home: …`, `  site site: …`, `  chrome chrome: …`, `  brain brain: …`).

| Key | What it is | Form |
| --- | --- | --- |
| `business_name` | The business's name | up to 100 characters |
| `city` | Its city | up to 100 characters |
| `phone` | Landline | 4 to 20 digits, `+`, `-`, spaces; Persian digits are turned into Latin ones |
| `mobile` | Mobile | the same |
| `address` | Street address | up to 200 characters |
| `map_link` | A link to a map service (Neshan, Balad) | `https://…`, up to 300 characters |
| `instagram` | The Instagram page | a name, `@name` or its `instagram.com` link; filled as `https://instagram.com/<name>` |
| `hours` | Working hours in one line | up to 80 characters |
| `tagline` | The line under the site's name | up to 100 characters |

Every value is one line with no control characters; the file is at most 2048 bytes. An unknown key, a key given twice or a value of the wrong form refuses the whole file before the site is opened, and the refusal names the line and the key, never the value.

In a pack:

- `{{key}}` fills with the value, or with nothing when it is missing.
- `{{key|text}}` fills with `text` when the value is missing or blank. Use it wherever the pack must read well on its own; make the text say it is a sample («۰۹۰۰-… », «(نشانی نمونه)»). The text may not hold `}}`.
- `"field": "{{key?}}"` (the whole value) takes the member out when the value is missing. Use it for a field that may not be empty, such as a contact block's `map_href` or `phone`.
- `{{phone_tel}}` and `{{mobile_tel}}` are the number with only its digits and a leading `+`, for a link: `"href": "tel:{{mobile_tel|+989000000000}}"`.

The dental, dental-leads and engineering packs use every key.

## Placeholder pictures

A pack's pictures are placeholders the owner replaces: a plain gradient with a simple shape and a caption such as «عکس مطب شما». They are drawn by `scripts/pack-placeholders.py` (Pillow with libraqm and WebP; the repository's Vazirmatn font), which lists every file per pack and writes it into the pack's `media/` folder. No photo from the web and no generated face goes into a pack. Add a picture by adding a line to the script's list and running it; `scripts/pack-placeholders.py --check` fails if a listed file is missing.

## A variant without booking

`packs/dental-leads` is the dental pack for a build without the `appointments` module (production is built with `--features leads`, #613): the same look, pages and pictures, with no booking page, no booking rows and every "book online" link turned into the request form. A test (`dental_leads_is_the_dental_pack_without_booking` in `crates/server/tests/demo_packs.rs`) keeps the two in step on modules, pages, links and pictures; the wording is kept in step by hand.
