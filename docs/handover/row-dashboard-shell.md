# Dashboard shell, name by name

31 December, on `claude/row-shell`: `train/2` `55924c08f` with the view move (`200fa35e2`) merged in. All eight files
read whole. Line counts are whole files, tests included; the doors are the map's own list
(`LEAVES_ROW="Dashboard shell" cargo test -p karb-core --test leaves_map -- --nocapture`). The kernel's list is
`docs/architecture/kernel-closed-list.md` on `claude/f-answers` (`dd137b602`). "Not built" means: not in the tree of
this branch.

## In short

2,561 lines, 62 doors.

| | Lines | Files |
|---|---|---|
| Goes now | 0 | none |
| Needs a door | 984 | `api/overview.rs` 348, `api/onboarding.rs` 526, `whats_new.rs` 110 |
| Stays | 1,577 | `core/view.rs` 815, `api/daftar.rs` 312, `admin.rs` 287, `api/views.rs` 136, `module_reads.rs` 27 |

- **Nothing is moved on this branch.** Every file reaches a name that no module or shared program may use, so a move
  would be in name only.
- Of the lines that stay, 599 are already decided (`admin.rs`, `daftar.rs`: the closed list, §5). The other 978 are
  proposals of this page.
- `LEAVES.md` is as the view move left it. Taking `admin.rs` and `daftar.rs` out of the row is writing down a
  decision, not a move; it waits for the kernel session's word.

## Goes now

None.

## Stays

| File, names | What it does | Why it stays |
|---|---|---|
| `core/view.rs`: `ViewDecl`, `ViewVariant`, `ViewFixture`, `ViewAccepts`, `Offer`, `ReadDecl`, `Shape`, `register`, `remove`, `offer`, `offered`, `offers`, `register_read`, `remove_reads`, `view`, `read`, `views_json`, `reads_json` | the registry of views, their offers and the dashboard's reads | the kernel asks `view::read` itself when a source is declared (`core/site/source.rs`); `m.view` would open `register` to a module, the registry remains |
| `core/view.rs`: `VIEW_ROOT`, `Writer`, `limits`, `check_view`, `rules`, `apply`, `ASSISTANT_OPS`, `view_prefix` | checks and edits a view tree | stands on the page tree (`site::node`, `site::change`, `site::action`); the engine checks the assistant's answers with it |
| `server/admin.rs`: `Dashboard`, `ENCODINGS`, `wants`, `encoding_for`, `admin_router`, `PERSIAN_TAG`, `PORTUGUESE_TAG`, `serve`, `branded`, `manifest`, `respond`, `respond_as` | hands out the built dashboard | the server's own work (closed list, §5) |
| `server/api/daftar.rs`: `routes`, `From<DaftarError>`, `entities`, `allowed`, `PERM_TABLES`, `may_open`, `spec_for`, `owner_with`, `ctx`, `readable_tables`, `tables`, `rows`, `row`, `row_history`, `reveal`, `export`, `run_query` | the HTTP side of `karb-daftar`, which is a crate already | sees every table by purpose (closed list, §5) |
| `server/module_reads.rs`: `install_module_reads`, `MODULE_READ` | puts the modules' `.screen(..)` reads into the registry | asks the module registry, which is the host's |
| `server/api/views.rs`: `routes`, `list` | `GET /v1/views`: the kernel's descriptions | the host hands out what the kernel holds (proposed) |
| `server/api/views.rs`: `screen_read` | `GET /v1/reads/{name}`: module on, right, filters, load | it is the host's side of `.screen(..)`; no module loads another's read (proposed) |
| `server/api/views.rs`: `items`, `SourceParams`, `literal`, `not_found` | `GET /v1/sources/{name}`: a public source's items for the editor | the same reader as a page's, under the server's time limit (`public::SOURCE_READ_LIMIT`) (proposed) |

If `api/views.rs` should leave after all, it needs `Who::Staff` (not built), the registry's two lists (not on the
closed list) and "is that module on" (not on it either).

`daftar.rs` asks `api/wallet.rs` for `may_spend`. When the wallet's dashboard half leaves, that function stays in the
server or `daftar.rs` asks the policy itself.

## Needs a door

A file moves whole. The names in it that need nothing (pure reckoning, answer shapes) go with their file.

### `server/api/overview.rs`, 348

