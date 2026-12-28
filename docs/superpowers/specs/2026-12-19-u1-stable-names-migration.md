# U1 migration specification: module-qualified names with permanent aliases

Status: for later authorisation. Nothing here is authorised for implementation. Read against `origin/dev` at `356b01c`.
Labels: **[F]** fact, checked in the code with file:line. **[H]** hypothesis, not verified on a host. **[R]** recommendation.

## 1. Where names are stored today

| Store | What is stored | Evidence |
|---|---|---|
| Entity tables | Table name `<module>_<TYPE>`, so CRM gives `crm_crm_business`, shop `shop_shop_product`, faq `faq_faq_item`, knowledge `knowledge_kb_source`, fleet `fleet_fleet_customer_site` | [F] `core/src/entity/mod.rs:197`. The tables are made at boot (`ensure_table`, `module.rs` phase 2). Hard-coded SQL uses them: about 100 references in modules, server and tests, for example `crm_crm_contact` ×16 |
| Event log | `command`, `entity_type` (bare `def.type_`) and `event` (`<type>.<verb>`). All three are inside the hash | [F] `entity/mod.rs:723-731`, `eventlog.rs:96-133`. UPDATE and DELETE are blocked by trigger: `migrations/0003_event_log.sql:22-25`. Hand-written subjects: `booking` / `booking.code_missed` (`appointments/src/confirm.rs:283-285`), `knowledge.searched`, `licenses_license.*`, `shop_catalogue.read`, `engine_*`, `onboarding`, `payment_intent.created` |
| Event-log readers by name | Per-entity history filters on `entity_type = def.type_` and strips the `<type>.` prefix | [F] `entity/mod.rs:458-476`. The other readers (`engine_alerts.rs:69,202`, `api/onboarding.rs:205`, `payment.rs:212`, `sms_alarm.rs:45`) read kernel subjects that this change does not rename |
| Role rows | A JSON list of permissions. The only shipped row is `admin` = `["*:*"]` | [F] `migrations/0001_init.sql:60`. Permissions are loaded at `auth.rs:593` and matched exactly or as `group:*` at `auth.rs:95-102`. No production code path found that creates other roles. [H] No live site has a role row with a module permission |
| Hard-coded actors | `appointment:system` and `translation:write`, plus `<module>:manage` for the CLI | [F] `server/src/app.rs:409`, `booking.rs:427`, `main.rs:499,600`. In code only, not stored |
| Settings keys | Kernel groups only. A module settings group is a boot error | [F] `module.rs` ("module settings are not supported"). No module names are stored here |
| Changeset rows | `ops` = `[{command, input}]`. A pending changeset is dispatched by name when it is approved | [F] `migrations/0008_agent.sql:3-10`, `command.rs:247` |
| Engine | `engine_approval.tool` holds the tool name (`.` written as `__`) of a pending approval. Agent TOML `tools = [...]`; `tool_perms` is keyed by tool name | [F] `engine/src/schema.rs:42-45`, `identity.rs:57-63`, `core/src/agent/tools.rs:8-14`. [H] No live site runs engine agents |
| AI telemetry | `ai_invocation.tool_call_names` | [F] `migrations/0019_ai_observability.sql:32`. Historical only, never dispatched |
| Outbox and templates | Channel, recipient and the rendered body only | [F] `migrations/0006_outbox.sql:5-16`. No names |
| Pack seed ledger | `pack_seed.entity_type`. It is written, but lookups are by `(pack_id, key)` only | [F] `migrations/0022_pack_seed.sql`, `server/src/pack.rs:988-1010` |
| Page content | A form block's `"target": "lead"`, and the built-in block type `booking` | [F] `sites/karbaft.ir/pack.json:71,451,501` (4 forms), 21 `target: lead` in `packs/` and the fixtures. `forms.rs:336,366,379,445` uses `{target}.intake` and `{target}:intake`. The block is built in at `site/blocks.rs:894` |
| Translation | `translation.target_type` is a closed kernel vocabulary (`page`, `post`, `settings`), not looked up in the registry | [F] `translation.rs:89-91,196` |
| `/b/` URLs | Page slug, block id, booking id and cancel token. No type names | [F] `server/src/booking.rs:86-96, 475-479, 1130` |
| API and dashboard | `/v1/entities/{type}`, `/v1/commands/{name}`, dashboard `/e/[type]`. Type names are hard-coded in the CRM and appointments screens (about 20 places) and `runCommand('appointment.*')` (5 places) | [F] `api/entities.rs:18-23,48-54`, `web/dashboard/src/routes/crm/*`, `routes/appointments/data.ts:48-60`, `routes/e/[type]/+page.svelte:134` |
| Pack manifests | `seed[].type` uses bare names. `pack.rs` looks the type up and grants `<type>:write` | [F] `pack.rs:182,918-960,1032`. Dental, law-office, salon and restaurant seed `location`, `provider`, `service`, `provider_service`, `availability_rule`, `booking_settings`. Handicrafts and mobile-shop seed `shop_category` and `shop_product` |
| `x-ref` | The schema extension `"x-ref" = "<type>"` is resolved against bare types at boot. One reference crosses modules: fleet → `crm_business` | [F] `module.rs:247-296`, `appointments/src/model.rs` (16 places), `crm/src/lib.rs`, `fleet/src/lib.rs:55`, `shop` |
| Tests and fixtures | The upgrade seed holds role `["site_page:*","site_post:*"]`, which no current permission matches | [F] `core/tests/upgrade_fixture.rs:187`. The seed is at schema 13 (`docs/upgrade-fixture.md`) |

