# Appointments (clinic slices 1–6) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Clinic visitors book a real, free slot with a doctor (or "any doctor") without JavaScript, confirm it with an SMS code, and cancel from a link. Staff run the day from the dashboard, and every behaviour that differs between businesses is a runtime switch.

**Architecture:** A new module crate `appointments` owns:
- the entities;
- the switch resolution;
- a pure availability engine;
- an occupancy side table (`UNIQUE(calendar_id, cell_start)`), kept in step by the `booking` entity's hooks;
- the commands.

The core owns the `booking` page block, its public routes, the code SMS and the periodic task. This is the lead-form pattern (spec §4 A). Visitors reach exactly four commands through a new, explicit visitor allowlist (`Command::VISITOR`). The pack format gains generic entity seeding, so the clinic setup is seed data.

**Tech Stack:**
- Backend: Rust (axum, sqlx/SQLite, minijinja, schemars, chrono, chrono-tz).
- Dashboard: SvelteKit (pnpm, vitest).
- Tests: `icu_calendar` as a dev-dependency only.

**Spec:** `docs/superpowers/specs/2026-12-12-appointments-design.md` (v2, approved by the founder 2026-12-12). Research: `docs/research/2026-12-12-appointment-infrastructure.md`.

## Before you start (gates)

- **PR #209 must be merged into `dev`** before Task 12. It adds the outbox `sms` channel, `notify::owner` fan-out and `NotifySettings.sms_phone`. Tasks 1–11 do not need it.
- Branch `feat/appointments` off `dev` in `.worktrees/appointments` (copy `.sid-identity` and `.envrc`). Run `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` once, because cargo embeds the dashboard build.
- Fixture regeneration: `UPDATE_FIXTURES=1 cargo test -p <crate> <test>`. Rerun without the variable to confirm.

## Global Constraints

- No-JS public pages; every step is server-rendered; ≤ 2 KiB gzipped decorative JS per page (FD-27).
- Nothing loaded from outside Iran; SMS only through the outbox `sms` channel or `caps.sms()` (Kavenegar + second gateway).
- Modules import only `karb_core::sdk::…` (`crates/core/tests/sdk_boundary.rs`). New SDK exports are listed per task.
- Commands never call providers (K5): the module queues SMS via the outbox; only server routes send the code SMS directly.
- No personal values (name, mobile, answers, code) in the event log, `tracing` output or errors (K6). `AUDIT_VALUES` stays empty on `booking`.
- Every write path that books, reschedules or confirms runs in one `BEGIN IMMEDIATE` transaction (`Db::write` already does this).
- "Today", weekdays and reminder hours are computed in the location's timezone (`location.timezone`, default `Asia/Tehran`), never in UTC.
- All user-visible copy is Persian; dates are Jalali with Persian digits.
- Occupancy grid: 5-minute cells, UTC, `cell_start` stored with `karb_core` `to_db` formatting (RFC 3339, milliseconds, `Z`).
- Engine defaults, verbatim from spec §5.10:
  - online on
  - SMS code on
  - confirmation auto
  - payment none
  - any-doctor on
  - assignment earliest
  - location mode in person
  - buffers 0/0
  - start step = duration
  - notice 120 min
  - horizon 30 days
  - hold 10 min
  - closed weekday Friday
  - self-cancel on
  - cancel window 24 h
  - reminder on at 18:00
  - owner alert both
  - future bookings per mobile 3 with code / 1 without
- Retention: `booking` rows purged 730 days after the visit (`start_at`).
- Tracking code format: `N-<Jalali year>-<5 digits>`, e.g. `N-1405-04217`.
- Cargo feature `appointments` (personal data, like `leads`): default on in `karb-modules` and `karb-server`.

## Review Focus

1. **Tampered slot:** a visitor POSTs a start that is off-grid, outside hours, in the past, beyond the horizon, or for a service the doctor does not offer. The hold is refused with the "time not available" page, nothing is written, and no SMS is sent. Test: Task 7 `hold_rejects_tampered_tokens`.
2. **Persian/Arabic digits:** a mobile typed as `۰۹۱۲…`, or a code typed as `۱۲۳۴۵۶`, is accepted exactly as Latin digits. Tests: Task 7 `hold_accepts_persian_digit_mobile`, Task 8 `confirm_accepts_persian_digit_code`.
3. **Double submit / back button:** the same mobile POSTs hold twice for the same slot. The visitor ends with one live hold, the first is released, and no "taken" error is caused by their own earlier hold. Test: Task 7 `second_hold_by_same_mobile_replaces_the_first`.
4. **Owner deletes a doctor or service with future bookings:** the delete is refused (`entity.referenced`) and the bookings are untouched. Test: Task 3 `provider_with_bookings_cannot_be_deleted`.
5. **Nothing bookable:** a service has no active doctor, or every day in the horizon is closed. The block renders a friendly «فعلاً نوبت آزادی نیست» with the clinic phone, not an error or an empty widget. Test: Task 9 `block_with_no_free_days_shows_the_empty_note`.

---

## Slice 1: model, switches, engine, overlap guarantee

### Task 1: Jalali calendar in core, exported to modules

**Files:**
- Create: `crates/core/src/jalali.rs`, `crates/core/tests/jalali.rs`
- Modify: `crates/core/src/lib.rs` (module), `crates/core/src/sdk.rs` (export), `crates/core/Cargo.toml` (dev-dependency `icu_calendar`)
- Modify: `crates/server/src/plans.rs:147-180` and `crates/server/src/end_users.rs:293-334`. Delete both local `to_jalali` copies and call `karb_core::jalali`.