| Name | Needs | On `train/2` |
|---|---|---|
| `routes`, `overview`, the right `site:status` | a `Who::Person` address answering `Answer::Data` | there |
| `PERMISSION` | nothing; `brief.rs` and `onboarding.rs` use it and would say the right themselves | there |
| `health`: `health::ready_checks`, `Health`, `Check` | the server's readiness checks | no door, **not on the closed list** |
| `version`: `site::VERSION`, `BUILD`, `VersionInfo` | `site().version` (the list names the version; `BUILD` is not named) | not built |
| `Migrations`: `db::migration_status`, `_sqlx_migrations`, `sqlite_utc` | a named read of the kernel's | not built |
| `Backup`: `backup::last_recorded`, `BACKUP_MAX_AGE_HOURS` | a named read of the kernel's; the hour count goes with it | not built |
| `Outbox`: `status::outbox_counts`, `outbox_waiting` | a named read of the kernel's | not built |
| `Services`, `Provider`, `Payments`: the config's `ai`, `sms`, `bale`, `zibal`, `zarinpal` | the host hands it over when it builds the program (closed list, §4) | no such hand-over yet |
| `Bale.linked`: `bot_link::list` | a named read; the table is the agent row's | not built |
| `Alerts`: `status::alerts` | it takes the whole `Config`; the server's | no door, **not on the list** |
| `Spend`: `SUM` over `ledger_entry` | a named read of the wallet's | not built |
| `jalali_month_start` | nothing (`sdk::jalali`) | there |
| `brief_channel`: `brief::channel`, `brief::recipients`, `NotifySettings` | a named read of the agent program's (no function call across) | not on `train/2` |

The other way is for the file to stay: it reports on the server, and five of its parts are the server's own facts.

### `server/api/onboarding.rs`, 526

| Name | Needs | On `train/2` |
|---|---|---|
| `routes`, `onboarding`, `confirm`: a GET and a POST, two rights | `Who::Person`, `Method::Post`; the second right asked inside (`req.may`) | addresses there; `req.may` not built |
| `confirm`: `onboarding.step_unknown` 404, `onboarding.nothing_to_confirm` 409 | `Refuse::Said` | not built |
| `confirm`: `begin_write_in`, `eventlog::append`, `NewEvent`, `Ctx` | a command with `tx.audit` | there, but **the stored row differs**: `audit` writes the command's name and an empty `changed`, today both are absent. To be decided before a move |
| `confirmed`, `seeded_setting` (`event_log`) | a named read of the kernel's ("was this set by a person") | not built |
| `steps`: `SiteSettings`, `ChromeSettings`, `NotifySettings`, `Brain` | named reads of others' settings | not built |
| `steps`, `sample_post_id`: `site_page`, `site_post` | named reads of the page program's records | not built |
| `page_facts`, `PageFacts`, `editor`, `filled`: `site::Page` | the page tree as a library under the kernel | not on `train/2` |
| `steps`: `holds_sample_text`, `sample_site::is_sample` | `site().sample`; the sample marks as a pure function (row Packs) | not built |
| `steps`, `booking_as_seeded`: `booking::MODULE`, `hours_as_seeded` | booking's own owner step, or a named read of booking's | the step: `Readiness::owner_steps` is there |
| `module_steps`: every module's `owner_steps`, `is_enabled`, `site_modules` | "what every module asks of the owner" | no door, **not on the closed list** |
| `steps`: `status::alerts`; `phone_codes.sms.configured()`; `phone_signin::phone_of`; `config.bale`, `.sms`, `.data_dir` | named reads and the config handed over | not built |
| `judged`, `take`, `Onboarding`, `Step`, `Place`, the path constants, `CONFIRMED`, `CONFIRM_PERMISSION`, `SYSTEM` | nothing (`StepState` is `sdk::OwnerStep`'s) | there |

`module_steps` is the one that decides: it walks the host's registry. Without a door for it this file stays.

### `server/whats_new.rs`, 110

| Name | Needs | On `train/2` |
|---|---|---|
| `Notes`, `Release`, `parse_version`, `releases` | nothing but `brand::current().fill` | the brand: **not on the closed list** |
| `whats_new`: a page for anyone | `Who::Anyone`, `Answer::Page`, `Refuse::NotFound`; the count of the visit is the module pages' | there |
| `whats_new`: `brand.is_built_in`, the site's base language | `site().name` or a fact of the brand; `req.lang()` | not built |
| `whats_new`: `base_ctx`, `server_error`, `not_found`, `render` of `whats-new.html` | the frame is `Answer::Page`'s | there; the template would get a module's name, so the page's bytes must be compared |

The other way is for it to stay, as `admin.rs` does: it hands out files built into the program.

## For the kernel session

1. Say whether `admin.rs` and `daftar.rs` are written as "Stays: server" in `LEAVES.md` now (§5 has decided it).
2. `core/view.rs` as "Stays: kernel", `module_reads.rs` and `api/views.rs` as "Stays: server": yes or no.
3. Three wishes are not on the closed list: every module's owner steps, the server's health and alerts, the brand's
   facts. A door for each, or the three files stay.
4. With all of it as proposed the row is 984 lines at most, and none of them goes before the kernel's named reads.

## Not sure of

The split of names by door is from reading; nothing was compiled outside its place. Whether a named read may answer
from the config file is open (the wallet's page asks the same).