**How names are registered and resolved today [F].**
- Types are global. A duplicate type is a boot error naming both modules (`module.rs:488-492`), and a duplicate table likewise.
- A duplicate command panics (`command.rs:226-233`).
- Lookup is exact: `ModuleRegistry::entity` (`module.rs:697-704`), `Commands::authorize` (`command.rs:247-251`), `resolve_refs` (`module.rs:265`).
- No alias mechanism exists anywhere.
- F6 does not exist. It appears only in the docs (`SYSTEM_ARCHITECTURE.md:207`, `ARCHITECTURE_BASELINE.md:63`). The nearest mechanism is the generated `docs/architecture/SYSTEM_MAP.md` (ADR 0024, `modules/all/tests/system_map.rs`). It lists 118 module commands with their permissions and fails CI when it is stale, but it does not protect a removal.

## 2. Which sites store which names

| Site | Build | Names stored |
|---|---|---|
| karbaft.ir | [F] The repo default is `FEATURES=leads` (`deploy/deploy.sh:27`). [H] The production binary was not checked on the host | [F] `faq`, `crm`, `fleet` and `knowledge` are compiled into **every** build whatever the features (`modules/all/src/lib.rs:7-12`). Their tables (`crm_crm_*`, `fleet_fleet_*`, `faq_faq_item`, `knowledge_kb_source`) and `site_modules` rows therefore exist in production. The live CRM is on karbaft.ir (`docs/superpowers/specs/2026-12-15-project-management-design.md:9`). [H] CRM and lead events are in its log. Form target `lead` is in its pages. **No appointments names** |
| Demo hosts (`demo-1`, `demo-dental`, provisioned demos) | [F] The documented release is `leads.appointments.shop` (`deploy/README.md:523-528`) | Appointments types in log, tables and `pack_seed`; `booking` block; `target: lead` |
| Sample customer 4 | **Unknown.** [F] The repo shows a native-rebuild preview (`docs/guides/native-rebuild.md:32-35`): "online booking" was replaced by a booking request form, which is a leads form. Cut-over needs the founder's go. the site name used in `deploy/test-job-runner.sh:77` is test data | [H] If it is live, the `professional` pack: `lead`, `page`, `post`. No appointments |
| Other customer sites | Unknown from the repo | [H] The same as karbaft.ir |

[R] Before rollout, run on each host: `SELECT DISTINCT entity_type, command FROM event_log` and `SELECT perms FROM roles`. This is read-only, but it is a production action and needs the founder's go.

