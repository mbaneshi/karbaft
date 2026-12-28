# Pack format (`pack.json`)

A pack seeds a site: `karb pack apply <name-or-dir> [--dry-run]`. It only
adds what is missing; the owner's edits are kept. Top-level keys: `id`,
`version`, `modules`, `theme`, `languages`, `brain`, `site`, `chrome`, `pages`, `posts`,
`posts_in`, `plans`, `seed`, `imports`. Images live in `media/` next to `pack.json` (see `crates/server/src/pack.rs`).
Made-up content lives in a second file, `demo.json`, and needs `--demo` (see "Demo data" below).

## Modules

`modules` lists the modules the business uses, e.g. `["appointments", "leads"]`
for a clinic or `["shop", "leads"]` for a store (#366). The first apply, on a
site with no theme yet, turns exactly those on and every other module off, so
the owner's menu shows only what the business uses; the owner can switch the
rest on under «امکانات سایت» (the full CRM, say). After that the dashboard owns
the switches: applying a pack again switches on a listed module that is off
and never switches one off. Every pack
in `packs/` lists its modules (the every-pack test checks it and the resulting
menu); a pack without the key (the operator's own `sites/karbaft.ir`) leaves
every module as it is.

With `--demo`, the nine industry packs also switch on `faq`, with five or six questions as `faq_item` rows, and the dental, dental-leads, law-office and engineering packs switch on `knowledge`, with three or four notes as `kb_source` rows. Both modules are in every build. These rows are what the owner sees under «پرسش‌های متداول» and «منبع‌های دانش» in the dashboard; a visitor sees questions only where a page has an `faq` block, which holds its own copy of the text. Where a pack's home page has such a block, its `faq_item` rows start with the same questions.

- A name not in this build stops apply with `pack needs module <id>` before
  any write. `site` (the kernel) and `fleet` (the control room) may not be
  listed.
- `fleet` is the operator's only: a site without `[control_room]` boots with it
  off, a pack switches it off there, and on the control room a pack leaves it
  alone.
- Switches are read when the server boots: `karb-ctl pack-apply` restarts a
  running site afterwards. A dry run prints `+ module <id> on|off` for a switch
  it would make and `= module <id> on|off` for one already so. On a seeded
  site, a module that is on but not in the list prints
  `= module <id> on (not in the pack's list)`.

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

## Imports

Imports are for data that has no record type, such as the licence catalogue. A module keeps such data in side tables, so `seed` cannot fill them. A pack loads it with `imports`:

```json
"imports": [
  {"key": "licence-catalogue", "command": "licenses.import",
   "input": {"licenses": [ ... ], "derive": true}}
]
```

- `command` must be a `<module>.import` command of a module the pack lists, as for `karb data import`. Anything else stops apply before any write.
- A module that holds personal data (a record type with a retention rule or intake fields, such as `leads`) may not be imported into: apply stops before any write with `pack may not import personal data: <module>`. Sample people go in the seed rows of `demo.json` (below). `input` is the command's input as one object (for licences: `docs/guides/licenses-import.md`; set `derive` so the families and the base kit are worked out).
- It runs through the command registry as the pack's actor holding only `<module>:manage`, after the seed rows. The command's own checks and audit apply.
- **Once.** Each `(pack id, key)` is recorded in the `pack_seed` table. An import already recorded is never run again, so applying the pack again does not overwrite what the owner loaded or changed since. Import keys share the ledger with seed keys: a key may not be used by both.
- A dry run prints `+ import <key>` (would run) or `= import <key>` (already run).
- The import command decides what a first run does to rows already there. `licenses.import` replaces a licence with the same id and keeps the others.

**Journeys** need nothing of their own. A journey is not stored: `/assessment?l=<licence id>` and `/roadmap?l=<licence id>&who=person|company|foreign` build the staged roadmap from the licence's items when the page is asked for. So a pack gives a site a journey by importing a licence with items and linking to those addresses (the showcase pack's home page does).

## Demo data

A demo site should show each part of it holding something. Without `--demo` an apply adds none of the made-up content described here: no sample enquiries, extra posts, questions, knowledge notes or licences. The sample rows packs already had (shop products, booking doctors and services, one post) come without the flag.

- **A separate file.** `packs/<name>/demo.json`, beside `pack.json`, with any of these keys:
  - `modules`: module ids added to the pack's list (the pack must have one);
  - `posts`: the same shape as in `pack.json`;
  - `seed`: seed rows of the types below;
  - `imports`: the same shape as in `pack.json`.
- **A flag.** The file is read only with `karb pack apply --demo`. Without the flag it is not opened. A pack without the file applies as usual with the flag and prints `pack <id> has no demo data`. The built-in `professional` pack carries its `demo.json` inside the binary, so `--pack professional --demo` adds it too.

With the flag the demo data joins the pack before it is applied, so posts, content rows and imports are filled, checked, previewed and recorded like the pack's own. A key or a post slug may not be in both files.

A seed row in `demo.json` is one of two kinds. Any other type (a booking, say) is refused, and the refusal names it.

- **Content:** `faq_item`, `kb_source`, `shop_category`, `shop_product`, `shop_delivery_method`, `shop_settings`, `location`, `provider`, `service`, `provider_service`, `availability_rule`, `booking_settings`, `seo_site`, `seo_meta`, `redirects_rule`, `alias`.
- **Sample people:** enquiries (`lead`), purchase requests (`shop_request`) and the CRM's six (businesses, contacts, opportunities, activities, growth assets, outreach drafts). Such rows look like personal data, so they must never reach a real customer's site: `pack.json` still refuses the personal types.

```json
{"seed": [
  {"type": "lead", "key": "demo-lead-1", "data": {"name": "مریم نمونه", "phone": "09700000101",
    "message": "برای جرم‌گیری وقت می‌خواستم. (پیام نمونه)", "consent": true, "page": "contact", "status": "new"}},
  {"type": "shop_request", "key": "demo-request-1", "data": {"name": "لیلا نمونه", "phone": "09700000163",
    "product": "@bowl-turquoise", "page": "products"}}
]}
```

**Every sample licence is marked in its id.** Each `id` in a `licenses.import` of `demo.json` starts with `nemooneh-` (`DEMO_LICENCE_PREFIX`), or the file is refused. Those licences do not count as loaded when the site decides whether a module that shows them may be sold.

**Every sample person is made up on its face.** The file is refused when it is read, before the site is opened, unless, in those rows:

- every `name` holds the word «نمونه» (a person or a business);
- every `phone` and `mobile` is text: `09700000` plus three digits, in Latin digits. That is a fixed block set aside for sample rows, in the form of an Iranian mobile (`09` and nine more digits). The prefix is one constant, `DEMO_PHONE_PREFIX` in `crates/server/src/pack_demo.rs`. Use each number once in a file;
- no row has an `email`, a `bale_id` or a `website`: a demo row carries no way to reach anyone.

The rules on `name`, `phone`, `mobile`, `email`, `bale_id` and `website` hold at any depth in a row's `data`. The refusal names the row and the field, never the value. A test (`crates/server/tests/pack_demo.rs`) checks these rules over every `packs/*/demo.json`, and that every sample person has a name and a phone. Start their keys with `demo-`, and say "(نمونه)" in free text.

How sample people behave:

- They are created through `<type>.create` after the pack, so validation and hooks apply. The actor is `system:pack-demo` (`DEMO_ACTOR` in `crates/server/src/pack_demo.rs`), of the system kind; the event log shows it as who made each row.
- **A demo site alerts nobody.** An enquiry or a purchase request normally queues a Bale and an SMS notice to the site's owner. The two hooks raise no owner notice when the actor is `system:pack-demo`. A test applies every pack with `--demo` on a site whose owner has Bale and SMS set: the outbox stays empty, also after the due jobs run.
- `@key` may name an earlier demo row or one of the pack's seed rows (a product, for a purchase request).
- They use the same ledger as seed rows: a second `--demo` apply adds nothing, an edited row keeps its edit and a deleted row stays deleted. Demo keys share the ledger with the pack's seed keys.
- A demo row is never matched to an existing row by its data: a real visitor's row is never taken for a sample.
- Checks (types, modules, keys, `@key`) run before anything is written. `{{key}}` placeholders are not filled in sample people.
- A dry run prints `+ demo <type> <key>` or `= demo <type> <key>`.

**Demonstration packs.** A pack with `"demo_only": true` (`showcase`) is refused without `--demo`, before anything is written. The demo form does not offer it.

**A sample site says so.** `karb pack apply --demo` (not with `--dry-run`, and not when the apply is refused) writes the file `sample-site` in the site's data folder, before the first made-up row. If it cannot be written, the apply stops with no made-up content added. A server that finds the file at start shows «این سایت نمونه است و برای نمایش ساخته شده» above the header of every public page (in Arabic or English on those pages), answers with `noindex` and serves an empty sitemap. No pack or dashboard setting turns it on or off. For the operator:

- The server reads it at start: restart after adding or removing it. `karb-ctl pack-apply` restarts a running site, but not when the apply fails; then restart by hand.
- The file lives only in the data folder. `karb-ctl backup` and `restore` carry the database and the `storage`, `engine`, `themes` and `apps` folders (`karb backup` alone, the database only); none of them carries `sample-site`, and a restore neither adds nor removes it.
  - A client's database restored into an old demo folder shows the line and `noindex`: run `demo-remove` (below), or delete the file, and restart.
- Demos that already exist keep the notice inside their pages, so they are not silent; they lack `noindex` and get it when you create the file once (any content) and restart.
- When a demo is bought, `demo-remove` (next) turns the same site into the client's. Delete the file by hand only when no invented content is left.
- A site theme that replaces `base.html` must carry the line itself.

**When the customer buys: `karb pack demo-remove --config <site.toml> [--pack <name|dir>]`.** On a `karb-ctl` host: `karb-ctl exec <site> -- pack demo-remove …`. `--pack` is the pack applied with `--demo` (the second word in `sample-site`); only a built-in pack can be left out. It may run beside a serving site. In this order:

1. Take a copy: `karb-ctl backup <site>`. Deleted rows come back only from that copy (restoring it needs `sample-site` created again).
2. Run with `--dry-run` and read the list.
3. Run it for real.
4. Restart the server.

A site with no `sample-site` file is **only listed**: nothing is deleted without `--remove-unmarked`. A real business seeded when a pack's `pack.json` still held its goods can match the keys a newer `demo.json` uses, so give the flag only for a site you know is a demo.

- **Removed**, through `<type>.delete`: the content rows, sample people and posts of `demo.json` that nobody has changed or translated.
- **Kept and listed:** edited rows; what a visitor or the owner added (a request for a sample product keeps both); rows a kept row refers to; imports (the sample licences have no delete command); modules the demo switched on; uploaded files. The theme, pages, menu and settings of `pack.json` are not demo data and stay, so review a `demo_only` pack's pages.
- **The template's own rows are never deleted.** One still as made that says «نمونه» (not «نمونه‌کار», «نمونه‌برداری» or «نمونه‌گیری») is made-up: listed, and it holds the mark until edited or deleted. The rest still as made are counted by type in one line before the mark's, «these rows came with the template, check their names and hours before the site goes to a client», which holds nothing.
- **Two demo packs:** the other pack's demo rows hold the mark; run again with its `--pack`. A row whose module is off (switch it on) or whose type the program lacks is kept too, and `--dry-run` says so.
- **The mark goes last.** While a made-up item stays, `sample-site` stays too, unless `--accept-kept` is given; the items are then printed as warnings. When the mark goes, `public_sample` is switched off as well, so the client's forms are not silently discarded.
- Running it again is safe. A later `apply --demo` does not bring removed rows back.

**A public sample keeps nothing.** `--demo` alone changes no form: a demo made for one customer takes requests like any site. For a sample that strangers walk into, switch on «نمونهٔ عمومی: فرم‌های بازدیدکننده بسته است», in the dashboard under «نمونهٔ عمومی» or with `karb pack apply --public-sample`. It is off by default, holds from the next request with no restart, and is turned off again in the dashboard.

- Every POST, PUT, PATCH and DELETE is answered before any handler: a form gets a page saying the request was not recorded, with a link to https://karbaft.ir/contact; a script gets the same sentence as a `403` problem (`sample.discarded`); the visit beacon gets an empty `204`.
- Still open: the owner's password sign-in and setup link, the dashboard (`/v1` with its session, `/admin`) and uploads (`/blob/`). Phone-code sign-in, members' `/u/` sign-in and the chat bot are closed. A demo tracking link `/d/` redirects but notes no open. Page views are still counted.
- Only then does every answer carry `x-karb-sample-intake: discarded`, and the demo ledger lists a site only when its answer carries it: a public demo needs the switch on.

**What a demo job must pass.** The job that builds a demo site (`deploy/karb-job-runner`) is the one caller that should add `--demo` to its `karb pack apply` call, and only for a demo site; the flag is passed by hand until the job carries it. A customer's site, or a demo that is being turned into one, is applied without it. The flag is off by default so that forgetting it leaves a site clean.

Every pack in `packs/` ships a `demo.json`: two or three enquiries that fit the industry, two purchase requests where the shop is on, two more posts and some questions. The showcase pack's holds all of its content.

## The showcase pack

`packs/showcase` turns on every business module of the default build (`leads`, `appointments`, `shop`, `licenses`, `journeys`, `seo`, `redirects`, `aliases`, `faq`, `crm`, `knowledge`). Its `pack.json` holds the theme, settings, menu and pages. Applied with `--demo` it puts data in each module, so each screen and public page can be seen working: three posts, a shop, a small booking setup, FAQ items, knowledge notes, SEO rows, two redirect rules (`/shop`, `/news/*`), two aliases, ten made-up licences (three families, a base kit of four checks), three enquiries, two purchase requests and a small CRM set (three businesses with a contact and an opportunity each, four activities, two growth assets and two outreach drafts). Without the flag the site has its pages and settings only; the pages' links to licences, the sample roadmap and the old addresses then lead nowhere. It needs the default build: a build without one of those modules refuses it with `pack needs module <id>`. Its shop rows are the handicrafts pack's.

## Languages

`"languages": {"base": "fa", "enabled": ["en"]}` sets the site's base language and the extra languages it may be offered in (`fa`, `ar`, `en`). It is applied first, before any text, and only when the site has no `languages` setting yet. A pack whose base language differs from the site's is refused once the site has pages or posts. Translations are not part of the pack: load them with `karb translations import` (`docs/guides/translations-file.md`).

### Posts written in an extra language

`"posts_in": {"en": [ ...posts... ]}` seeds posts that were written in one of the site's extra languages and have no base-language version. Each is listed and served only under its language (`/en/blog/<slug>`, the English blog, a posts block on an English page, the sitemap); the base blog does not show it and `/blog/<slug>` is not found. The language must be one of the site's extra languages, as the site has them or as this pack's `languages` sets them: otherwise apply stops before any write. A post is still added by slug only when missing.

Use `posts` for the base language and translations (`karb translations import`) for a post that exists in both. Use `posts_in` for an article that exists in one extra language only.

## Vars

`karb pack apply --vars <file>` fills the pack's `{{key}}` placeholders from a file of `key=value` lines, in one pass, as data. This is how a demo is made to look like one business's site. A dry run prints each filled string under the item it lands in (`  page home: …`, `  site site: …`, `  chrome chrome: …`, `  brain brain: …`).

| Key | What it is | Form |
| --- | --- | --- |
| `business_name` | The business's name | up to 100 characters |
| `city` | Its city | up to 100 characters |
| `phone` | Landline | 4 to 20 digits, `+`, `-`, spaces; Persian digits are turned into Latin ones |
| `mobile` | Mobile | the same |
| `owner_mobile` | The owner's mobile when `mobile` holds the shop's number: told of requests, never printed | the same |
| `address` | Street address | up to 200 characters |
| `map_link` | A link to a map service (Neshan, Balad) | `https://…`, up to 300 characters |
| `instagram` | The Instagram page | a name, `@name` or its `instagram.com` link; filled as `https://instagram.com/<name>` |
| `hours` | Working hours in one line | up to 80 characters |
| `tagline` | The line under the site's name | up to 100 characters |
| `open` | Opening hours for booking | days `sat`…`fri` and times, `sat-wed 09:00-13:00,16:00-20:00; thu 09:00-12:00`, up to 200 characters |
| `bale` | The Bale chat | `@name` or a name (filled as `https://ble.ir/<name>`), or an `https://` link |
| `holidays` | When the business is closed, as a sentence | up to 120 characters |
| `provider_1` … `provider_9` | The names of the pack's providers, in its order | up to 60 characters each |

Every value is one line with no control characters; the file is at most 2048 bytes. An unknown key, a key given twice or a value of the wrong form refuses the whole file before the site is opened, and the refusal names the line and the key, never the value.

In a pack:

- `{{key}}` fills with the value, or with nothing when it is missing.
- `{{key|text}}` fills with `text` when the value is missing or blank. Use it wherever the pack must read well on its own; make the text say it is a sample («۰۹۰۰-… », «(نشانی نمونه)»). The text may not hold `}}`.
- `"field": "{{key?}}"` (the whole value) takes the member out when the value is missing. Use it for a field that may not be empty, such as a contact block's `map_href` or `phone`.
- `{{phone_tel}}` and `{{mobile_tel}}` are the number with only its digits and a leading `+`, for a link: `"href": "tel:{{mobile_tel|+989000000000}}"`.

The dental, dental-leads and engineering packs use every key up to `tagline`.

The last four keys are for a details file only (the control room's form and a recipe do not take them), and a `karb` from before them refuses the whole file. A missing `{{key?}}` as a link's `href` takes the whole link out.

What the keys do to booking:

- `open` gives every provider those hours, and fills `{{hours}}` with the Persian sentence when `hours` is not given. A site that already has booking hours keeps them.
- With any `provider_N`, the providers with no name are left out with their hours; a service nobody else offers is left out of booking, and the apply says which.
- A details file applied without `--demo` or `--public-sample` and without `open` is a customer's site: the pack's sample hours are not added.
- Such an apply ends with each line of the site that still says «(نمونه)».

## Directions: other looks for the same pack

A pack can ship more than one look. The pack as written is the direction `default`; each entry of `directions` is another one, as data:

```json
"directions": [
  {
    "id": "calm",
    "label": "آرام و روشن",
    "about": "آبی ملایم با خط استعداد؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.",
    "theme": { "preset": "custom", "primary": "#2B5F8A", "accent": "#5FB49C", "look": "minimal", "type_pair": "estedad", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1 },
    "variants": { "home": { "hero": "centered", "home-services": "list" } }
  }
]
```

- `id`: lowercase letters, digits and `-`, 2 to 31 characters, unique in the pack, never `default`.
- `label` and `about`: what a person chooses it by, in Persian.
- `theme`: a whole theme, used in place of the pack's.
- `variants`: page slug, then block id, then the variant that block takes. Every page and block named must exist in the pack. Nothing else changes: the words, pictures, pages and seed rows are the pack's.

Choose one when the pack is applied:

```
karb pack apply --config site.toml --pack packs/dental --direction calm
```

It prints `direction calm: آرام و روشن` first. An unknown id is refused, with the choices, before the site is opened. Like the rest of a pack, a direction only lands on a site that has no theme and no such page yet; it does not restyle a site that is already seeded.

List the choices, for a person or for a form (the demo form can offer them from this):

```
karb pack directions --pack packs/dental          # id<TAB>label<TAB>about, `default` first
karb pack directions --pack packs/dental --json   # [{"id","label","about"}, …]
```

The dental, dental-leads and engineering packs each ship two directions beside `default`: `calm` and `warm`; `blueprint` and `earth`. A test applies every direction of every pack to a fresh site, so a theme or variant that the site would refuse fails there.

## Placeholder pictures

A pack's pictures are placeholders the owner replaces: a plain gradient with a simple shape and a caption such as «عکس مطب شما». They are drawn by `scripts/pack-placeholders.py` (Pillow with libraqm and WebP; the repository's Vazirmatn font), which lists every file per pack and writes it into the pack's `media/` folder. No photo from the web and no generated face goes into a pack. Add a picture by adding a line to the script's list and running it; `scripts/pack-placeholders.py --check` fails if a listed file is missing.

## A variant without booking

`packs/dental-leads` is the dental pack for a build without the `appointments` module (#613; karbaft.ir's own production build carries every default module since FD-60, `appointments` included): the same look, pages and pictures, with no booking page, no booking rows and every "book online" link turned into the request form. A test (`dental_leads_is_the_dental_pack_without_booking` in `crates/server/tests/demo_packs.rs`) keeps the two in step on modules, pages, links and pictures; the wording is kept in step by hand.

## Showcases

`showcases/<name>/` holds finished sample sites of made-up businesses. They are not built into the program. `scripts/package-showcases <tag> [out-dir]` writes `karb-showcases-<tag>.tar.gz` from a release tag. Unpack it and pass a folder's path:

```
tar -xzf karb-showcases-<tag>.tar.gz
karb pack apply --config site.toml --pack showcases/showcase-dental
```

## A site's export is also a pack

`karb pack apply --pack <dir>` also takes a directory that `karb home export`
wrote (it has `HEAD.json` and `modules.json`, and no `pack.json`):

```bash
karb home export --config site.toml --dir ./site
```

```bash
karb pack apply --config other.toml --pack ./site --dry-run
```

The rule is the same: it adds what is missing and never overwrites, and what
the owner deleted after an apply is not brought back. Rows keep their ids, so
an export of an empty site after the apply writes the same files (`HEAD.json`
aside). A pack page or post is the exception: it is added by its address, so a
deleted one comes back when that pack is applied again.

The home names pictures (by the ids its records hold) and does not carry
their bytes: the backup carries them, and a rebuild lists every named picture
the site does not have.

- **What is left to enter is printed** (`to enter:` lines): an owner account,
  staff with their services and working hours (nothing can be booked without
  them), payment details, where alerts go, and missing pictures.
- **First read, later written.** `currency.json` (the money the amounts are
  in; a site with another one refuses the home) and `pack_ledger.json` (which
  rows a pack has made) are read by this release and written by none yet, so
  that a home still rebuilds a site after a step back. Until then the list to
  enter says to check the currency, and a pack applied after a restore may
  bring back a deleted sample.
- **All or nothing.** The apply is first rehearsed on a temporary copy of the
  database in the site's data folder. If anything is refused there, nothing is
  written. A dry run prints what the rehearsal did.
- **A whole export only.** `MANIFEST.json` must agree with the files: a
  missing, changed or unlisted file, an unfinished export or an unknown list
  format is refused. After a change by hand or in git, pass `--edited`: it
  lists the files that differ and still refuses a missing one.
- **Nothing is dropped in silence.** A module or a field this version does not
  know is refused. A row or a translation the site has no place for is printed
  with the reason.
- Only the record types and settings groups an export may write are read.
  `definitions/` is not applied. `--vars`, `--direction`, `--demo`,
  `--primary` and `--accent` do not apply. A translation that was out of date when exported arrives marked up to
  date.