**Interfaces — Produces (all in `karb_core::jalali`, re-exported as `karb_core::sdk::jalali`):**
- `pub fn to_jalali(gy: i32, gm: u32, gd: u32) -> (i32, u32, u32)`
- `pub fn from_jalali(jy: i32, jm: u32, jd: u32) -> Option<chrono::NaiveDate>`. `None` for an impossible date, such as 30 Esfand in a common year.
- `pub fn month_len(jy: i32, jm: u32) -> u32`
- `pub fn persian_digits(s: &str) -> String`
- `pub fn latin_digits(s: &str) -> String`. It maps both Persian `۰-۹` and Arabic `٠-٩`.
- `pub fn day_label(d: chrono::NaiveDate) -> String`. Format: `"<weekday> <day> <month name>"` with Persian digits, e.g. `"جمعه ۲۱ آذر"` for 2026-12-12. Month names: فروردین … اسفند. Weekdays: شنبه … جمعه.

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/jalali.rs`:
  - `known_days`: the four pairs now in `plans.rs:445-448`, plus `to_jalali(2026,12,12) == (1405,9,21)`.
  - `round_trip_matches_icu_for_every_day_2015_2035`: for every Gregorian day, `to_jalali` equals `icu_calendar`'s Persian date, and `from_jalali(to_jalali(d)) == Some(d)`.
  - `esfand_30_only_in_leap_years`: `from_jalali(1403,12,30).is_some()` and `from_jalali(1404,12,30).is_none()`.
  - `digits_both_ways`: `latin_digits("۰۹۱٢")=="0912"`, `persian_digits("1405")=="۱۴۰۵"`.
  - `day_label_fixed`: `day_label(2026-12-12) == "جمعه ۲۱ آذر"`.
- [ ] **Step 2:** `cargo test -p karb-core --test jalali`. Expected: FAIL (unresolved `karb_core::jalali`).
- [ ] **Step 3:** Implement `crates/core/src/jalali.rs`:
  - Move the arithmetic from `plans.rs:147` into it.
  - `from_jalali` inverts it, using the same 33-year arithmetic, and validates with `month_len`.
- [ ] **Step 4:** Replace the two server copies with `karb_core::jalali::to_jalali`. Keep their `jalali_day` helpers, which now call core.
- [ ] **Step 5:** `cargo test -p karb-core --test jalali && cargo test -p karb-server plans end_users`. Expected: PASS.
- [ ] **Step 6:** Commit `feat(core): Jalali calendar in core, exported to modules`.

### Task 2: Visitor allowlist (`Command::VISITOR`) and F1 for visitors

**Files:**
- Modify: `crates/core/src/command.rs`:
  - trait `Command` (line ~128);
  - `ErasedCommand` (~143);
  - the blanket impl (~157);
  - `Commands::run` (~218);
  - `describe` (~273).
- Modify: `crates/core/src/module.rs` (`Guarded` forwards `visitor()`).
- Test: `crates/core/tests/command.rs`, `crates/server/tests/h0_safety.rs`.

**Interfaces — Produces:**
- `Command::VISITOR: bool = false`. Its doc comment: "An anonymous visitor may run this command when it holds the permission. The reviewed list lives in `crates/server/tests/h0_safety.rs` (`VISITOR_COMMANDS`)."
- `ErasedCommand::visitor(&self) -> bool`. It defaults to `false`; the blanket impl returns `C::VISITOR`, and `Guarded` forwards `inner.visitor()`.
- `Commands::run`, Visitor arm: if `cmd.visitor()`, proceed. Otherwise keep today's `Auto`-only rule. The permission check stays first, for every kind.
- `Commands::list()` entries gain `"visitor": bool`.

- [ ] **Step 1: Write failing core tests** in `crates/core/tests/command.rs`, using a test command `Ask` + `VISITOR = true` with perm `t:visit`:
  - `visitor_runs_a_listed_command_that_is_not_auto`: visitor with `["t:visit"]` → `Ok`.
  - `listed_command_still_needs_its_permission`: visitor with `[]` → `Forbidden`.
  - `visitor_refused_an_unlisted_ask_command`: the same command with `VISITOR = false` → `Forbidden`, with reason `visitors may not run …`.
  - `agent_still_needs_approval_for_a_listed_ask_command`: agent with `*:*` → `NeedsApproval`.
  - `list_marks_visitor_commands`: `list()` entry has `"visitor": true`.
- [ ] **Step 2: Write the failing server test** `f1_visitor_runs_only_the_reviewed_list` in `crates/server/tests/h0_safety.rs`:
  - Add `const VISITOR_COMMANDS: &[&str] = &[];`; later tasks add to it.
  - A visitor actor with `*:*` runs every registered command with `{}`.
  - Every command not ending in `.intake` and not in `VISITOR_COMMANDS` must return `Forbidden`.
  - Also assert the set of `list()` names with `"visitor": true` equals `VISITOR_COMMANDS` exactly.
- [ ] **Step 3:** `cargo test -p karb-core --test command && cargo test -p karb-server --test h0_safety`. Expected: core FAILS (no `VISITOR`); the server test fails to compile until the field exists.
- [ ] **Step 4:** Implement the trait constant, erased method, `Guarded` forwarding, run branch and list field.
- [ ] **Step 5:** Run the same two commands. Expected: PASS. Regenerate any commands-list fixture (`UPDATE_FIXTURES=1`) and review the diff: only `"visitor": false` should be added.
- [ ] **Step 6:** Commit `feat(core): explicit visitor allowlist for commands (spec §12)`.

### Task 3: Module crate, entities and switch resolution

**Files:**
- Create: `crates/modules/appointments/{Cargo.toml,module.toml}`.
- Create `src/lib.rs`, `src/model.rs` and `src/switches.rs`.
- Create `tests/model.rs` and `tests/switches.rs`.
- Modify:
  - `Cargo.toml` (workspace members);
  - `crates/modules/all/Cargo.toml`, adding feature `appointments = ["dep:karb-module-appointments"]` to `default`;
  - `crates/modules/all/src/lib.rs` (push under `cfg(feature = "appointments")`);
  - `crates/server/Cargo.toml`, adding feature `appointments = ["karb-modules/appointments"]` to `default`.

`module.toml`: `id = "appointments"`, `label = "نوبت‌دهی"`, `kernel` as in `crates/modules/leads/module.toml`.

Dependencies: `karb-core`, `schemars`, `serde`, `chrono`, `chrono-tz`, `rand`, `sha2`, `base64` (same versions as `karb-core`).

**Entities (in `model.rs`; all types global; table `appointments_<type>`):**

| Type | Rust struct | Fields (type) | Title | Notes |
|---|---|---|---|---|
| `location` | `Location` | `name: String`, `address: String` (default ""), `timezone: String` (default `"Asia/Tehran"`, `check` parses as `chrono_tz::Tz`) | name | |
| `service` | `Service` | `name`, `description` (default ""), `duration_min: u32` (5..=480, multiple of 5), `price_text` (default ""), `price_rial: Option<i64>`, `questions: Vec<Question>` (default []), `needs_provider: bool` (default true), `active: bool` (default true), `location: String` (`x-ref location`), `#[serde(flatten)] switches: ServiceSwitches` | name | |
| `provider` | `Provider` | `name`, `title` (default ""), `photo: Option<String>` (`x-widget image`), `location` (`x-ref location`), `active` (default true), `#[serde(flatten)] switches: ProviderSwitches` | name | label «پزشک» via `x-label` (packs relabel later) |
| `provider_service` | `ProviderService` | `provider` (`x-ref provider`), `service` (`x-ref service`), `duration_override_min: Option<u32>` | service | |
| `resource_pool` | `ResourcePool` | `name`, `location` (`x-ref`) | name | no screens in v1 |
| `resource_unit` | `ResourceUnit` | `pool` (`x-ref resource_pool`), `label`, `active` | label | |
| `service_requirement` | `ServiceRequirement` | `service` (`x-ref`), `pool` (`x-ref resource_pool`), `quantity: u32` (≥1) | service | |
| `availability_rule` | `AvailabilityRule` | `calendar: String` (provider or unit id; `check` verifies it exists in either table), `weekday: Weekday` (enum `sat..fri`, `x-labels` شنبه…جمعه), `start: String`, `end: String` (`^([01]\d\|2[0-3]):[0-5][05]$`, start < end), `valid_from: Option<String>`, `valid_until: Option<String>` (`YYYY-MM-DD`, `x-widget date`) | calendar | |
| `availability_override` | `AvailabilityOverride` | `calendar: Option<String>` (None = whole location), `location` (`x-ref`), `from: String`, `until: String` (`x-widget date`), `kind: OverrideKind` (`closed`/`open`, labels «تعطیل»/«باز»), `start: Option<String>`, `end: Option<String>`, `note` (default "") | note | `open` needs start+end |
| `booking` | `Booking` | listed below | tracking_code | personal |
| `booking_settings` | `BookingSettings` | `key: SettingsKey` (enum with the single value `site`), every site-level switch as `Option<…>` | key | one row (unique index, Task 5 setup SQL) |