## 3. Name map, old → canonical

**Rule-derived.** Each type's generated operations (`create`, `update`, `delete`, `intake`, `erase`), events (`<type>.<verb>`) and permissions (`<type>:write|intake|erase`) follow the type's mapping. That is 92 generated commands (86 in modules plus 6 for `site`) and about 37 permissions, all mechanical.

**Entity types (28).** "Pin" means the table keeps its present name.

| Old | Canonical | Table |
|---|---|---|
| `page`, `post` | `site.page`, `site.post` | unchanged |
| `faq_item` | `faq.item` | pin `faq_faq_item` |
| `lead` | `leads.lead` | unchanged |
| `location`, `service`, `provider`, `provider_service`, `resource_pool`, `resource_unit`, `service_requirement`, `availability_rule`, `availability_override`, `booking`, `booking_settings` | `appointments.<same>` | unchanged |
| `shop_product`, `shop_category`, `shop_request` | `shop.product`, `shop.category`, `shop.request` | pin `shop_shop_*` |
| `crm_business`, `crm_contact`, `crm_opportunity`, `crm_activity`, `crm_growth_asset`, `crm_outreach_draft`, `crm_outreach_settings` | `crm.business`, `crm.contact`, `crm.opportunity`, `crm.activity`, `crm.growth_asset`, `crm.outreach_draft`, `crm.outreach_settings` | pin `crm_crm_*` |
| `kb_source` | `knowledge.source` | pin `knowledge_kb_source` |
| `fleet_customer_site`, `fleet_site_request` | `fleet.customer_site`, `fleet.site_request` | pin `fleet_fleet_*` |

**Hand-written operations (12).** Names starting with their module id (`crm.*`, `shop.*`, `fleet.*`, `knowledge.*`, `licenses.*`) and kernel namespaces are kept.

| Old | Canonical [R] |
|---|---|
| `appointment.book` | `appointments.booking.book` |
| `appointment.reschedule` | `appointments.booking.reschedule` |
| `appointment.set_status` | `appointments.booking.set_status` |
| `appointment.day` | `appointments.booking.day` |
| `appointment.hold` | `appointments.booking.hold` |
| `appointment.confirm` | `appointments.booking.confirm` |
| `appointment.release_hold` | `appointments.booking.release_hold` |
| `appointment.cancel_by_link` | `appointments.booking.cancel_by_link` |
| `appointment.run_due` | `appointments.booking.run_due` |
| `appointment.find_slots` | `appointments.slot.find` |
| `page.set_block`, `page.add_block` | `site.page.set_block`, `site.page.add_block` |

**Hand-written permissions (8).**

| Old | Canonical |
|---|---|
| `booking:write` | `appointments.booking:write` (the same string the generated booking CRUD uses) |
| `booking:read` | `appointments.booking:read` |
| `appointment:visit` | `appointments:visit` |
| `appointment:system` | `appointments:system` |
| `page:write` | `site.page:write` |
| `crm_outreach:approve` | `crm.outreach:approve` |
| `kb_source:read` | `knowledge.source:read` |
| `shop_product:read` | `shop.product:read` |

**Hand-written log subject (1).** `booking` / `booking.code_missed` becomes `appointments.booking` / `appointments.booking.code_missed`.

**Kept as they are, frozen in F6.** These kernel and log subjects are not entity types: `knowledge`, `licenses_license`, `shop_catalogue`, `engine_*`, `onboarding`, `payment_intent`, `module`, `settings`. Module ids, block types (`booking` and module blocks `<module>_*`), settings groups and the translation target vocabulary are also kept.

**Size:** 28 types, 12 hand-written operations, 8 hand-written permissions and 1 log subject are explicit. 92 operations and about 37 permissions follow by rule.

## 4. Alias registry design [R]

Reuse the builder and the boot-time collision check. Add no new subsystem.

