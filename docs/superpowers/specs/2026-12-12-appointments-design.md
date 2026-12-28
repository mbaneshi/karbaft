# Appointments: configurable slot booking for every industry

**Status:** v2 draft for founder approval, 2026-12-12. v1 went through a builder check (§11). The founder then asked for a model that handles many doctors, many services and diverse time slots, is configurable, extensible and AI-native, and lets the **admin switch behaviours at runtime** instead of having them hard-coded. The model comes from `docs/research/2026-12-12-appointment-infrastructure.md` (primary sources: Cal.com, Calendly, Acuity, Cliniko, Jane, Odoo, RFC 5545, SQLite/Postgres docs, MCP).
**Box:** engine (`karb`), one shared capability (module `appointments`). Consumers: dental clinics first (sample customer 4, sample customer 3, sample customer 5), then law firms (sample customer 22, sample customer 45), then phone-repair shops.
**Prior art:** Sample customer 4's live booking (`~/clinic/clinic-next`), built by the founder; lessons in §9.

> **Changed since (2026-12-27):** v2 is approved (FD-42) and built (#211, module `appointments`).

## 1. Intent

A clinic site that only takes "call me back" requests is a step down from what sample customer 4 runs today. The founder wants **real slot booking like sample customer 4, with SMS confirmation**: a patient picks a service, a doctor (or "any doctor"), a day and a free time, enters name and mobile, confirms with an SMS code, and the slot is theirs.

The same capability must serve **many doctors, many services of different lengths, and diverse, changing hours**, and later **law firms** (consultations in person, by phone or online, paid before they are confirmed) and **repair shops** (drop-off times at a counter). It must be:
- **configurable**: each business sets it up, and changes how it behaves, from the dashboard at runtime;
- **extensible**: a new industry is seed data and switch defaults, not new code;
- **AI-native**: an admin will later book by talking to the backend, through the AI engine being designed for the whole business (aiautobiz v2 decisions D15/D16).

Owners are non-technical: setting hours must take minutes, every switch has a plain Persian label and a safe default, and the daily view must be obvious to a receptionist.

## 2. Goals, non-goals, anti-goals

**Goals (v1)**
- Visitors book a real, free slot without JavaScript, in Persian, with Jalali dates; "any doctor" offers the earliest free time across doctors.
- Every behaviour that differs between businesses is a **runtime switch** with layered defaults (§5.10), not code.
- Services differ per business: length, buffers, notice, horizon, location, confirmation mode, cancellation window, intake questions; a doctor can override a service's length.
- A booking is confirmed by an SMS code; unconfirmed holds expire.
- Weekly hours per doctor plus dated open/closed ranges; free times are computed.
- Staff day view; staff book, reschedule and change statuses.
- Patients cancel from a signed link in the SMS until the cancellation window.
- Confirmation and day-before reminder to the patient; owner alert on Bale and SMS.
- The database makes overlapping bookings impossible, whatever the lengths.
- The data model already includes resources (rooms, chairs, devices, counters) and paid-first bookings, so their screens can be added later without changing the core.

**Non-goals (v1: modelled, not shipped)**
- Screens for resources (founder: at these clinics each doctor has their own chair). Tables and engine step exist; clinic packs seed none.
- The payment step (law firms pay first): `pending_payment` and the Zibal hand-off are specified here and built in the law slice.
- Multi-branch screens (one `location` row, hidden).
- Patient accounts, medical records, clinical notes, uploads (H0 rule).
- Calendar sync with foreign services; group bookings beyond resource pools.

**Anti-goals**
- A booking page that needs JavaScript or loads anything from outside Iran.
- Personal data in logs, events, unredacted AI prompts, or the Bale group beyond the owner alert.
- Double bookings; "today" in UTC; an owner who must type every day's times to stay bookable.
- A switch whose effect the owner cannot see (every switch shows a one-line Persian explanation and is previewable on the booking page).
- The AI agent able to text a patient, move money or book without the admin's confirmation.

## 3. Constraints

- Iranian providers on the critical path (SMS: Kavenegar + a second gateway; payment: Zibal).
- No-JS public pages, ≤ 2 KiB decorative JS (FD-27); every step server-rendered.
- Module SDK boundary: modules declare entities, settings, commands and setup SQL; public routes and blocks are owned by the core (the lead-form precedent). Commands never call providers (K5).
- Kernel rule: two consumers to enter the kernel; appointments stays a module.
- Personal data: retention per entity, never in the event log (K6), redaction before AI.
- One SQLite database per business; one writer at a time (`BEGIN IMMEDIATE`).

## 4. Approaches considered

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| A | **Module + core public surface** (the lead-form pattern): module `appointments` owns entities, the availability engine and commands; the core owns the `booking` block, its public routes, SMS sending and the periodic job. | Some appointment-aware core code, but an existing, tested pattern; no kernel interface designed from one consumer. | **Chosen.** |
| B | A kernel seam for modules to register public routes and blocks. | Cleaner long-term; designed from one consumer, which the kernel rules forbid. | Later, when the product catalogue needs public pages (second consumer). |
| C | Slot lists entered by hand (sample customer 4's model). | Flexible, tedious, runs out. | Rejected; covered by dated `open` ranges. |
| D | Recurrence rules (RFC 5545 RRULE) for hours. | Powerful, but owners never need "every second Tuesday"; heavier engine and UI. | Rejected for v1 (research §3). |
| E | Interval storage with an application-only overlap check (Cal.com). | Simple; Cal.com's database only blocks exact duplicates (research §4). | Rejected: we keep a database guarantee (occupancy cells). |
| F | Industry behaviour in code (a clinic mode, a law mode). | Fast for one industry; every new industry or exception needs a release. | Rejected: behaviour is runtime switches with layered defaults (§5.10). |

## 5. Design

### 5.1 Concepts

- **Service**: what is booked (a cleaning, a consultation, a drop-off), with its rules.
- **Provider**: who serves it (a dentist, a lawyer, a technician); labelled per pack (پزشک / وکیل / تکنسین).
- **Resource**: what else it needs (a chair, a room, a device, a counter place), in pools of N units.
- **Calendar**: anything that can be busy (a provider or a resource unit); availability and overlap are computed per calendar.
- **Availability**: weekly rules plus dated open/closed ranges per calendar.
- **Booking**: a reserved interval for a service with a provider and/or units, moving through statuses.
- **Switch**: a named runtime option with a default at site level, overridable per service and, where it makes sense, per provider (§5.10).

### 5.2 Data (module `appointments`)

| Entity | Fields (main) | Notes |
|---|---|---|
| `location` | name, address, timezone | one seeded row in v1, hidden |
| `service` | name, description, `duration_min`, `start_step_min`, `price_rial` (when paid), `price_text`, `questions` (lead-form field schema), `needs_provider`, active, plus **optional overrides of the switches in §5.10** | an empty override inherits the site default |
| `provider` | display name, title, photo, location, active, **optional overrides** (§5.10) | |
| `provider_service` | provider, service, `duration_override_min` | who offers what; "Dr A does it in 30, Dr B in 45" |
| `resource_pool` | name, location | v1: none in clinic packs |
| `resource_unit` | pool, label, active | |
| `service_requirement` | service, pool, quantity | v1: none |
| `availability_rule` | calendar (provider or unit), weekday, start, end, valid from/until | several rows per weekday allowed |
| `availability_override` | calendar or whole location, Jalali-entered date range, kind (closed / open), optional start–end | a holiday, a day off, an extra evening |
| `booking` | service, provider (nullable), location, location mode, `start_at`/`end_at` (UTC), local date, status, tracking code, patient name, patient mobile, `answers`, source (web / staff / agent), `idempotency_key` (unique, nullable), `hold_expires_at`, `rescheduled_from`, payment reference, **the effective switch values copied at booking time** (so later changes never rewrite past bookings) | personal: name, mobile, answers |
| `booking_resource` | booking, unit | |
| `occupancy` | `calendar_id`, `cell_start` (UTC, 5-minute grid), booking, kind (work / buffer), `expires_at` | **UNIQUE(calendar_id, cell_start)** |
| `booking_settings` | the **site-level defaults** of every switch in §5.10 | settings group |

**Statuses:** `held` → `booked` → `confirmed` → `attended` | `no_show`; plus `pending_approval`, `pending_payment` (law slice), `cancelled`, `expired`. `held`, `pending_*`, `booked` and `confirmed` occupy their cells.

### 5.3 Availability engine (pure functions, clock-injected)

`free_slots(service, provider?, location, from, to, now)`:
1. Candidate providers: active providers linked to the service at the location (one when fixed); duration = the provider's override or the service's.
2. Resolve the effective switches for (site, service, provider) once (§5.10).
3. Per calendar and local date (site timezone): open intervals = weekday rules within validity − closed overrides ∪ open overrides − closed weekdays/location-closed days.
4. Subtract busy intervals: live bookings widened by their buffers, and unexpired holds.
5. Candidate starts on the start step; keep a start if `[start − before, start + duration + after)` lies inside one free interval.
6. For each requirement (pool, quantity): keep the start only if enough units are free for the same window.
7. Drop starts before `now + notice` and beyond the horizon.
8. "Any doctor": merge the candidates' starts, ordered by time, then by the assignment switch; provider and units are chosen at hold time, in the transaction.

Unit tests: Jalali month ends, Nowruz, midnight, buffers, overrides, mixed lengths, any-doctor, switch inheritance.

### 5.4 Overlap guarantee

`hold`, staff `book` and `reschedule` run in one `BEGIN IMMEDIATE` transaction: delete expired occupancy for the target cells → recompute availability for that single start → insert the booking, its units and its occupancy cells (work and buffer, for the provider and every unit) → commit. SQLite has one writer, so the re-check cannot race; the unique index is the guarantee against bugs. A violation shows the friendly "this time was just taken" page with the visitor's choices kept.

### 5.5 Visitor flow (core block `booking` + public routes, no JS)

1. **Service** (skipped when the block fixes one).
2. **Doctor**: those offering it, plus «فرقی نمی‌کند» when the switch allows.
3. **Day and time**: a Jalali week strip with free days, then that day's free times as buttons.
4. **Name, mobile, the service's questions** → POST `appointment.hold` (visitor-only permission, §12): re-check, insert `held` with expiry; the route then sends the SMS code (K5).
5. **Code** → POST `appointment.confirm`: correct → the status the switches give (`booked`, `pending_approval`, or `pending_payment` → Zibal → `booked`); tracking code shown; confirmation SMS and owner alert queued in the same transaction. Wrong code: up to 5 tries; expired hold: back to step 3 with choices kept. With SMS confirmation switched off, step 4 goes straight to step 5's result.
6. **Cancel link** in the confirmation SMS (when the switch allows): signed, single-booking; until the cancellation window it shows a cancel button (POST), freeing the cells; after it, the clinic's phone.

**Protection:** honeypot; generous per-address limits; per-phone code limits shared with end-user sign-in (hashed codes, separate purpose; a booking code never signs anyone in); site-wide hourly SMS cap; one live hold per mobile; per-mobile future-booking caps (switches). A challenge only if abuse appears.

### 5.6 Staff side (dashboard)

- **Setup** through generated forms: services, doctors, who offers what, weekly hours, open/closed ranges with a **Jalali date/range picker** (engine extension used by many forms). The pack seeds a working setup.
- **Switches page** «تنظیمات نوبت‌دهی»: every switch of §5.10 with its Persian label, one-line explanation and current source (site / service / doctor); per-service and per-doctor overrides on their own forms, shown as «پیش‌فرض سایت: …» when empty.
- **Day view** «نوبت‌ها»: Jalali date picker, one column per doctor, bookings with patient name and one button per allowed status change (`booked` → `confirmed` / `attended` / `no_show` / `cancelled`; `confirmed` → `attended` / `no_show` / `cancelled`; `attended` ↔ `no_show`; `pending_approval` → `booked` / `cancelled`).
- **Staff booking** (source `staff`, no code) and **reschedule** (checked like a new booking; the patient gets an SMS).
- Every action and every switch change is a permission-checked, event-logged command (no personal values in the log).

### 5.7 Messages

Through the outbox `sms` channel (PR #209), fixed Persian templates: confirmation (tracking code, cancel link), day-before reminder (once; same-evening catch-up), reschedule and cancellation notices, owner alert on Bale and SMS (`notify::owner`). The code SMS goes out directly from the route. One periodic server task `appointment.run_due` sends due reminders and expires stale holds; hold correctness never depends on it (§5.4). Which messages go out is a switch.

### 5.8 AI-native surface

Booking commands are written as tools the future AI engine (aiautobiz v2 D15/D16; governance research A0–A4, R0–R4) can call; they are never opened to visitors:

| Tool | Effect | Tier | Agent may |
|---|---|---|---|
| `appointments_find_slots` | read; opaque signed slot tokens | R0 | silently |
| `appointments_list` | read; personal data redacted | R0 | silently |
| `appointments_hold` | reserves cells for minutes | R1 | act and report |
| `appointments_book`, `_reschedule`, `_cancel` | texts the patient | R3 | only after the admin confirms in chat |
| `appointments_set_switch` | changes a runtime option | R3 | only after the admin confirms |
| deposits / refunds | money | R4 | never |

Every write takes an **idempotency key** (unique on `booking`) and a **slot token**, so a retried or resumed run never books twice and the model never retypes times. Source `agent` is recorded. The switches are also how the admin tells the agent "from now on, first consultations need my approval" in plain words: the agent proposes the switch change, the admin confirms.

### 5.9 Per-industry starting points (pack seed data, no code)

| | Dental clinic | Law firm | Phone repair |
|---|---|---|---|
| Provider | dentists | lawyers | none for drop-off (`needs_provider = false`) |
| Services | many, 15–90 min, per-doctor lengths | consultation 30/60 min | drop-off / pickup 10 min |
| Resources | none (each doctor has a chair) | none, or a meeting room | pool «پیشخوان», quantity = parallel drop-offs |
| Switch defaults | see §5.10 column "clinic" | see "law" | see "repair" |
| Questions | first visit?, short complaint (no clinical notes) | case type, opposing party (conflict check) | device model, problem |

### 5.10 Runtime switches (the admin layer)

Every behaviour that differs between businesses, or that an owner may want to change later, is a **switch**: built into the engine, tested, documented, and turned on, off or tuned at runtime from the dashboard (or by the agent with the admin's confirmation). No switch requires a release.

**Resolution:** effective value = provider override, else service override, else site default (`booking_settings`), else the engine default. The pack sets the site defaults for its industry. The effective values are copied onto each booking when it is made, so changing a switch never changes past bookings.

| Switch | Values | Level | Engine default | Clinic | Law | Repair |
|---|---|---|---|---|---|---|
| Online booking open | on / off | site, service, provider | on | on | on | on |
| SMS code required | on / off | site, service | on | on | on | on |
| Confirmation | auto / staff approval | site, service | auto | auto | approval (first consult) | auto |
| Payment | none / before confirmation | service | none | none | before | none |
| "Any doctor" offered | on / off | site, service | on | on | off | — |
| Assignment for "any" | earliest / least booked today | site | earliest | earliest | — | — |
| Location modes | in person / phone / online | service | in person | in person | all three | in person |
| Buffer before / after | minutes | service, provider | 0 / 0 | 0 / 10 | 0 / 0 | 0 / 0 |
| Start step | minutes | service | = duration | 15 | 30 | 10 |
| Minimum notice | minutes | site, service | 120 | 120 | 1440 | 60 |
| Booking horizon | days | site, service | 30 | 30 | 30 | 14 |
| Hold time | minutes | site | 10 | 10 | 15 | 10 |
| Closed weekdays | set of weekdays | site, provider | Friday | Friday | Friday | Friday |
| Patient self-cancel | on / off | site, service | on | on | on | on |
| Cancellation window | hours | site, service | 24 | 24 | 24 | 2 |
| Reminder | on / off, hour | site | on, 18:00 | on, 18:00 | on, 18:00 | off |
| Owner alert | Bale / SMS / both / none | site | both | both | both | Bale |
| Future bookings per mobile | number (with / without SMS code) | site | 3 / 1 | 3 / 1 | 2 / 1 | 3 / 1 |

New switches are added the same way: a field in `booking_settings` with an engine default, an optional override column where it makes sense, a Persian label and explanation, and tests for each value. A switch is added only when a real business needs the variation (two-consumer rule in spirit); the list grows from use, not speculation.

## 6. Decided, and by whom

- Real slot booking like sample customer 4, SMS confirmation; one shared capability — **founder**.
- Visitor-only permission for `hold`/`confirm`; the agent books later through the AI engine with admin confirmation — **founder** (§12).
- Sample customer 4 starts empty on a cut-over date — **founder**.
- Each clinic doctor has their own chair: no resource screens in v1 — **founder**.
- "Any doctor" offered — **founder**.
- Law consultations paid before confirmation — **founder**.
- Patients cancel from an SMS link until the cancellation window — **founder**.
- Behaviour as runtime switches with layered defaults, chosen by the admin — **founder** (§5.10).
- The model in §5 (calendars, 5-minute grid, buffers, ranges, link table, UTC instants, idempotency, switch resolution) — Claude, from the research.

## 7. Dependencies and slices

1. PR #209 merged (outbox `sms` channel, owner fan-out).
2. SMS provider keys on the target site (founder).
3. Slices: (1) entities, switch resolution and availability engine with tests → (2) visitor flow, booking direct (no SMS) → (3) SMS hold/confirm, visitor permission, limits → (4) staff day view, switches page, staff booking, reschedule → (5) messages, reminders, cancel link → (6) clinic seed in the three ported clinic packs. Later: (7) law slice (`pending_payment` + Zibal, staff approval, location modes), (8) repair slice (resource-pool screens), (9) AI tools when the AI engine lands.

## 8. Testing

- Availability engine: unit tests with an injected clock (Jalali boundaries, buffers, overrides, mixed lengths, any-doctor, notice/horizon).
- Switches: each value of each switch has a test; inheritance (provider > service > site > engine) and snapshot-on-booking are tested.
- Overlap: concurrent holds for overlapping windows → exactly one wins; buffers block neighbours.
- Visitor flow through the public routes (no-JS HTML): expiry, wrong codes, limits, honeypot, cancel link before/after the window.
- Privacy: no name, mobile or answers in the event log or logs (K6 tests extended).
- Pack: the clinic seed applies and the booking page passes the FD-27 conformance matrix.

## 9. Lessons carried over from sample customer 4

"Today" in the site timezone; Persian digits in mobiles; two SMS gateways with failover and visible failures; bounded queries (no silent 100-row cut); a retention rule for patient data; every booking field validated and the slot re-checked server-side (sample customer 4 `clinic-next#229`).

## 10. Claude's calls (founder may overrule)

- 10-minute hold (Cal.com defaults to 5); the other switch defaults in §5.10.
- Retention: bookings erased 2 years after the visit.
- No bot challenge in v1.
- Tracking code `<letter>-<Jalali year>-<5 digits>`.
- Jalali conversion: karb's own `to_jalali`, checked in CI against `icu_calendar`'s Persian calendar.
- A minimal generic `packs/clinic` only if the second clinic would otherwise copy the first; the layered pack design is its own project.

**Left to the builder:** column and index names, the week strip's markup, SMS wording (fixed Persian templates), the day view's phone layout, the switches page layout, and the split of helpers between module and server within §3.

## 11. Builder check on v1 (2026-12-12): how each point is answered in v2

1. Different lengths vs overlap → occupancy cells on a site-wide 5-minute grid keyed by calendar (§5.2, §5.4).
2. Patient SMS → sent by core/server code; no new SDK surface (§5.5, §5.7).
3. Timed jobs → one server task; hold correctness independent of it (§5.4, §5.7).
4. Visitor commands → founder decision (§12).
5. Clinic pack → seed added to the three ported clinic packs (§7 slice 6, §10).
6. Sample customer 4 data → founder: start empty.
7. Bookings per mobile → a switch (§5.10).
8. Code machinery → shared limiters and hashed codes, separate purpose (§5.5).
9. Multi-references and Jalali dates → `provider_service` link table (no array widget needed); Jalali date picker added (§5.6).

## 12. Founder decision: visitors and the AI agent

Two narrow commands, `appointment.hold` and `appointment.confirm`, may be run by the anonymous `visitor` actor through a new, explicit **visitor allowlist**; they are not `Auto`, so the owner's AI agent cannot run them. The H0 safety test F1 is extended, not loosened: visitors still run only what is listed for visitors. **Why (founder):** patients must book on their own, and later an admin will book by talking to the backend for patients who phone in; that path belongs to the AI engine with its governance (§5.8), never to anonymous visitors.