**`Booking` fields:**
- `service` (`x-ref`), `provider: Option<String>` (`x-ref`), `location` (`x-ref`)
- `location_mode: LocationMode` (`in_person` / `phone` / `online`)
- `start_at`, `end_at` (RFC 3339 UTC, `x-widget datetime`), `local_date` (`YYYY-MM-DD`)
- `status: BookingStatus`: values `held`, `booked`, `confirmed`, `attended`, `no_show`, `pending_approval`, `pending_payment`, `cancelled`, `expired`; labels نگه‌داشته, رزرو شده, تأیید شده, آمد, نیامد, در انتظار تأیید, در انتظار پرداخت, لغو شده, منقضی
- `tracking_code` (default "")
- `name` (1..80), `mobile` (`x-type phone`), `answers: Value` (default `{}`)
- `source: Source` (`web` / `staff` / `agent`)
- `idempotency_key: Option<String>`, `hold_expires_at: Option<String>`, `rescheduled_from: Option<String>`, `payment_ref: Option<String>`
- `unit_ids: Vec<String>` (default [])
- `switches: Value`: the `Effective` snapshot (`x-hidden`)
- `cancel_token_hash: Option<String>` (`x-hidden`), `reminded_at: Option<String>` (`x-hidden`)
- `RETENTION_DAYS = Some(730)`, `RETENTION_WHERE = Some("json_extract(t.data,'$.start_at') < ?1")`.

**Switch types (in `switches.rs`).** Every field is `Option`, and `None` means inherit. Each carries a Persian `x-label` and a one-line `x-hint` taken from the explanation column you write for the switches page.
- `ServiceSwitches { online, sms_code, confirmation: Option<Confirmation>, payment: Option<Payment>, any_provider, location_modes: Option<Vec<LocationMode>>, buffer_before_min, buffer_after_min, start_step_min, min_notice_min, horizon_days, self_cancel, cancel_window_hours }`
- `ProviderSwitches { online, buffer_before_min, buffer_after_min, closed_weekdays: Option<Vec<Weekday>> }`
- `BookingSettings` (site) holds every switch at site level from spec §5.10: `online, sms_code, confirmation, any_provider, assignment: Option<Assignment>, min_notice_min, horizon_days, hold_min, closed_weekdays, self_cancel, cancel_window_hours, reminder: Option<bool>, reminder_hour: Option<u8>, owner_alert: Option<OwnerAlert>, max_future_with_code: Option<u32>, max_future_without_code: Option<u32>`.
- Enums:
  - `Confirmation { Auto, StaffApproval }`
  - `Payment { None, BeforeConfirmation }`
  - `Assignment { Earliest, LeastBookedToday }`
  - `OwnerAlert { Bale, Sms, Both, None }`

**Interfaces — Produces:**
- `pub struct Effective { online: bool, sms_code: bool, confirmation: Confirmation, payment: Payment, any_provider: bool, assignment: Assignment, location_modes: Vec<LocationMode>, buffer_before_min: u32, buffer_after_min: u32, start_step_min: u32, min_notice_min: u32, horizon_days: u32, hold_min: u32, closed_weekdays: Vec<Weekday>, self_cancel: bool, cancel_window_hours: u32, reminder: bool, reminder_hour: u8, owner_alert: OwnerAlert, max_future_with_code: u32, max_future_without_code: u32 }`. It is `Serialize + Deserialize`.
- `pub fn resolve(site: &BookingSettings, service: &ServiceSwitches, provider: Option<&ProviderSwitches>, duration_min: u32) -> Effective`. Precedence: provider > service > site > engine default. The engine defaults are listed in Global Constraints; `start_step_min` defaults to `duration_min`.
- `pub struct Appointments;` implementing `Module` (lib.rs); `register` adds all 11 entities.

- [ ] **Step 1: Write failing tests.**
  - `tests/switches.rs`:
    - `engine_defaults_when_nothing_is_set`: every field equals the Global Constraints value.
    - `site_beats_engine`
    - `service_beats_site`
    - `provider_beats_service_for_buffers_and_online`
    - `start_step_defaults_to_duration`
    - `closed_weekdays_from_provider_replace_site` (replace, not union)
  - `tests/model.rs`, using `TestSite::new(vec![Box::new(Appointments)])`:
    - `all_eleven_types_register`
    - `service_duration_must_be_a_multiple_of_five` (37 → `Invalid`)
    - `rule_times_must_sit_on_the_five_minute_grid` (`09:07` → `Invalid`)
    - `open_override_needs_start_and_end`
    - `location_timezone_must_parse`
    - `provider_with_bookings_cannot_be_deleted` (Review Focus 4: create a `booking` row referencing the provider directly through `TestSite::create`, then `provider.delete` → `EntityReferenced`).
- [ ] **Step 2:** `cargo test -p karb-module-appointments`. Expected: FAIL (crate empty).
- [ ] **Step 3:** Implement the entities and their `Entity::check` rules (the grid, time order, `open` needs times, timezone parse), plus `resolve`.
- [ ] **Step 4:** Run `cargo test -p karb-module-appointments && cargo test -p karb-core --test sdk_boundary && cargo test -p karb-server --test h0_safety`. Expected: PASS. Regenerate the entity fixtures that list every module's entities (`UPDATE_FIXTURES=1`) and check that only appointments entities were added.
- [ ] **Step 5:** Commit `feat(appointments): module, entities and switch resolution`.

### Task 4: Availability engine (pure)

**Files:** Create `crates/modules/appointments/src/engine.rs` and `tests/engine.rs`.

**Interfaces — Produces (no I/O; `now` and `tz` passed in):**
- `pub struct Span { pub start: DateTime<Utc>, pub end: DateTime<Utc> }`: half-open.
- `pub struct RuleIn { weekday: chrono::Weekday, start: NaiveTime, end: NaiveTime, valid_from: Option<NaiveDate>, valid_until: Option<NaiveDate> }`
- `pub struct OverrideIn { from: NaiveDate, until: NaiveDate, open: bool, start: Option<NaiveTime>, end: Option<NaiveTime> }`: a `closed` override with no times closes the whole day.
- `pub fn open_spans(rules: &[RuleIn], overrides: &[OverrideIn], closed_weekdays: &[chrono::Weekday], tz: Tz, day: NaiveDate) -> Vec<Span>`:
  - the weekday rules valid on `day`;
  - minus closed overrides covering `day`;
  - plus open overrides;
  - an empty set on a closed weekday unless an `open` override covers `day`.
  - Results are merged and sorted.
- `pub struct Want { duration_min: u32, buffer_before_min: u32, buffer_after_min: u32, start_step_min: u32, min_notice_min: u32, horizon_days: u32 }`
- `pub fn free_starts(open: &[Span], busy: &[Span], want: &Want, now: DateTime<Utc>, tz: Tz, day: NaiveDate) -> Vec<DateTime<Utc>>`:
  - Candidates are `span.start + k·step` for each open span.
  - Keep a start when `[start − before, start + duration + after)` lies inside one open span and overlaps no busy span.
  - Keep it when `start ≥ now + notice` and `day ≤ today_local(now, tz) + horizon_days`.
