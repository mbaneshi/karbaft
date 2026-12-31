# Settings of a module and facts of the site: the names (step 3)

On `dev` 97fed9c54. Names only. F said yes (`a7a99ca45`, `claude/f-answers`, 31 December); this page holds the answer.
Nothing is written yet.

## Settings groups today

No module has one. `m.settings::<G>()` exists, and the kernel **refuses** a module that calls it, "until the settings API
enforces module enablement" (`module.rs`; test `module_settings_group_fails_build`). So accepting it means that too.

| group | owner | read by (beyond its own screen and `pack`, `home`) | read by a module |
|---|---|---|---|
| `site`, `chrome`, `theme` | kernel | onboarding, public pages, studio, live, proactive | |
| `languages` | kernel | language choice, translations, `base_lang` | appointments `block.rs`, raw SQL (`base`) |
| `layout`, `notify`, `ai`, `brain` | kernel | page builder; owner messages, status; AI gate; assistant | |
| `header`, `phone`, `public_sample` | server | public pages | |
| `brief`, `proactive`, `task_rules` | server | their own parts | |
| `control_room` | server | the fleet follower and API | fleet `demo.rs`, raw SQL (`provision_zone`) |

Country, currency and zone are not groups: rows the program writes itself. Three modules keep their settings as a
**record** (`shop_settings`, `booking_settings`, `crm_outreach_settings`). Step 3 leaves them: moving one changes what a
live site stores.

## Merge 1: the facts of the site

`read.site()`, `tx.site()`, `hook.site()` give a `Site`, all five read by **one query on four rows**:

| field | today a module asks with | when there is no row |
|---|---|---|
| `country: Country` | `country_in` (crm, leads, shop) | Iran; an unknown one is an error |
| `currency: Currency` | `currency_in` (crm, shop) | rial |
| `zone: Tz` | `zone_in` (appointments, charges, content, crm) | Tehran |
| `lang: Lang` (base) | `base_lang_in` (appointments, shop), `hook.base_lang` (leads) | Persian |
| `messages: bool` | `messages_go_out` (appointments) | yes (Iran) |

And two calls on what was read, with no query:

- `site.mobile("0912…") -> Option<String>` (today `mobile_in`)
- `site.ensure_rial()?` (today `ensure_rial`)

`Site` is the one new name in `core::sdk`. The old seven stay until their last user, and are counted.

One change of behaviour, accepted: an unknown stored country now also fails a read that only wanted the zone.
An unknown stored currency is still counted as rial; that is its own step, later.

## Merge 2: settings of a module, with the first part that brings a group

Not before there is a user (the smaller of `brief` and `task_rules`).

- `m.settings::<G>()` in `register`. `G::GROUP` is the module's id, or begins with it and `_`. A built-in part may keep
  its old stored name (`brief`, `proactive`, `task_rules`, `header`, `phone`), from a short list that is read. Two groups
  of one name are refused at start.
- `read.settings::<G>()`, `tx.settings::<G>()`: the module's own group only; its default when there is no row. A module
  only reads; writing stays `settings.update`, with its version and history.
- A group of a module that is off is not listed, read or written through the settings API. The backup (`home`) still
  carries it, held by a test.
- No key or password in a group: whoever has `settings:read` sees it.

`control_room` waits for the row Control room to leave the server.
