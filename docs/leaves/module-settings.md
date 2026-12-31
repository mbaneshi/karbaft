# Settings of a module and facts of the site: the names (step 3)

On `dev` 97fed9c54. Names only, for F. Nothing is written yet.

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

## The names

- `m.settings::<G>()` in `register`. `G::GROUP` is the module's id, or begins with it and `_`, so it cannot take `site`.
- `read.settings::<G>()`, `tx.settings::<G>()`: the module's own group only; its default when there is no row. A group of
  a module that is off is neither listed, read nor written through the settings API.
- `read.site()`, `tx.site()`, `hook.site()` give a `Site`:

| field | today a module asks with | when there is no row |
|---|---|---|
| `country: Country` | `country_in` (crm, leads, shop) | Iran; an unknown one is an error |
| `currency: Currency` | `currency_in` (crm, shop), `ensure_rial` (charges) | rial |
| `zone: Tz` | `zone_in` (appointments, charges, content, crm) | Tehran |
| `lang: Lang` (base) | `base_lang_in` (appointments, shop), `hook.base_lang` (leads) | Persian |
| `messages: bool` | `messages_go_out` (appointments) | yes (Iran) |

`mobile_in` and `ensure_rial` stay as they are: they act on the answer and are not facts.

## For F to say

1. `control_room` is the server's group and fleet reads one value of it. Not a fact of the site: it waits, or fleet takes
   the group. My proposal: it waits.
2. `site()` once per call, all five at once (four short reads), or a field each. My proposal: all at once.
