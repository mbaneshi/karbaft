# Appointment infrastructure: how mature systems model it, and the right model for karb

**Date:** 2026-12-12 · **For:** the appointments design (`docs/superpowers/specs/2026-12-12-appointments-design.md`) · **Box:** engine (`karb`)
**Method:** primary sources only (official API references, OpenAPI specs, Prisma schema and source on GitHub, RFCs, SQLite/Postgres docs). **[inference]** marks my reasoning; **[Rec]** marks recommendations. Where a page could not be fetched, it says so.

## TL;DR

1. Every mature system has the same five nouns: **service** (event/appointment type), **provider** (host/practitioner/calendar), **schedule** (weekly rules + dated overrides), **booking**, and optionally **resource** (room/chair/device with a quantity). The draft already has four of them; the missing one is **resource**.
2. The draft's "weekly template + per-day exception" is exactly Calendly's `wday` + `date` rules and Cal.com's `availability` + `overrides`. Keep it. Do **not** adopt RRULE for working hours.
3. Change exceptions from "lists of times" to **time ranges** (closed range / extra open range). Times depend on service length, so a list of times breaks as soon as services differ.
4. Separate **duration**, **buffer before/after** and **start step** on the service (Cal.com: `length`, `beforeEventBuffer`, `afterEventBuffer`, `slotInterval`). The draft conflates them into one "slot length".
5. Add **resource pools with N units** (Jane's model: "an appointment can require more than one Resource"). Capacity > 1 (repair drop-off desk, 4 at once) is then just a pool with 4 units, so no separate "seats" model is needed in v1.
6. Availability = intersection: provider free time ∩ (for each required pool, at least one unit free) − buffers − holds − notice/horizon. Pure function, clock injected.
7. Overlap guarantee in SQLite: keep the draft's **occupancy cells + unique index**, but key cells by **calendar** (a provider *or* a resource unit), use one **site-wide 5-minute grid**, and write buffer cells too. SQLite serialises writers, so a check-then-insert inside `BEGIN IMMEDIATE` is already race-free; the unique index is the belt-and-braces DB invariant.
8. Cal.com, on Postgres, does **not** use an exclusion constraint: its only DB-level guard is a unique `idempotencyKey` derived from `(start, end, userId)`, which catches exact duplicates only. Our cells are stronger.
9. AI surface: five tools (`appointments_find_slots`, `_hold`, `_book`, `_reschedule`, `_cancel`) plus `_list`; idempotency key on every write; a hold with expiry as the explicit two-phase step; anything that texts a patient is R3 and needs the admin's per-item confirmation (A1).
10. Per-industry variation is **data** (service fields, intake questions, location modes, confirmation mode, cancellation window); assignment strategies and payment gating are **code** with a small enum.

---

## 1. Domain model of mature systems

### 1.1 Cal.com (open source, Postgres/Prisma)

Read from `packages/prisma/schema.prisma` on `main` (<https://github.com/calcom/cal.com/blob/main/packages/prisma/schema.prisma>):

- **EventType** (the service) carries: `length` (minutes), `slotInterval` (nullable), `beforeEventBuffer`, `afterEventBuffer`, `minimumBookingNotice` (default 120), `periodType` (`UNLIMITED | ROLLING | ROLLING_WINDOW | RANGE`) + `periodDays`, `bookingLimits` and `durationLimits` (JSON), `seatsPerTimeSlot`, `schedulingType` (`ROUND_ROBIN | COLLECTIVE | MANAGED`), `requiresConfirmation`, `locations` (JSON), `bookingFields` (JSON), `price`/`currency`, `maxActiveBookingsPerBooker`, `onlyShowFirstAvailableSlot`, `offsetStart`, `scheduleId`, `restrictionSchedule`. Source: same schema file.
- **Schedule** = named, has `timeZone`, owns many **Availability** rows. **Availability** = `days Int[]`, `startTime`/`endTime` (`@db.Time`), and an optional `date` (`@db.Date`): a row with `date` set is a date override. Source: schema file.
- **Host** links user ↔ event type with `isFixed`, `priority`, `weight`, optional per-host `scheduleId`, optional `location`. Source: schema file. (Fixed hosts must all attend; round-robin picks among the rest **[inference from field names, consistent with docs below]**.)
- **Booking**: `startTime`, `endTime`, `status` (`CANCELLED | ACCEPTED | REJECTED | PENDING | AWAITING_HOST`), `idempotencyKey @unique`, `fromReschedule`, `rescheduled`, seats via `BookingSeat`. Source: schema file.
- **SelectedSlots** (temporary holds): `userId`, `slotUtcStartDate`, `slotUtcEndDate`, `uid`, `releaseAt`, `isSeat`. Source: schema file; written by `reserveSlot.handler.ts` with `releaseAt = now + MINUTES_TO_BOOK` (<https://github.com/calcom/cal.com/blob/main/packages/trpc/server/routers/viewer/slots/reserveSlot.handler.ts>).
- **OutOfOfficeEntry**: `start`, `end`, optional `toUserId` (redirect to another host). Source: schema file.
- API v2 event types expose `lengthInMinutesOptions` (booker chooses among several durations), `slotInterval` ("length of each bookable slot, defaults to the event length"), `bookingLimitsCount`/`bookingLimitsDuration` per day/week/month/year, `bookingWindow`, `confirmationPolicy` ("always or based on a notice threshold"), `recurrence`. Source: <https://cal.com/docs/api-reference/v2/event-types/create-an-event-type>.
- Schedules API: `timeZone`, `availability: [{days, startTime, endTime}]`, `overrides: [{date, startTime, endTime}]`. Source: <https://cal.com/docs/api-reference/v2/schedules/create-a-schedule>.
- `/v2/slots`: `start`, `end`, `timeZone`, `duration` (for multi-duration types), `format=range`, `bookingUidToReschedule` ("frees the original booking's time so it appears as available"); response maps each date to slots; seated events add `attendeesCount`. Source: <https://cal.com/docs/api-reference/v2/slots/get-available-time-slots-for-an-event-type>.
- `POST /v2/slots/reservations`: holds a slot, `reservationDuration` default **5 minutes**, returns `reservationUid` and `reservationUntil`. Source: <https://cal.com/docs/api-reference/v2/slots/reserve-a-slot>.

**How Cal.com prevents double booking.** App code re-checks availability (`ensureAvailableUsers` throws `NoAvailableUsersFound`; <https://github.com/calcom/cal.com/blob/main/packages/features/bookings/lib/handleNewBooking/ensureAvailableUsers.ts>), then inserts. The only DB-level guard is the unique `idempotencyKey = uuidv5(start.end.userId[.reassignedById])`, set on `ACCEPTED` and nulled on cancel/reject (<https://github.com/calcom/cal.com/blob/main/packages/prisma/extensions/booking-idempotency-key.ts>). **[inference]** Two concurrent bookings with *different* lengths or starts that overlap are not stopped by the database; under Postgres READ COMMITTED the app check can race. No `EXCLUDE` constraint appears in the schema.

### 1.2 Calendly (OpenAPI spec, <https://developer.calendly.com/openapi/calendly-api.yaml>)

- **AvailabilityRule**: `type` = `wday` or `date`; `intervals` of `"HH:MM"` local to the schedule's timezone; "you must include exactly one wday rule for each day of the week … date rules are optional overrides on top of the weekly rules"; an empty intervals array = no availability that day. Source: spec, schema `AvailabilityRule`.
- Event types have `duration_options`, `locations`, `custom_questions`, and `pooling_type` = `round_robin` ("alternates between hosts") | `collective` ("invitees pick a time when all participants are available") | `multi_pool`. Source: spec, `EventTypePoolingType`.
- `GET /event_type_available_times`: "candidate times … Date range can be no greater than 31 days"; optional `include_unavailable` returns unavailable slots with `unavailability_reasons`. Source: spec, path `/event_type_available_times`.
- `GET /user_busy_times`: range "no greater than 1 week (7 days)". Source: spec.
- `POST /invitees` (Scheduling API) books directly with `event_type`, `start_time`, `invitee`, `location`, `questions_and_answers`. Source: spec, path `/invitees`.

### 1.3 Acuity Scheduling

- `GET /availability/times?date&appointmentTypeID[&calendarID][&addonIDs[]][&timezone][&ignoreAppointmentIDs[]]`; without `calendarID` it checks "across all calendars the appointment type is offered on"; `ignoreAppointmentIDs` is for rescheduling. Source: <https://developers.acuityscheduling.com/reference/get-availability-times>.
- A "calendar" is the bookable provider unit. **Resources** (rooms, equipment) "add restrictions on top of your availability" and cap concurrent appointments across calendars; they "don't work for calendars in different time zones". Source: <https://help.acuityscheduling.com/hc/articles/16676949567757> (the page returned 403 to my fetcher; facts taken from the search-result extract of that page, so treat as secondary).

### 1.4 Cliniko (clinic PMS)

- **Business** = a location ("Businesses are typically used for each physical location"). **AppointmentType**: `duration_in_minutes`, `max_attendees` (0–100, i.e. group classes), `online_payments_mode` (`deposit_required | optional | required`), `deposit_price`, `online_bookings_lead_time_hours`, `telehealth_enabled`, confirmation/reminder/follow-up template ids, linked `practitioner_ids`. Source: <https://docs.api.cliniko.com/openapi/appointment-type>.
- Available times are addressed by the triple **business × practitioner × appointment type**: `GET /businesses/{b}/practitioners/{p}/appointment_types/{t}/available_times?from&to`, max **7 days**, plus `next_available_time`; they respect "maximum appointments per day segment, minimum advance booking time, how far ahead". Source: <https://docs.api.cliniko.com/openapi/available-time>, <https://docs.api.cliniko.com/openapi/practitioner-availability>.
- Availability is `daily_availabilities` ("regularly scheduled availabilities of a practitioner at a business") plus `unavailable_blocks` (with a `/conflicts` endpoint) and `availability_blocks`. Source: <https://docs.api.cliniko.com/openapi/practitioner-availability>.

### 1.5 Jane App

- **Resources** belong to a **Resource Pool**; quantity = number of resources in the pool ("two CO2 lasers would be two resources in one pool"); a treatment lists the pools it needs; "An appointment can require more than one Resource – Jane will make sure they are all available"; "Resources work by limiting appointment availability"; Jane warns not to add resources when one practitioner alone uses a room. Source: <https://jane.app/guide/resource-booking>.

### 1.6 Odoo Appointments

- **Correction to the brief:** the `appointment` module is **not** in the open-source community repo (`github.com/odoo/odoo/tree/18.0/addons/appointment` → 404; `addons/calendar` and `addons/resource` exist), so it is an Enterprise module. Odoo's open `resource.calendar` model has `attendance_ids` (weekly lines), `leave_ids`, `tz`, `two_weeks_calendar`. Source: <https://github.com/odoo/odoo/blob/18.0/addons/resource/models/resource_calendar.py>.
- From the docs: **Availability on** = Users *or* Resources; choosing Resources reveals **Manage Capacities** ("limits the number of participants based on the capacity of the resources selected"); each resource has a **capacity**; **linked resources** can be combined ("only used when using the auto-assign Assignment Method"); assignment methods "Pick User/Resource then Time", "Select Time then User/Resource", "Select Time then auto-assign"; **Pre-Booking Time**; scheduling window "Up to X days into the future"; **Allow Cancelling** cut-off; **Manual Confirmation**; **Questions** with "Mandatory Answer"; schedule lines "Every <weekday> From–To". Source: <https://www.odoo.com/documentation/18.0/applications/productivity/appointments.html>.

### 1.7 Google Calendar free/busy

- `POST /calendar/v3/freeBusy` returns only **busy** intervals per calendar (`start` inclusive, `end` exclusive); free time is the gaps. Source: <https://developers.google.com/workspace/calendar/api/v3/reference/freebusy/query>. Useful as a mental model: availability = open rules − busy.

### 1.8 Common concepts and differences

| Concept | Cal.com | Calendly | Acuity | Cliniko | Jane | Odoo | **Draft** |
|---|---|---|---|---|---|---|---|
| Service | EventType | Event type | Appointment type | Appointment type | Treatment | Appointment type | `service` |
| Provider | User/Host | User/host | Calendar | Practitioner | Practitioner | User *or* Resource | `practitioner` |
| Location/branch | `locations` (meeting place) | `locations` | — | **Business** | Location | Resource location | none |
| Weekly hours | Availability(days, times) | `wday` rules | calendar hours | daily_availabilities | shifts | attendance lines | `schedule` |
| Dated override | Availability(date) | `date` rules | (UI) | availability/unavailable blocks | shifts/breaks | leaves | `exception` (times list) |
| Duration choice | `lengthInMinutesOptions` | `duration_options` | addons | per type | per treatment | per type | per service |
| Start step ≠ duration | `slotInterval` | slot interval | (UI) | — | — | — | conflated |
| Buffers | before/after | (UI) | (UI) | — | — | — | none |
| Min notice / horizon | `minimumBookingNotice`, `periodType` | (UI) | (UI) | lead_time_hours | (UI) | pre-booking, X days | settings (global) |
| Limits per period | `bookingLimits`, `durationLimits` | — | — | per day segment | — | — | none |
| Capacity > 1 | `seatsPerTimeSlot` | group event | class slots | `max_attendees` | group | resource capacity | none (non-goal) |
| Resource (room/device) | — | — | Resources | — | **Resource pools, N units** | Resources (+linked) | none (non-goal) |
| Multi-provider | round robin / collective / managed | round_robin / collective / multi_pool | any calendar | per practitioner | — | auto-assign | "any" = earliest |
| Hold before confirm | SelectedSlots, 5 min | — | — | — | — | — | `held` + expiry |
| Approval | `requiresConfirmation` / policy | — | — | — | — | Manual Confirmation | none |
| Payment | `price`, `PaymentOption ON_BOOKING|HOLD` | — | yes | deposit modes | yes | (not in page) | non-goal |
| Intake questions | `bookingFields` | `custom_questions` | intake forms | — | intake | Questions | none |
| DB overlap guard | unique key on exact (start,end,user) | n/a | n/a | n/a | n/a | n/a | **unique cells** |

Sources: rows above, §1.1–1.7. "(UI)" = exists in the product UI but I did not confirm it in the API reference.

**What differs and why it matters [inference]:** US meeting tools (Cal.com, Calendly) centre on *people's calendars*; clinic tools (Cliniko, Jane) centre on *practitioner × location × type* and add *resources*; Odoo lets a type be resource-only (tables, courts). karb's three first industries map to: clinic = practitioner + optional chair/device; law = practitioner + location mode; repair = **resource-only** (a drop-off desk with capacity), technician optional. So the model must allow a service to need zero providers.

## 2. Multi-resource bookings

- **Jane:** treatment → required resource pools; booking assigns one unit per pool; only times when "every required resource is free" are offered. Source: <https://jane.app/guide/resource-booking>.
- **Acuity:** a resource attached to an appointment type caps concurrent bookings across all calendars offering it. Source: help article above (secondary).
- **Odoo:** a type is either user-based or resource-based; capacity and "linked resources" (combine two tables) apply only to resource-based types with auto-assign. Source: Odoo docs above. **[inference]** Odoo cannot natively say "needs Dr X **and** chair 2"; Jane can.
- **Cal.com:** "collective" requires all fixed hosts to be free, which is an intersection over *people*; there is no room/equipment entity in the schema. Source: schema (`SchedulingType`, `Host.isFixed`).

**Intersection algorithm [inference, standard interval arithmetic]:** for a candidate provider p and service s with required pools P1..Pk (qty q_i each):
`free_p = open(p) − closed(p) − busy(p)`; for each pool, `free_Pi(t) = #units u in Pi free at t ≥ q_i`; candidate start t is valid if `[t − before, t + duration + after) ⊆ free_p` and every pool has q_i units free over the same window, picking concrete units at hold time (lowest id first = deterministic). Busy intervals already include the buffers of existing bookings.

**[Rec]** Pools have units; each unit optionally has its own weekly hours (a device in service only mornings); default = always open within site hours. Quantity per requirement defaults to 1.

## 3. Recurrence and calendars

- RFC 5545 defines RRULE/EXDATE/RDATE for recurring components (<https://www.rfc-editor.org/rfc/rfc5545#section-3.8.5>). RFC 7953 adds **VAVAILABILITY/AVAILABLE**: AVAILABLE subcomponents "MAY include recurrence properties", and PRIORITY "allows new VAVAILABILITY components to override others of lower ordinal priority". Source: <https://www.rfc-editor.org/rfc/rfc7953.html>.
- None of the products above store working hours as RRULE in their public APIs: Cal.com uses `days[] + times + optional date` (schema), Calendly `wday`/`date` rules (spec), Odoo weekly attendance lines (source). **[inference]** RRULE buys "every other Tuesday" and "first Saturday of the month" at the cost of an engine, an editor nobody non-technical can use, and Jalali-unaware rules (BYMONTHDAY in Gregorian months is wrong for Jalali month-based patterns).
- Rust `rrule` crate: 0.14.0 (2025-04-20), timezones via `chrono-tz`, follows RFC 5545 with flagged deviations (<https://docs.rs/crate/rrule/latest>); repo last pushed 2025-04-20, 36 open issues, not archived (GitHub API, <https://github.com/fmeringdal/rust-rrule>). Usable but slow-moving.
- **Jalali:** `icu_calendar` 2.4.0 (2026-10-22, ICU4X, very active) has `cal::Persian`, leap years "determined astronomically with respect to the vernal equinox" (<https://docs.rs/icu_calendar/latest/icu_calendar/cal/struct.Persian.html>). Smaller crates (crates.io API, 2026-12-12): `parsidate` 1.7.1 (2025-07-17, ~15k downloads), `jelal` 0.6.1 (2026-09-04), `jalali-calendar` 0.1.2 (2026-05-05, ~550 downloads), `chrono-persian` 0.1.2 (2024-11-26). karb already has an in-house arithmetic `to_jalali` in `crates/server/src/render.rs` and uses `chrono` + `chrono-tz`.
- Iran: "Iran no longer observes DST after 2022" (tzdb 2022b, <https://data.iana.org/time-zones/tzdb/NEWS>). So `Asia/Tehran` is a fixed +03:30 today, but historic data and any future change still go through tzdb.

**[Rec]** Weekly template (one row per provider/weekday/range, optional valid-from/until) + dated overrides; optional `week_parity` (odd/even weeks, like Odoo's `two_weeks_calendar`) only if a clinic asks. Store instants as UTC (or local + tz consistently), compute in `Asia/Tehran` via `chrono-tz`, render Jalali at the edge. Add a test that cross-checks the in-house `to_jalali` against `icu_calendar::cal::Persian` over the booking horizon (next 5 years) in CI only (dev-dependency), so we don't take ICU4X's size into the binary unless needed.

## 4. Storage and overlap guarantees

- **Postgres:** `EXCLUDE USING GIST (room WITH =, during WITH &&)` on `tsrange` (needs `btree_gist` for the scalar) rejects overlapping ranges per room. Source: <https://www.postgresql.org/docs/current/rangetypes.html#RANGETYPES-CONSTRAINT>. This is the textbook interval answer; it handles any duration but not capacity > 1 (needs N unit rows) and not multi-resource atomically except by inserting one row per (resource, range) in the same transaction **[inference]**.
- **SQLite:** no exclusion constraints. But "all transactions in SQLite show serializable isolation … by actually serializing the writes. There can only be a single writer at a time" (<https://www.sqlite.org/isolation.html>). `BEGIN IMMEDIATE` takes the write lock at BEGIN, so contention fails early with SQLITE_BUSY rather than mid-transaction (<https://www.sqlite.org/lang_transaction.html>). karb already uses `begin_with("BEGIN IMMEDIATE")` (`crates/core/src/notify.rs`, wallet tests).
- **Trigger option:** a `BEFORE INSERT` trigger can `SELECT RAISE(ABORT, …) WHERE EXISTS (overlap query)` and returns SQLITE_CONSTRAINT (<https://www.sqlite.org/lang_createtrigger.html>). That gives minute-precise intervals with a DB-enforced rule.

| Option | Variable durations | Buffers | Capacity > 1 | Multi-resource | DB-enforced | Cost |
|---|---|---|---|---|---|---|
| A. Interval rows + app check in `BEGIN IMMEDIATE` | yes | yes | count query | yes | no (code only) | lowest |
| B. Interval rows + overlap trigger | yes | yes | trigger counts | yes, one row per calendar | yes | trigger logic must cover UPDATE too |
| C. **Cells + unique index** (draft) | multiples of grid | yes if cells written | N unit calendars | yes, cells per calendar | yes, by a plain index | rows = minutes/grid per calendar |
| D. Postgres EXCLUDE | yes | via widened range | N units | rows per calendar | yes | not available (one SQLite per business) |

**[inference]** In SQLite, option A is already correct (single writer), so cells/trigger protect against *bugs*, not races. C is the most obviously-correct guard and is trivially testable; its one real constraint is the grid. With a 5-minute grid a 60-minute booking with doctor + chair writes 2 × 12 = 24 rows, negligible for one clinic.

**[Rec]** Keep C, generalised: `occupancy(calendar_id, cell_start_utc, booking_id, kind['work'|'buffer'], expires_at NULL)` with `UNIQUE(calendar_id, cell_start_utc)`; site-wide grid = 5 minutes; durations and buffers validated as multiples of 5. Keep the interval (`start_at`, `end_at`) on the booking row as the source of truth for display; cells are derived and rewritten on reschedule/cancel in the same transaction.

## 5. Configurability and extensibility

What the systems put in **data** (per type, editable by the owner):
- Intake questions: Cal.com `bookingFields` (JSON; "at least `email` or `attendeePhoneNumber` must be visible and required"), Calendly `custom_questions`, Odoo Questions with "Mandatory Answer". Sources: §1.
- Location modes: Cal.com `locations` incl. `address`, `attendeePhone`, `link`, `phone`; Cliniko `telehealth_enabled`. Sources: <https://cal.com/docs/api-reference/v2/bookings/create-a-booking>, Cliniko type page.
- Payment: Cal.com `price`/`currency` + `PaymentOption { ON_BOOKING, HOLD }` (schema); Cliniko `online_payments_mode` + `deposit_price`.
- Approval: Cal.com `requiresConfirmation`/`confirmationPolicy` (always or under a notice threshold); Odoo Manual Confirmation.
- Cancellation window: Odoo "Allow Cancelling" before X hours.
- Limits: Cal.com `bookingLimits`, `durationLimits`, `maxActiveBookingsPerBooker`; Cliniko "maximum appointments per day segment".
- Messages: Cliniko confirmation/reminder/follow-up template ids per type.

What stays **code** **[inference]:** the slot engine, assignment strategies (Cal.com's round-robin with `weight`/`priority`, Calendly's `pooling_type`, Odoo's three assignment methods are all fixed enums, not user scripts), payment provider flows, and message channels.

**[Rec]** For karb: per-service config fields (below) + intake questions reusing the lead form's field schema (same validator, same renderer, same no-JS form) + a small enum for assignment and confirmation. No scripting, no per-tenant hooks (plugins are compile-time crates anyway).

## 6. AI-native booking

- **Cal.com MCP server** wraps API v2; hosted at `https://mcp.cal.com/mcp` (OAuth 2.1) or self-hosted stdio; tools are filtered by `toolsets` (`bookings`, `availability`, `event-types`, `schedules`, …); tool names include `get_availability`, `get_busy_times`, `create_booking`, `reschedule_booking`, `cancel_booking`, `get_bookings`; generic API-catalog tools are limited to allowlisted read-only GETs; "cancelling a booking asks for confirmation in the card first"; "Treat event payloads as untrusted input". Source: <https://cal.com/docs/mcp-server>. Its help page gives a different tool count (34 vs 76), so the list is moving (<https://cal.com/help/cal-ai/mcp-server>). I found no first-party Calendly or Acuity MCP server.
- **MCP spec (2025-11-25):** "there SHOULD always be a human in the loop with the ability to deny tool invocations"; clients SHOULD "Present confirmation prompts … for operations"; servers MUST validate inputs, enforce access control, rate-limit. Business errors go in results with `isError: true` so the model can self-correct. Source: <https://modelcontextprotocol.io/specification/2025-11-25/server/tools>. `ToolAnnotations` (`readOnlyHint`, `destructiveHint` default true, `idempotentHint` default false, `openWorldHint`) are "hints … Clients should never make tool use decisions based on ToolAnnotations received from untrusted servers". Source: <https://modelcontextprotocol.io/specification/2025-11-25/schema>.
- **Anthropic:** "Provide extremely detailed descriptions", "Consolidate related operations into fewer tools", "Use meaningful namespacing", "return only high-signal information … stable identifiers". Source: <https://platform.claude.com/docs/en/agents-and-tools/tool-use/define-tools>.
- **OpenAI:** always enable strict mode; "Use enums and object structure to prevent invalid states"; "Don't make the model fill arguments you already know"; fewer than ~20 functions per turn; no guidance on confirmation or idempotency. Source: <https://developers.openai.com/api/docs/guides/function-calling>.
- **Governance mapping** (from the aiautobiz v2 research on agent governance, kept outside this repository, §3.2–3.3): R0/R1 reads → A3 silent (R1 with redaction); R2 reversible internal writes → A2 act-then-report; R3 external sends → A1 per-item approval; R4 money/irreversible → A0 never. The runtime research recommends idempotency keys on every R2+ call and approvals that park a run on a changeset (`2026-12-12-ai-engine-gateway-runtime.md` §1 items 6–7).

**[Rec] Tool surface** (namespaced, consolidated, results carry stable ids and Jalali + ISO times; personal data only where the role allows, redacted before any external model call):

| Tool | Does | Risk | Agency (v1) | Notes |
|---|---|---|---|---|
| `appointments_find_slots` | service, optional provider/date range/location mode → up to N slots with provider + resource summary | R0 (public data) | A3 | bounded range (≤14 days); returns `slot_token` (signed: service, provider, start, length) so the model never retypes times |
| `appointments_list` | bookings for a day/provider, or by tracking code | R1 | A3 | names/mobiles only to staff roles; redacted for model |
| `appointments_hold` | `slot_token` + `idempotency_key` → hold id, `expires_at` | R2 | A2 | no SMS; expires on its own; reversible |
| `appointments_book` | `hold_id` + patient ref (from CRM/lead record, not model text) + `idempotency_key` | R3 (texts the patient) | A1: admin confirms the summary card in chat | maps to `appointment.book_by_staff`, `Autonomy::Ask` |
| `appointments_reschedule` | booking id + new `slot_token` + key | R3 | A1 | atomic: new cells in, old cells out |
| `appointments_cancel` | booking id + reason + key | R3, destructive | A1 | never cancels within a paid booking without a human (R4 if refund) |
| schedule edits (close a day, extra hours) | via generic entity commands | R2 | A1 when it conflicts with live bookings, else A2 | the tool returns the list of affected bookings instead of acting |
| deposits, refunds, prices | — | R4 | A0 | never an agent action |

Design choices: (1) **two-phase hold → book** mirrors Cal.com reservations and the draft's visitor flow, and gives the approval card something concrete to show; (2) **idempotency key column, unique**, client-supplied, so a resumed agent run cannot double-book (Cal.com's derived key is a weaker, content-based variant); (3) conflicts are **tool results with `isError`** and the next free alternatives, not exceptions; (4) the public visitor path stays non-AI: the patient's SMS code *is* the human confirmation, and agents never get the visitor allowlist (founder decision Q4).

## 7. No-JS public booking UX

- GOV.UK: "Start by asking one question per page"; always include a Back link; "Do not break the browser back button"; for once-only actions show a sensible message instead of repeating. Source: <https://design-system.service.gov.uk/patterns/question-pages/>. Check-answers page "immediately before the confirmation screen", with Change links that return to the summary. Source: <https://design-system.service.gov.uk/patterns/check-answers/>. "The JavaScript layer is not fault-tolerant." Source: <https://www.gov.uk/service-manual/technology/using-progressive-enhancement>.
- Cal.com's `bookingUidToReschedule` and Acuity's `ignoreAppointmentIDs` show the reschedule pattern: compute slots as if the current booking were free. Sources: §1.1, §1.3.

**[Rec]** Keep the draft's GET steps with choices in the query string; add a **check-answers step** (service, provider, Jalali date/time, location mode, price text) before the name/mobile POST; make step 3 render one day of slots per page with prev/next-day links (bounded HTML); add a tracking-code + mobile **"manage my booking"** page later (cancel only, within the window) since it is all GET/POST.

---

## Recommended model for karb [Rec]

### Entities (module `appointments`)

- **`location`** (new, optional; one seeded row): name, address, timezone (default site tz). Cliniko's "business". Needed only for the multi-branch case, but adding the FK now is cheap; v1 UI hides it when there is one.
- **`service`**: name, description, `duration_min`, `buffer_before_min`, `buffer_after_min`, `start_step_min` (default = duration; Cal.com `slotInterval`), `min_notice_min` and `horizon_days` (override site defaults), `location_modes` (subset of `in_person | phone | online`), `confirmation` (`auto | staff_approval`), `cancel_window_hours`, `price_text`, `deposit` (reserved, off in v1), `questions` (lead-form field schema), `needs_provider` (bool, default true), active.
- **`provider`** (rename of `practitioner` in code; UI label per pack: پزشک / وکیل / تکنسین): display name, title, photo, active, `location`.
- **`provider_service`** (link): provider, service, optional `duration_override_min` (Dr A does a cleaning in 30, Dr B in 45). Replaces the `x-ref` array; a link table also carries the override.
- **`resource_pool`**: name (e.g. «یونیت دندانپزشکی», «OPG», «پیشخوان تحویل»), `location`.
- **`resource_unit`**: pool, label, active, optional weekly hours (else always open within location hours).
- **`service_requirement`**: service, pool, quantity (default 1). Zero rows = provider only. `needs_provider=false` + a pool = resource-only (repair drop-off).
- **`availability_rule`** (renames `schedule`): owner (provider **or** resource unit), weekday, start, end, valid_from/until. Multiple rows per weekday allowed.
- **`availability_override`** (replaces `exception`): owner (provider, unit, or whole location), Jalali-entered date range, kind `closed | open`, optional start/end (whole day if empty). "Extra slots" become an `open` range; "removed slots" become a `closed` range.
- **`booking`** (renames `appointment`): service, provider (nullable), location, `location_mode`, `start_at`, `end_at` (UTC), local date (indexed, for the day view), status, tracking code, `idempotency_key UNIQUE` (nullable), source (`web | staff | agent`), `hold_expires_at`, `answers` (personal; retention as draft), `rescheduled_from`.
- **`booking_resource`**: booking, resource unit (the concrete units assigned).
- **`occupancy`**: `calendar_id` (provider or unit, one id space), `cell_start` (UTC epoch minutes), booking, kind (`work | buffer`), `expires_at` (for holds); `UNIQUE(calendar_id, cell_start)`.
- **`booking_settings`**: as the draft, plus `grid_min = 5` (fixed in v1), default notice/horizon, hold minutes, `assignment` (`earliest | least_booked_today`).

Statuses: `held → booked → confirmed → attended | no_show`, plus `pending_approval` (when `confirmation = staff_approval`), `cancelled`, `expired`. `pending_approval` occupies cells like `booked`.

### Availability computation (pure, clock-injected)

`free_slots(service, provider?, location, from, to, now)`:
1. Candidate providers = active providers linked to the service at the location (or one if fixed); duration = override or service default.
2. Per provider per local date (Asia/Tehran): open intervals = rules for that weekday ∩ validity − `closed` overrides ∪ `open` overrides; also the location's closed days.
3. Subtract busy intervals = live bookings' `[start − before, end + after)` and unexpired holds (read from occupancy or bookings; same result).
4. Candidate starts on the service's `start_step` from the start of each open interval; keep t if `[t − before, t + dur + after)` lies inside one free interval.
5. For each requirement (pool, qty): count units whose own free time contains the same window; drop t if any pool is short.
6. Drop t < now + notice, t > today + horizon; apply per-mobile limits at hold time, not here.
7. "Any provider": merge candidates, order by time then by `assignment` strategy; pick the provider and units at hold time inside the transaction.

### Overlap guarantee in SQLite

`hold` (and staff `book`, `reschedule`) run in **one `BEGIN IMMEDIATE` transaction**: delete expired occupancy for the target cells → recompute availability for that one start (cheap) → insert booking, `booking_resource`, and occupancy cells for the provider and every assigned unit, including buffer cells → commit. A unique-index violation means a bug or a lost race in a future multi-process setup; it is mapped to the friendly "just taken" page. Capacity > 1 = more units in a pool, so the same index covers it.

### Per-industry configuration (pack seed data, no code)

| | Dental clinic | Law firm | Phone repair |
|---|---|---|---|
| Provider | dentists | lawyers | none for drop-off (`needs_provider=false`); technicians only if the shop books diagnostics |
| Services | many, 15–90 min, per-doctor overrides | consultation 30/60 min | drop-off 10 min, pickup 10 min |
| Buffers | after = 5–10 min (chair cleaning) | 0 | 0 |
| Resources | optional pools: units/chairs, OPG/CBCT | none (or a meeting room) | pool «پیشخوان» qty = parallel drop-offs |
| Location modes | in_person | in_person, phone, online (link text, Iranian service) | in_person |
| Confirmation | auto (SMS code) | staff_approval for first consultations | auto |
| Questions | «اولین مراجعه؟», chief complaint (short, no clinical notes) | case type, opposing party (conflict check) | device model, problem |
| Payment | none | deposit later (Zibal; R4 for agents) | none |
| Cancel window | 24 h | 24 h | 2 h |

### What changes versus the draft, and why

1. **Exceptions become ranges** (`open`/`closed`), not time lists: lists only work when every slot has one length (§1.2 Calendly/§1.1 Cal.com overrides are ranges).
2. **Per-practitioner cell length → site-wide 5-minute grid**, and occupancy keyed by `calendar_id`: a doctor with 15-min cells and a chair with 10-min cells cannot be intersected; a shared grid also fits buffers (§4).
3. **Service gains buffers, start step, notice/horizon overrides, location modes, confirmation mode, cancel window, questions** (§1, §5). The global `booking_settings` stay as defaults.
4. **`provider_service` link table** with duration override replaces the `x-ref` array (Cliniko/Jane link types to practitioners; per-provider length is common in dentistry **[inference]**). This also removes one of the two engine extensions the builder asked for (the `x-ref` array widget), or at least delays it.
5. **Resources move from non-goal to the model** (tables + engine step 5) even if the v1 UI ships only "no resources": adding them later would change the occupancy key and the slot engine signature. Whether v1 *uses* them is founder question 1.
6. **Booking stores UTC instants** (`start_at`/`end_at`) plus a local date, instead of local date + start time; overlap and SMS scheduling then never depend on tz arithmetic at read time.
7. **`idempotency_key` + `source = agent`** on bookings, and the tool table above, so the AI engine (D15/D16) can call staff commands safely after a crash/resume.
8. **`pending_approval` status** (law firms), occupying the slot.
9. Unchanged and confirmed by prior art: weekly template + dated overrides, hold with expiry (Cal.com reservations, 5 min default; ours 10), SMS-code confirmation as the human step, server-rendered GET steps, staff day view, reminders through the outbox.

## Open questions for the founder

1. **Shared chairs/devices:** in sample customer 4, sample customer 3 or sample customer 5, do two doctors ever compete for the same chair or device (OPG/CBCT, surgery room) at the same time? Yes → resources ship in v1 UI; no → model only, UI later.
2. **"Any doctor":** do patients of these clinics ever book "whichever doctor is free", or always a named doctor? Decides whether assignment strategies are built now.
3. **Law firms:** is a paid consultation paid *before* the slot is confirmed (Zibal at booking, hold extended to ~15 min) or settled at the office? Changes the hold flow and pulls payments into scope.
4. **Repair shops:** do they want booked drop-off times at all, or just "open hours + walk in"? Decides whether resource-only services are needed in the first repair pack.
5. **Patient self-cancel:** may a patient cancel from a link in the SMS (tracking code + mobile, within the window), or phone only? Adds one public page and a visitor-allowlisted command.

## Sources

- Cal.com Prisma schema: <https://github.com/calcom/cal.com/blob/main/packages/prisma/schema.prisma>
- Cal.com reserveSlot handler: <https://github.com/calcom/cal.com/blob/main/packages/trpc/server/routers/viewer/slots/reserveSlot.handler.ts>
- Cal.com booking idempotency extension: <https://github.com/calcom/cal.com/blob/main/packages/prisma/extensions/booking-idempotency-key.ts>
- Cal.com ensureAvailableUsers: <https://github.com/calcom/cal.com/blob/main/packages/features/bookings/lib/handleNewBooking/ensureAvailableUsers.ts>
- Cal.com API v2: <https://cal.com/docs/api-reference/v2/slots/get-available-time-slots-for-an-event-type> · <https://cal.com/docs/api-reference/v2/slots/reserve-a-slot> · <https://cal.com/docs/api-reference/v2/event-types/create-an-event-type> · <https://cal.com/docs/api-reference/v2/schedules/create-a-schedule> · <https://cal.com/docs/api-reference/v2/bookings/create-a-booking>
- Cal.com MCP: <https://cal.com/docs/mcp-server> · <https://cal.com/help/cal-ai/mcp-server>
- Calendly OpenAPI: <https://developer.calendly.com/openapi/calendly-api.yaml>
- Acuity: <https://developers.acuityscheduling.com/reference/get-availability-times> · <https://help.acuityscheduling.com/hc/articles/16676949567757> (403 to fetcher; via search extract)
- Cliniko: <https://docs.api.cliniko.com/openapi/appointment-type> · <https://docs.api.cliniko.com/openapi/available-time> · <https://docs.api.cliniko.com/openapi/practitioner-availability>
- Jane: <https://jane.app/guide/resource-booking>
- Odoo: <https://www.odoo.com/documentation/18.0/applications/productivity/appointments.html> · <https://github.com/odoo/odoo/blob/18.0/addons/resource/models/resource_calendar.py>
- Google Calendar freeBusy: <https://developers.google.com/workspace/calendar/api/v3/reference/freebusy/query>
- RFC 5545: <https://www.rfc-editor.org/rfc/rfc5545> · RFC 7953: <https://www.rfc-editor.org/rfc/rfc7953.html>
- rrule crate: <https://docs.rs/crate/rrule/latest> · <https://github.com/fmeringdal/rust-rrule>
- icu_calendar Persian: <https://docs.rs/icu_calendar/latest/icu_calendar/cal/struct.Persian.html>; crates.io API for `parsidate`, `jelal`, `jalali-calendar`, `chrono-persian` (<https://crates.io/api/v1/crates/{name}>, read 2026-12-12)
- IANA tzdb NEWS (2022b, Iran DST): <https://data.iana.org/time-zones/tzdb/NEWS>
- PostgreSQL range constraints: <https://www.postgresql.org/docs/current/rangetypes.html#RANGETYPES-CONSTRAINT>
- SQLite: <https://www.sqlite.org/isolation.html> · <https://www.sqlite.org/lang_transaction.html> · <https://www.sqlite.org/lang_createtrigger.html>
- MCP 2025-11-25: <https://modelcontextprotocol.io/specification/2025-11-25/server/tools> · <https://modelcontextprotocol.io/specification/2025-11-25/schema>
- Anthropic tool definitions: <https://platform.claude.com/docs/en/agents-and-tools/tool-use/define-tools>
- OpenAI function calling: <https://developers.openai.com/api/docs/guides/function-calling>
- GOV.UK: <https://design-system.service.gov.uk/patterns/question-pages/> · <https://design-system.service.gov.uk/patterns/check-answers/> · <https://www.gov.uk/service-manual/technology/using-progressive-enhancement>
- Internal: the aiautobiz v2 research on agent governance (§3.2–3.3) and on the AI engine gateway runtime (§1, §4.3), kept outside this repository