- `pub fn today_local(now: DateTime<Utc>, tz: Tz) -> NaiveDate`
- `pub fn units_free(units_busy: &[(String, Vec<Span>)], window: Span, quantity: u32) -> Option<Vec<String>>`: the first `quantity` unit ids free for `window`, in input order.
- `pub fn merge_any(per_provider: Vec<(String, Vec<DateTime<Utc>>)>) -> Vec<(DateTime<Utc>, Vec<String>)>`: ascending by time. Each time lists the providers free then, in input order.

- [ ] **Step 1: Write failing tests** in `tests/engine.rs`. Use `Asia/Tehran` and fixed `now` values.
  - `weekly_rule_gives_one_span`
  - `two_rules_same_weekday_give_two_spans` (09–13, 16–20)
  - `closed_override_removes_the_day`
  - `closed_override_with_times_cuts_a_hole`
  - `open_override_opens_a_closed_friday`
  - `rule_outside_validity_is_ignored`
  - `last_day_of_esfand_and_first_of_farvardin` (Nowruz 1405-01-01 = 2026-03-21 with a closed override for 1–4 Farvardin)
  - `today_is_local_after_utc_midnight_gap` (now = 2026-12-12T21:00Z → local date 2026-12-13)
  - `buffers_block_neighbours` (busy 10:00–10:30 with buffer after 10 → 10:30 start refused, 10:40 allowed with step 10)
  - `mixed_lengths_on_one_calendar` (busy 30-min, want 45-min)
  - `notice_drops_near_starts`
  - `horizon_drops_far_days`
  - `start_step_15_with_duration_30`
  - `any_provider_merge_orders_by_time_then_input`
  - `units_free_picks_enough_units_or_none`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test engine`. Expected: FAIL.
- [ ] **Step 3:** Implement `engine.rs`.
- [ ] **Step 4:** Run it again. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): pure availability engine`.

### Task 5: Occupancy cells and the overlap guarantee

**Files:**
- Create `crates/modules/appointments/src/occupancy.rs` and `tests/overlap.rs`.
- Modify `src/model.rs`: the `Booking` hooks.
- Modify `src/lib.rs`: `m.setup(occupancy::SETUP)`.

**Interfaces — Produces:**
- `pub const SETUP: &str`. It holds idempotent DDL, every object prefixed `appointments_`:
  - `appointments_occupancy(calendar_id TEXT NOT NULL, cell_start TEXT NOT NULL, booking_id TEXT NOT NULL, kind TEXT NOT NULL CHECK (kind IN ('work','buffer')), expires_at TEXT, PRIMARY KEY (calendar_id, cell_start))`, plus an index on `booking_id`;
  - a unique index `appointments_booking_idem` on `json_extract(data,'$.idempotency_key')` `WHERE json_extract(data,'$.idempotency_key') IS NOT NULL` on table `appointments_booking`;
  - a unique index `appointments_booking_tracking` on `json_extract(data,'$.tracking_code')` `WHERE … <> ''`;
  - a unique index `appointments_booking_settings_one` on `json_extract(data,'$.key')` on `appointments_booking_settings`;
  - `appointments_hold_code(booking_id TEXT PRIMARY KEY, code_hash TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0)`.
- `pub const OCCUPYING: &[&str] = &["held","booked","confirmed","pending_approval","pending_payment"];`
- `pub fn cells(start: DateTime<Utc>, end: DateTime<Utc>, before_min: u32, after_min: u32) -> Vec<(DateTime<Utc>, &'static str)>`: 5-minute cells. Work cells cover `[start,end)`; buffer cells cover `[start−before,start)` and `[end,end+after)`. The start is floored and the end ceiled to the grid.
- `pub async fn sync(conn: &mut SqliteConnection, booking_id: &str, data: &Value, now: DateTime<Utc>) -> anyhow::Result<()>`:
  1. Deletes the booking's cells.
  2. If the status is occupying, deletes cells with `expires_at < now` for the target calendars. The targets are the provider plus every `unit_ids` entry.
  3. Inserts the cells. Buffers come from `data.switches`; `expires_at` is `hold_expires_at` when the status is `held`, otherwise NULL.
  - A primary-key violation returns an error whose message is exactly `slot.taken`.
- `pub async fn release(conn, booking_id) -> anyhow::Result<()>`
- `pub async fn is_free(conn, calendars: &[String], cells: &[(DateTime<Utc>, &str)], now) -> anyhow::Result<bool>`
- `Booking::on_created` and `on_updated` call `sync`; `on_deleted` calls `release`. Any write path, including the generic `booking.create`/`update`, therefore keeps the grid true.

- [ ] **Step 1: Write failing tests** in `tests/overlap.rs`, writing bookings with `TestSite::create("booking", …)`:
  - `booking_writes_work_and_buffer_cells`
  - `overlapping_booking_on_same_provider_is_refused` (error text contains `slot.taken`, no row written)
  - `buffer_cell_blocks_a_neighbour`
  - `different_providers_do_not_collide`
  - `expired_hold_cells_are_reclaimed`
  - `cancel_frees_cells` (update status `cancelled` → zero cells)
  - `delete_frees_cells`
  - `concurrent_holds_exactly_one_wins`: 20 tokio tasks create overlapping bookings for one provider at once; exactly 1 `Ok`.
  - `idempotency_key_is_unique`
  - `only_one_booking_settings_row`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test overlap`. Expected: FAIL.
- [ ] **Step 3:** Implement `occupancy.rs` and the hooks. Confirm boot accepts the DDL (`reserved::check_module_ddl`).
- [ ] **Step 4:** Run it again. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): occupancy grid; the database refuses overlaps`.

### Task 6: `appointment.find_slots` (visitor read)

**Files:**
- Create `crates/modules/appointments/src/browse.rs` and `tests/find_slots.rs`.
- Modify `src/lib.rs` (`command_with`).
- Modify `crates/server/tests/h0_safety.rs`: add `"appointment.find_slots"` to `VISITOR_COMMANDS` and to `agent_auto_allowed`.

**Interfaces:**
- Consumes: `resolve`, `open_spans`, `free_starts`, `merge_any`, `today_local`, and `occupancy` busy rows, where busy = non-expired cells grouped into spans.
- Produces: the command `appointment.find_slots`:
  - `PERMISSION = "appointment:visit"`, `AUTONOMY = Auto`, `VISITOR = true`.
  - Input `FindSlotsInput { service: Option<String>, provider: Option<String> /* id or "any" */, day: Option<String> /* YYYY-MM-DD local */ }`.
  - Output `FindSlots { services: Vec<ServiceCard{id,name,duration_min,price_text,questions}>, providers: Vec<ProviderCard{id,name,title,photo}>, any_provider: bool, days: Vec<DayCard{date,label,free}>, slots: Vec<SlotCard{start,label,token}>, empty_note: bool }`.
  - `services` lists only active, online services. `providers` lists only those linked to the chosen service and online.
  - `days` spans 14 days from today, capped by the horizon. `slots` is filled only when `day` is given.
  - `label` uses `jalali::day_label` and the local `HH:MM` in Persian digits.