- **Type naming.** `Entity::TYPE` becomes the local name (`business`, not `crm_business`). `EntityDef` gains:
  - `name = "<module>.<TYPE>"`;
  - `aliases: Vec<String>`;
  - `table`, from a new `Entity::TABLE: Option<&str>`, which is the pin. The default is `<module>_<TYPE>`, as now.
- **Declaring aliases.** `ModuleBuilder::alias(Kind::{Type, Command, Permission}, old, canonical)` declares an alias. A generated command or permission alias follows its type alias automatically, so a module declares only the type alias plus its hand-written ones.
- **Boot check** (phase 1 of `ModuleRegistry::build`):
  - one namespace per kind, holding canonical names and aliases together;
  - a duplicate is a boot error naming both modules, extending `module.rs:488-492`;
  - an alias must point to a canonical name of the same module.
- **Resolution points:**
  - `ModuleRegistry::entity(name)` looks the name up in the type index, canonical or alias.
  - `Commands` keeps an `alias → canonical` map. `authorize` resolves it before the lookup, so `run`, changeset approval, engine tools and `/v1/commands/{name}` all work. `list` shows canonical names only.
  - `resolve_refs` resolves an `x-ref` target through the type index.
  - Permissions: when role rows are loaded (`auth.rs:593`), each legacy grant is expanded to include its canonical form; `can` is unchanged. Wildcards `x:*` map the same way.
- **Kernel namespaces** (`settings`, `changeset`, `wallet`, `outbox`, `modules`, `translation`, `plans`, `notify`, `engine`) are reserved as module ids. The boot check enforces this.

## 5. Data migration

[R] **None.** No SQL migration, no table rename and no row rewrite.
- **Event log:** [F] rows cannot be updated (triggers) and every hash covers the names. Old rows stay as they are. New rows carry canonical names, and the chain remains valid because each row hashes its own text.
  - Per-entity history (`entity/mod.rs:458-476`) changes to `entity_type IN (name, aliases…)` and strips any of the matching prefixes.
  - Module replays (ADR 0005) must normalise through the registry.
- **Role rows:** left as they are and expanded at load. [H] Production holds only `*:*`, so nothing changes in practice.
- **`pack_seed.entity_type`:** new rows are canonical. Old rows are never matched by type.
- **Pending changesets and engine approvals:** resolved at dispatch through the command alias.
- **`/b/` URLs:** unchanged. They carry no type names.
- **Form targets in pages** (`"lead"`): `forms.rs` resolves the target to its definition, then uses the definition's canonical intake command and permission. Stored pages are never edited.

## 6. Packs, dashboard and API [R]

- **Packs:** change the `seed[].type` and form `target` values in `packs/*` and `sites/karbaft.ir` to canonical names. The format is unchanged. Packs outside the repo, such as the founder's clinic packs, keep working through aliases. `pack.rs:182` takes the seeder's permission from the resolved definition, not from the raw string.
- **API:** `/v1/entities/{type}` and `/v1/commands/{name}` accept both forms, and responses use the canonical form. Agent tool names become `appointments__booking__book`; the longest is 38 characters, under provider limits.
- **Dashboard:** it ships inside the same binary, so the two cannot drift. Hard-coded type and command strings move to canonical names (about 25 places). `/e/<old>` still loads because the API resolves aliases.

## 7. Tests

1. **F6 names lock** [R]: `docs/architecture/NAMES.lock`, generated beside `SYSTEM_MAP.md` by the same registry walk.
   - Contents: types, commands, permissions, log subjects and events, block types, form-target types.
   - Regeneration only appends.
   - The test fails if any locked name does not resolve (canonical or alias) in the default build or in `--features cad`.
   - Deleting a line is a visible ratchet edit.
2. **Alias resolution**:
   - every alias in §3 dispatches to its canonical operation;
   - the agent tool form round-trips;
   - a legacy role grant `booking:write` authorises `appointments.booking.book`;
   - an `x-ref` that crosses modules (fleet → crm) resolves;
   - two modules declaring the same alias fail at boot.