- `pub fn slot_token(service: &str, provider: Option<&str>, start: DateTime<Utc>) -> String`: URL-safe base64 of `service|provider-or-any|rfc3339`.
- `pub fn parse_token(t: &str) -> Option<(String, Option<String>, DateTime<Utc>)>`. Claude's call: v1 tokens are unsigned because hold re-checks everything. Signing comes with the AI tools (slice 9).
- No personal data in the output.

- [ ] **Step 1: Write failing tests**, seeding one location, two providers, two services, links and rules:
  - `lists_only_active_online_services`
  - `providers_are_those_offering_the_service`
  - `provider_duration_override_changes_the_slots`
  - `any_provider_lists_union_of_times`
  - `any_provider_hidden_when_switched_off`
  - `days_marked_free_or_not`
  - `held_and_booked_times_are_gone`
  - `empty_note_when_nothing_bookable`
  - `visitor_can_run_it_agent_can_run_it`
  - `token_round_trips`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test find_slots`. Expected: FAIL.
- [ ] **Step 3:** Implement it. Read entities through `db.read()` + `sqlx` on `appointments_*` tables, because `Db::list` pages newest-first.
- [ ] **Step 4:** Run it, plus `cargo test -p karb-server --test h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): find_slots for visitors and the agent (R0)`.

## Slice 2–3: visitor booking, then SMS confirmation

### Task 7: `appointment.hold`

**Files:**
- Create `crates/modules/appointments/src/hold.rs`, `src/tracking.rs` and `tests/hold.rs`.
- Modify `crates/server/tests/h0_safety.rs`: `VISITOR_COMMANDS += "appointment.hold"`.

**Interfaces — Produces:**
- `appointment.hold`: `PERMISSION "appointment:visit"`, `AUTONOMY Never`, `VISITOR true`.
  - Input `HoldInput { token: String, name: String, mobile: String, answers: Value, idempotency_key: Option<String> }`.
  - Output `Held { booking: String, status: String, code: Option<String>, expires_at: Option<String>, tracking_code: Option<String> }`.
- Algorithm, inside one `db.write`:
  1. Parse and verify the token against the current setup and switches: the service is active and online, the provider offers it and is online, and the start is in `free_starts` for that day. If any check fails, `Invalid` with the root code `slot.invalid`.
  2. Normalize the mobile with `latin_digits`, then let entity validation (`x-type phone`) do the rest.
  3. Expire this mobile's other live `held` booking (status → `expired`).
  4. Apply the per-mobile cap: count future occupying bookings with this mobile ≥ `max_future_with_code` (or `…without_code` when `sms_code` is off) → root `limit.mobile`.
  5. "Any": pick the provider by `assignment`. `earliest` takes the first in input order; `least_booked_today` takes the fewest occupying bookings on that local date, ties to input order.
  6. If the cells are not free → root `slot.taken`.
  7. `tx.create("booking", …)`:
     - `source` = `web` for visitors, `staff` for humans, `agent` for agents;
     - `switches` = the `Effective` snapshot;
     - `local_date` set;
     - `hold_expires_at = now + hold_min`.
  8. If `sms_code` is on: status `held`. Generate a 6-digit code, insert `appointments_hold_code` with the hash `sha256("appointment-code\n{booking}\n{code}")`, and return `code`.
  9. If it is off: finalize in the same transaction through `finalize(tx, ctx, booking)` (Task 8). Return the `tracking_code`.
- `pub fn new_tracking_code(jalali_year: i32) -> String`: `N-{year}-{5 random digits}`. On a unique-index collision, retry up to 5 times.

- [ ] **Step 1: Write failing tests:**
  - `hold_creates_held_booking_and_returns_code`
  - `hold_snapshot_carries_effective_switches`
  - `hold_rejects_tampered_tokens` (Review Focus 1: off-grid, closed hour, past, beyond horizon, unlinked provider; zero rows each)
  - `hold_accepts_persian_digit_mobile` (Review Focus 2)
  - `second_hold_by_same_mobile_replaces_the_first` (Review Focus 3)
  - `taken_slot_is_reported_as_slot_taken`
  - `mobile_cap_counts_future_live_bookings`
  - `any_assigns_earliest_by_default`
  - `any_assigns_least_booked_when_switched`
  - `sms_code_off_books_directly_with_tracking_code`
  - `staff_approval_switch_gives_pending_approval`
  - `agent_cannot_hold` (`Forbidden`)
  - `idempotent_retry_returns_the_same_booking`
  - `event_log_has_no_name_mobile_or_code`: scan `event_log` rows for the test name/mobile/code strings.
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test hold`. Expected: FAIL.
- [ ] **Step 3:** Implement `hold.rs` and `tracking.rs`.
- [ ] **Step 4:** Run it, plus `h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): hold a slot (visitor allowlist)`.

### Task 8: `appointment.confirm` and `finalize`

**Files:** Create `crates/modules/appointments/src/confirm.rs` and `tests/confirm.rs`. Modify `h0_safety.rs` (`VISITOR_COMMANDS += "appointment.confirm"`).

**Interfaces — Produces:**
- `appointment.confirm`: `PERMISSION "appointment:visit"`, `AUTONOMY Never`, `VISITOR true`.
  - Input `ConfirmInput { booking: String, code: String, cancel_base: String }`. `cancel_base` is the site origin, set by the server route from `config.base_url` and never taken from the form.
  - Output `Confirmed { status: String, tracking_code: String }`.
  - Root error codes:
    - `hold.unknown`: no such held booking;
    - `hold.expired`: `hold_expires_at ≤ now`; the booking is set to `expired`;
    - `code.wrong`: increments attempts; `FieldErrors` message `left=<n>`;
    - `code.burnt`: on the 5th miss the booking is set to `expired` and the code deleted.
- `pub(crate) async fn finalize(tx: &mut Tx, ctx: &Ctx, booking_id: &str, cancel_base: &str) -> Result<Finalized, CommandError>`:
  - status from the snapshot: `pending_approval` if `confirmation = staff_approval`, else `booked`. `payment = before_confirmation` is refused with `Invalid` root `payment.unsupported` (law slice);
  - set `tracking_code`;
  - if `self_cancel`: create a 32-byte random cancel token, store its sha256 in `cancel_token_hash`, and put the URL `{cancel_base}/b/cancel/{token}` in the SMS only;
  - leave `hold_expires_at` null;
  - `messages::queue_booked(...)` (Task 12). Until Task 12 it is a no-op stub returning `Ok(())`.
- Code input is normalized with `latin_digits` and trimmed before hashing.