3. **Upgrade fixture with old names** (`docs/upgrade-fixture.md`):
   - seed event-log rows with `booking`/`lead`, a role with `booking:write`, a pending changeset with `page.set_block`, an engine approval with `appointment__book`, `pack_seed` rows with `location`, and a page with `target: lead`;
   - after the upgrade: `audit verify` passes, history shows both old and new events, the changeset applies, the form submits.
   - This is also the "first customer fixture" the doc already asks for. The seed's schema-13 gap (`docs/upgrade-fixture.md`, "Known gap") must be closed first or alongside.
4. `demo_packs.rs`: apply an old-names pack and a canonical-names pack.

## 8. Rollout

Before the first clinic goes live on `appointments`.

1. The founder merges the ADR amendment.
2. One kernel PR with the `core-change` label and an F20 raise.
3. One module, server and dashboard PR, including the packs and the generated `SYSTEM_MAP` and `NAMES.lock`.
4. Tagged release.
5. Demo sites, each step with the founder's go (FD-50):
   - [R] upgrade one demo (`demo-dental`) in place first, to run the alias path on real old data;
   - reset the other demos only if that is wanted. Aliases make a reset unnecessary.
6. karbaft.ir upgrade, with the founder's go.

## 9. Cost

[F] `crates/core/src` has 26,858 lines against an F20 budget of 26,900 (`core/tests/architecture.rs:85`), so **42 lines** of headroom.
[H] The estimate is about 150–200 kernel lines:

| Part | Lines |
|---|---|
| `EntityDef` name, aliases and table | 30 |
| Registry index and boot check | 50 |
| `Commands` alias map | 25 |
| Permission expansion | 20 |
| History reader | 10 |
| `site` aliases | 10 |
| `entity/commands.rs` | 10 |

Outside the kernel, about 120 lines in modules, 40 in the server and 40 in the dashboard, plus mechanical pack edits and tests.
**`core-change` is required**: F23 applies to any change under `crates/core/src`, and F20 must go up to about 27,100.

## 10. Risks

- **Readers that match the log by exact name** are missed. Mitigation: grep `FROM event_log` (8 sites today, §1) plus the fixture test.
- **Mixed-form history** for external consumers of the log or export. [H] There are none today.
- **Dotted types reaching SQL identifiers.** Prevented by deriving tables from module plus local name, never from the canonical name, and by the boot `is_identifier` check.
- **`shop.product`**: an existing *command* name that equals a canonical *type* name. The namespaces are separate, but it reads badly. Left as it is.
- **Unknown production state** (sample customer 4, provisioned demos, engine configs). Mitigation: the read-only queries in §2.
- **The kernel budget fight** delays the PR. The founder decides it with the label.

## 11. Acceptance criteria

- Every name in §3 resolves both ways. `list` and the dashboard show canonical names only.
- New event rows carry canonical names, and `karb audit verify` passes on an upgraded fixture and on an upgraded demo.
- No migration file is added and no table is renamed. `FROZEN.sha256` is unchanged.
- The F6 lock exists, and CI fails when any locked name stops resolving.
- An old-names pack and a stored `target: lead` form still work.
- The appointments flow on a demo (book, confirm, cancel link, reminder) is unchanged from before the upgrade.

## 12. Open questions

1. **Appointments operation names (§3).** Use `appointments.booking.<action>` (recommended), or the mechanical `appointments.<action>`? Decide before the first clinic: the chosen names become permanent.
2. Should `kb_source` become `knowledge.source` or `knowledge.kb_source`?
3. Should the API-only names (`appointment.day`, `appointment.find_slots`) expire after one major, or be made permanent like the rest? [R] Make them permanent: an entry is one line.
4. What is sample customer 4's build and pack, and are any customer sites other than karbaft.ir live? Not answerable from the repo.
5. Can kernel log subjects (`engine_*`, `licenses_license`, `shop_catalogue`) stay frozen permanently? [R] Yes.
6. K14's wording (`ARCHITECTURE_BASELINE.md:63`) and its H1 placement (line 222, "after the first customer") need a one-line edit to match the amendment.