- [ ] **Step 1: Write failing tests:**
  - `right_code_books_and_returns_tracking_code`
  - `confirm_accepts_persian_digit_code` (Review Focus 2)
  - `wrong_code_counts_down`
  - `fifth_wrong_code_burns_and_frees_the_slot`
  - `expired_hold_cannot_confirm_and_frees_the_slot`
  - `staff_approval_gives_pending_approval`
  - `payment_before_confirmation_is_refused_for_now`
  - `cancel_token_hash_stored_and_token_not_in_row`
  - `agent_cannot_confirm`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test confirm`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run it, plus `h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): confirm a hold with its SMS code`.

### Task 9: Core `booking` block and the visitor pages (direct path)

**Files:**
- Modify `crates/core/src/site/blocks.rs`: `BookingProps` and a `BlockDef` after `"form"`, group `contact`.
- Create `themes/default/blocks/booking.html` and `themes/default/booking/{code,done,taken,expired,cancel}.html`.
- Create `crates/server/src/booking.rs` and `crates/server/tests/booking_flow.rs`.
- Modify `crates/server/src/public.rs`: `public_router` merges `booking::routes()`; `render_page_drafts` loads the booking view when a block of type `booking` exists; `render_block` passes it as `booking`.
- Modify `crates/server/src/pack.rs:158-170`: a `booking` block needs the `appointments` module, the same check as `form` → leads.

**Interfaces:**
- `BookingProps { title: Option<String>, service: Option<String> /* fixes the service; skips step 1 */, submit_label: String /* default «گرفتن نوبت» */ }`. Description: "Online booking: service, doctor, day and time, then name and mobile. Needs the appointments module."
- Page query on GET `/{slug}`: `s` (service), `p` (provider or `any`), `d` (day). The server runs `appointment.find_slots` as `Actor::visitor(vec!["appointment:visit".into()])`.
- Routes (`booking::routes() -> Router<AppState>`, body limit `forms::BODY_LIMIT`):
  - `POST /b/{slug}/{block_id}/hold`, form fields `token`, `name`, `mobile`, `q_<i>` answers, honeypot `website`:
    1. Honeypot → redirect as if sent.
    2. Per-address limit `state.intake_limiter`.
    3. Run `appointment.hold`.
    4. With a `code`, send it (Task 10). Without one, `303` to `/b/{slug}/{block_id}/done/{booking}`.
  - `GET /b/{slug}/{block_id}/code/{booking}`: code form.
  - `POST /b/{slug}/{block_id}/confirm`, fields `booking`, `code`.
  - `GET /b/{slug}/{block_id}/done/{booking}`: shows the tracking code. It reads only `tracking_code`, `status`, service name, day label and time. No name or mobile is shown, because the URL is shareable.
- Error pages:
  - `slot.taken`, `slot.invalid` → `taken.html` («این زمان همین حالا گرفته شد»), with a link back to the page carrying `s`, `p` and `d`, so the choices are kept;
  - `hold.expired` → `expired.html`, which links back the same way;
  - field errors → re-render the block with messages via `forms::field_message`. Make it `pub(crate)`.

- [ ] **Step 1: Write failing tests** in `crates/server/tests/booking_flow.rs`, following `forms` tests: `build_app(Config::minimal)`, seed through commands, publish a page with a booking block. Set `sms_code=false` in `booking_settings` for this task.
  - `page_without_query_lists_services`
  - `choosing_service_lists_doctors_and_any`
  - `choosing_day_lists_times_as_buttons`: the HTML contains one `<button name="token"` per slot and no `<script`.
  - `fixed_service_block_skips_step_one`
  - `booking_without_sms_shows_tracking_code`
  - `taken_slot_shows_taken_page_with_choices_kept`
  - `honeypot_pretends_success_and_writes_nothing`
  - `block_with_no_free_days_shows_the_empty_note` (Review Focus 5)
  - `pack_with_booking_block_refused_without_appointments_module` (`#[cfg(not(feature = "appointments"))]`, mirroring the leads test)
  - `public_logs_hold_no_personal_values`: capture `tracing` output during a booking with `tracing-test` or the existing capture helper; assert the name and mobile are absent.
- [ ] **Step 2:** `cargo test -p karb-server --test booking_flow`. Expected: FAIL.
- [ ] **Step 3:** Implement the block def, templates (RTL, Persian, theme tokens only, buttons as `<button>` in GET/POST forms), routes and the pack check.
- [ ] **Step 4:** Run `cargo test -p karb-server --test booking_flow --test blocks_catalogue --test site_e2e`. Expected: PASS. Regenerate the block catalogue fixtures and check that only `booking` was added.
- [ ] **Step 5:** Commit `feat(site): booking block and no-JS visitor booking pages`.

### Task 10: Sending the code SMS from the route, with limits

**Files:**
- Modify `crates/server/src/booking.rs` and `crates/server/src/app.rs` (state).
- Modify `crates/core/src/config.rs`: `[appointments] codes_per_hour`, default 30.
- Test: `crates/server/tests/booking_flow.rs`.

**Interfaces:**
- `AppState.booking_limits: Arc<BookingLimits>`, where `BookingLimits { codes_site: RateLimiter /* codes_per_hour per hour, 1 key */, wrong_by_ip: RateLimiter /* 20 per 15 min */ }`.
- The per-phone limit is shared with end-user sign-in through `state.end_users.codes_by_phone` (spec §5.5), keyed by the normalized phone.
- The code SMS text is exactly `"کد تأیید نوبت شما در {site_name}: {code}"`, sent with `state.end_users.sms.send(phone, text)`.
- Order of checks: the phone limit, then the site cap, then hold. On a send failure, set the booking to `expired` (run `appointment.release_hold`: `Never`, perm `appointment:system`, not a visitor command) and show «ارسال پیامک ناموفق بود؛ چند دقیقه بعد دوباره امتحان کنید».

- [ ] **Step 1: Write failing tests**, with the fake SMS provider from the end-user tests and `sms_code=true`:
  - `hold_sends_one_code_sms_then_confirm_books`
  - `code_sms_text_is_fixed`
  - `phone_limit_shared_with_sign_in` (exhaust it through `/account` sign-in codes; booking hold refused)
  - `site_hourly_cap_refuses_hold_before_writing`
  - `failed_sms_expires_the_hold_and_frees_the_slot`
  - `wrong_codes_from_one_address_are_limited`
- [ ] **Step 2:** `cargo test -p karb-server --test booking_flow`. Expected: FAIL.
- [ ] **Step 3:** Implement it. Add `appointment.release_hold` to the module (the agent F1 list is untouched because it is `Never`).
- [ ] **Step 4:** Run it, plus `h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(server): booking codes by SMS with shared limits`.

## Slice 4: staff side

### Task 11: Staff commands: book, reschedule, set_status, day

**Files:** Create `crates/modules/appointments/src/staff.rs` and `tests/staff.rs`. Modify `h0_safety.rs` (`agent_auto_allowed += "appointment.day"`).

**Interfaces — Produces:**
- `appointment.book`: perm `booking:write`, `Ask`. Input `{ service, provider: Option<String>, start: String, name, mobile, answers, idempotency_key: String, notify: bool }`.
  - It uses the same availability re-check as hold, but ignores `online`, `min_notice_min` and `horizon_days`, because staff may book inside notice.
  - Source is `staff`, or `agent` for agents. It finalizes immediately, with no code.
- `appointment.reschedule`: perm `booking:write`, `Ask`. Input `{ booking, start, provider: Option<String>, idempotency_key }`.
  - It checks the new slot as `book` does and creates a new booking with `rescheduled_from`.
  - The old booking goes to `cancelled` in the same transaction, which frees its cells. The SMS goes out in Task 12.
- `appointment.set_status`: perm `booking:write`, `Ask`. Input `{ booking, status }`. The allowed transitions, exactly as spec §5.6, are:

  | From | To |
  |---|---|
  | `booked` | `confirmed`, `attended`, `no_show`, `cancelled` |
  | `confirmed` | `attended`, `no_show`, `cancelled` |
  | `attended` | `no_show` |
  | `no_show` | `attended` |
  | `pending_approval` | `booked`, `cancelled` |

  Anything else → `Invalid` root `status.transition`.
- `appointment.day`: perm `booking:read`, `Auto`. Input `{ date: String /* YYYY-MM-DD */, location: Option<String> }`.
  - Output `{ date_label, providers: [{id,name, bookings: [{id, start_label, end_label, service, status, name, mobile, tracking_code, allowed: [status]}]}] }`.
  - For an `Agent` actor: `name` → «بیمار», and `mobile` is masked to its last 4 digits (`*******1234`).

- [ ] **Step 1: Write failing tests:**
  - `staff_book_inside_notice_is_allowed`
  - `staff_book_still_refuses_overlap`
  - `reschedule_moves_and_frees_old_cells`
  - `every_allowed_transition_passes_every_other_fails` (table-driven over all 9×9 pairs)
  - `day_view_groups_by_provider_in_local_time`
  - `day_view_redacts_for_agent`
  - `agent_book_needs_approval`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test staff`. Expected: FAIL.
- [ ] **Step 3:** Implement it, sharing the re-check with `hold.rs` through `pub(crate) fn check_slot(...)`.
- [ ] **Step 4:** Run it, plus `h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): staff booking, reschedule, status and day view`.

### Task 11b: Dashboard: Jalali date widget, day view, switches page

**Files:**
- Create `web/dashboard/src/lib/widgets/JalaliDate.svelte` and `JalaliDate.test.ts`, registered for `x-widget: "date"` where `SchemaForm` maps widgets.
- Create:
  - `web/dashboard/src/routes/appointments/{+page.svelte, data.ts, logic.ts, menu.ts, messages.ts, appointments.test.ts}` (day view «نوبت‌ها»);
  - `web/dashboard/src/routes/appointments/settings/+page.svelte` and `settings.test.ts` (switches «تنظیمات نوبت‌دهی»).
- Follow `routes/crm` for module gating (`modules()`), menu registration and tests.

**Interfaces:**
- `JalaliDate` value: an ISO `YYYY-MM-DD` string. It shows Jalali year/month/day selects with Persian digits and converts with `$lib/jalali.ts`; add `toJalali` and `fromJalali` there, with tests against the same pairs as Task 1.
- Day view:
  - It calls `appointment.day` for the chosen date and renders one column per provider (stacked on phones).
  - Each booking shows one button per entry in `allowed`, labelled with the status `x-labels`. Each button calls `appointment.set_status`.
  - «نوبت جدید» opens a dialog: service, doctor, a time from `appointment.find_slots` as staff, name, mobile → `appointment.book` with a fresh `crypto.randomUUID()` idempotency key.
- Switches page:
  - It loads the one `booking_settings` row, or creates it with `key: "site"` on first save, and renders it with `SchemaForm`.
  - Under every field it shows the effective source: «پیش‌فرض موتور» when empty.
  - Service and doctor forms show empty override fields with the hint `پیش‌فرض سایت: <value>`; `logic.ts` exports `siteDefaultHint(field, settings)`.

- [ ] **Step 1: Write failing vitest tests:**
  - `jalali_date_round_trips_iso`
  - `day_view_renders_columns_and_allowed_buttons`
  - `status_button_runs_set_status`
  - `new_booking_sends_idempotency_key`
  - `switches_page_creates_the_row_once`
  - `site_default_hint_shows_inherited_value`
- [ ] **Step 2:** `pnpm -C web/dashboard test -- appointments JalaliDate`. Expected: FAIL.
- [ ] **Step 3:** Implement the widget, pages and menu entry (section `audience`, icon `calendar`).
- [ ] **Step 4:** Run `pnpm -C web/dashboard test && pnpm -C web/dashboard check && pnpm -C web/dashboard build`. Expected: PASS. Run `cargo test -p karb-server --test dashboard_e2e` if that test exists, or the dashboard-e2e suite as CI runs it, then regenerate its fixtures.
- [ ] **Step 5:** Commit `feat(dashboard): appointments day view, switches page, Jalali date widget`.

## Slice 5: messages, reminders, cancel link (needs PR #209)

### Task 12: Messages and `appointment.run_due`

**Files:**
- Modify `crates/core/src/sdk.rs`: `pub mod outbox { pub use crate::outbox::enqueue; }` and `notify::owner_via`.
- Modify `crates/core/src/notify.rs`.
- Create `crates/modules/appointments/src/messages.rs`, `src/due.rs` and `tests/messages.rs`.
- Modify `crates/server/src/app.rs`: `spawn_appointments_due`, every 5 minutes, supervised like `spawn_retention_sweep`.

**Interfaces:**
- `karb_core::notify::owner_via(tx, ctx, text: &str, bale: bool, sms: bool) -> anyhow::Result<bool>`. Same as #209's `owner`, but limited to the given channels; `owner` becomes `owner_via(.., true, true)`.
- The module's `messages.rs` holds fixed Persian templates as `pub fn` returning `String`. Inputs are the service name, `day_label`, `HH:MM` with Persian digits, the tracking code and the cancel URL:
  - `booked_sms`: «نوبت شما ثبت شد: {service}، {day} ساعت {time}. کد پیگیری: {code}» + «\nلغو: {url}» when there is a cancel URL.
  - `pending_sms`: «درخواست نوبت شما ثبت شد و پس از تأیید مطب خبر می‌دهیم. کد پیگیری: {code}»
  - `reminder_sms`: «یادآوری: فردا {day} ساعت {time} نوبت {service} دارید. کد پیگیری: {code}»
  - `rescheduled_sms`: «نوبت شما به {day} ساعت {time} منتقل شد. کد پیگیری: {code}»
  - `cancelled_sms`: «نوبت {code} لغو شد.»
  - `owner_text`: «نوبت تازه: {service}، {day} ساعت {time}، {provider}» (no patient name or mobile beyond what `notify` already allows; the spec permits the owner alert only).
- `pub(crate) async fn queue_booked(tx, ctx, booking: &Value, cancel_url: Option<&str>)`: patient SMS via `outbox::enqueue(.., "sms", mobile, ..)` and the owner alert per the `owner_alert` snapshot. It replaces Task 8's stub; reschedule and cancel call the matching templates.
- `appointment.run_due`: perm `appointment:system`, `Never`. It returns `{ expired: u32, reminded: u32 }` and:
  1. sets every `held` booking with `hold_expires_at ≤ now` to `expired`;
  2. for each location, when local `now.hour() ≥ reminder_hour` from the snapshot, sends one `reminder_sms` for each occupying `booked`/`confirmed` booking whose `local_date` is tomorrow and `reminded_at` is null, then sets `reminded_at`. This covers the same-evening catch-up: a late booking for tomorrow is reminded on the next run that evening.
- Server: run as `Actor { kind: System, perms: vec!["appointment:system".into()], ..Actor::system() }`.

- [ ] **Step 1: Write failing tests:**
  - `booking_queues_patient_sms_and_owner_alert` (`TestSite::outbox()`)
  - `owner_alert_switch_bale_only`
  - `owner_alert_switch_none`
  - `reminder_once_the_evening_before`
  - `reminder_respects_switch_off`
  - `late_booking_for_tomorrow_reminded_same_evening`
  - `run_due_expires_stale_holds`
  - `reschedule_and_cancel_send_notices`
  - `sms_bodies_never_reach_event_log`
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test messages && cargo test -p karb-core --test notify`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run it, plus `cargo test -p karb-core --test sdk_boundary`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): confirmation, reminder and owner messages`.

### Task 13: Cancel link

**Files:**
- Create `crates/modules/appointments/src/cancel.rs` and `tests/cancel.rs`.
- Modify `crates/server/src/booking.rs` (routes) and `h0_safety.rs` (`VISITOR_COMMANDS += "appointment.cancel_by_link"`).

**Interfaces:**
- `appointment.cancel_by_link`: perm `appointment:visit`, `Never`, `VISITOR true`. Claude's call: this third visitor command is the patient-side half of the founder's self-cancel decision (spec §6).
  - Input `{ token: String, cancel: bool }`. The booking is looked up by `sha256(token)` in `cancel_token_hash`.
  - Output `{ service, day_label, time, tracking_code, status, cancellable: bool, phone: Option<String> /* site phone from SiteSettings when not cancellable */ }`.
  - `cancellable` = the status is `booked`/`confirmed`/`pending_approval`, self-cancel is on in the snapshot, and `now < start_at − cancel_window_hours`.
  - When `cancel` is true and the booking is cancellable: status → `cancelled` (frees cells), clear `cancel_token_hash`, queue `cancelled_sms` and the owner alert.
  - An unknown token gives `NotFound`, shown as «این پیوند معتبر نیست».
- Routes: `GET /b/cancel/{token}` shows the summary and a POST button. `POST /b/cancel/{token}` cancels, then shows «نوبت لغو شد». The per-address limit is `intake_limiter`.

- [ ] **Step 1: Write failing tests:**
  - `cancel_before_window_frees_slot`
  - `after_window_shows_phone_not_button`
  - `self_cancel_off_shows_phone`
  - `token_works_once`
  - `unknown_token_is_not_found`
  - `get_never_cancels`
  - Server: `cancel_page_has_no_script_and_no_name`.
- [ ] **Step 2:** `cargo test -p karb-module-appointments --test cancel && cargo test -p karb-server --test booking_flow`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run it, plus `h0_safety`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(appointments): patient cancel link`.

## Slice 6: clinic seed

### Task 14: Generic entity seeding in packs, and the clinic seed

**Files:**
- Modify `crates/server/src/pack.rs`:
  - `Pack.seed: Vec<SeedRow>`, `#[serde(default, skip_serializing_if = "Vec::is_empty")]`;
  - its apply step after posts and plans;
  - its dry-run lines.
- Test: `crates/server/tests/pack_targets.rs`.
- Modify `docs/guides/` with the pack format section (one paragraph and an example).
- Out of repo (founder ops dir, not committed): `~/.local/share/karbaft-ops/clinics/{sample-customer-3,sample-customer-4,sample-customer-5}/pack/pack.json`.

**Interfaces:**
- `pub struct SeedRow { #[serde(rename = "type")] pub type_: String, pub key: String, pub data: serde_json::Value }`.
- Any string value in `data` of the form `"@<key>"` is replaced with the id of the row seeded (or found) under that key; an unknown key errors before any write.
- A row is "already there" when a row of the same type has equal values for the title field and every `x-ref` field. Its id is then reused and nothing is written.
- Dry run prints `+ seed <type> <key>` or `= seed <type> <key>`.
- Rows are created through `<type>.create` as the pack's actor, so validation, hooks and events apply.
- `seed` rows of an entity type whose module is absent or disabled → the error `pack needs module <id>`, before any write.
- Clinic seed content, as each pack's seed:
  - one `location`;
  - the clinic's doctors as `provider`;
  - its main services from the ported pages (`duration_min` 30 unless the page says otherwise);
  - `provider_service` links;
  - weekly `availability_rule`s from the clinic's published hours: Saturday–Wednesday 09:00–13:00 and 16:00–20:00, Thursday 09:00–13:00, where the page gives none;
  - `booking_settings` `{ key: "site", buffer… }` with the clinic column of §5.10: start step 15, after-buffer 10 on services;
  - a `booking` block on a new page `nobat` («نوبت‌دهی»), linked from the menu.

  Hours and doctor names come from each clinic's `REPORT.md`, and anything unverified is listed in the PR description for the founder.

- [ ] **Step 1: Write failing tests** in `pack_targets.rs`:
  - `seed_rows_are_created_and_refs_resolved`
  - `seed_is_idempotent_on_second_apply`
  - `seed_dry_run_writes_nothing`
  - `unknown_seed_ref_fails_before_any_write`
  - `seed_for_absent_module_fails_before_any_write`
  - `clinic_fixture_pack_gives_bookable_slots`: a fixture pack under `crates/server/tests/fixtures/clinic-pack/` → `appointment.find_slots` returns slots for next Saturday.
- [ ] **Step 2:** `cargo test -p karb-server --test pack_targets`. Expected: FAIL.
- [ ] **Step 3:** Implement it. Then write the three clinic seeds in the ops dir and validate each with `target/debug/karb pack apply --dry-run <dir>` against a scratch site (default features).
- [ ] **Step 4:** Run `cargo test --workspace`, `cargo test --workspace --no-default-features` (the build without leads and appointments must still pass), and `pnpm -C web/dashboard test`. Expected: PASS.
- [ ] **Step 5:** Commit `feat(pack): generic entity seed rows; clinic booking seed`.

### Task 15: Whole-branch checks and the FD-27 matrix

**Files:** Modify `crates/server/tests/site_e2e.rs` (or the existing conformance suite that runs blocks × brands × widths).

- [ ] **Step 1:** Add the `booking` block's fixture to the block conformance run: every brand, light and dark, 360/768/1280 widths, motion reduced. Assert no horizontal scroll at 360 px and decorative JS ≤ 2 KiB gzipped.
- [ ] **Step 2:** `cargo test -p karb-server --test site_e2e && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check`. Expected: PASS.
- [ ] **Step 3:** Check that the privacy sweep `crates/core/tests/event_privacy.rs` covers `booking`. Add a case if it iterates over a fixed list.
- [ ] **Step 4:** Commit `test(appointments): booking block in the conformance matrix`. Open a draft PR to `dev` linking the spec and this plan.

---

## Not in this plan (later slices, from spec §7)

- Law: `pending_payment` + Zibal, location modes on the visitor page, staff-approval screens.
- Repair: resource-pool screens.
- AI tools: signed slot tokens, `appointments_*` tool names, and R-tier wiring once the AI engine lands.
- Cut-over of the three clinics' live sites: founder decision, after consent.
