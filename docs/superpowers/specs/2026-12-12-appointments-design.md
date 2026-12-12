# Appointments: real slot booking with SMS confirmation

**Status:** draft for founder approval, 2026-12-12 (builder check done; founder answered Q4 and Q6).
**Box:** engine (`karb`), a shared capability; first consumer the clinic pack.
**Prior art:** Taban's booking on `taban-dentalclinic.ir` (`~/taban/clinic-next`, spec `docs/superpowers/specs/2026-08-20-booking-feature-design.md` there), built by the founder; its lessons are listed in §9.

## 1. Intent

Karbaft's first real customers are three dental clinics (Taban, Dr Yousefi, Implant Rescue), then two law firms and two phone-repair shops. A clinic site that only takes "call me back" requests is a step down from what Taban runs today. The founder wants **real slot booking like Taban, with SMS confirmation**: a patient picks a service, a practitioner, a day and a free time, enters name and mobile, confirms with a code sent by SMS, and the slot is theirs.

The same feature serves a lawyer's consultation slots and a repair shop's drop-off times, so it is built as **one shared capability** used by several industry packs, not a clinic-only feature.

The owners are non-technical. Setting hours must take minutes, and the daily view must be obvious to a receptionist.

## 2. Goals, non-goals, anti-goals

**Goals (v1)**
- Visitors book a real, free slot without JavaScript (works on any phone browser in Iran), in Persian, with Jalali dates.
- A booking is confirmed by an SMS code to the visitor's mobile; unconfirmed holds expire.
- Owners set each practitioner's weekly hours once; slots are generated. Single days can be closed, and single slots added or removed.
- Staff see a day view and move a booking through its statuses.
- The owner is told of each confirmed booking on Bale and SMS (the existing owner-alert fan-out); the patient gets a confirmation SMS and a reminder the day before.
- One slot holds one booking, guaranteed by the database.
- Works in both deploy targets (cloud and on-prem) from the same binary.

**Non-goals (v1)**
- Payment or deposits at booking (plans + Zibal exist; a deposit is a later extension).
- Patient accounts, medical records, clinical notes, file uploads (no clinical data before a dedicated design; H0 rule).
- Multi-location clinics, rooms or equipment as resources, group bookings (capacity > 1).
- Rescheduling by the patient online (they call; staff reschedule in the dashboard).
- Calendar sync (Google, etc.), and any foreign service.

**Anti-goals (would be failure even if it works)**
- A booking page that needs JavaScript to work, or loads anything from outside Iran.
- Personal data (name, mobile) in logs, events, AI prompts or Bale group text beyond what the owner already receives for leads.
- Double-booked slots, or "today" computed in UTC (Taban's real bug).
- An owner who must type every day's times by hand to stay bookable (Taban needed an alert for exactly this).

## 3. Constraints (from the project)

- **Iranian providers only** on the critical path: SMS through the existing `sms` capability (Kavenegar + a second gateway, failover).
- **No-JS public pages**, ≤ 2 KiB decorative JS per page (FD-27). Every step is a server-rendered page; forms POST and redirect.
- **Module SDK boundary:** a module imports only `karb_core::sdk`. Modules declare entities, settings, commands and setup SQL; they **cannot** register public routes or blocks today. The lead form is the precedent: the core owns the `form` block and `POST /f/{slug}/{block}`, and runs the module's `<type>.intake` as the anonymous `visitor` actor.
- **Kernel rule:** two consumers to enter the kernel. Appointments has one consumer now (clinics), with lawyers and repair shops next.
- **Personal data:** retention per entity, never in the event log (K6), redaction before any AI call.
- Times are stored in the site's `timezone` (config, default `Asia/Tehran`); "today" is always the site's local date.

## 4. Approaches considered

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| A | **Module + core public surface (the lead-form pattern).** A new module crate `appointments` owns entities, the slot engine and commands. The core owns one new block type `booking` and its public routes, which call the module's commands as `visitor`. | Touches core/server like the lead form did, but follows an existing, tested pattern; no new kernel seam with one consumer. | **Chosen.** |
| B | A new kernel seam letting any module register public routes and blocks. | Cleaner for the long run, but a kernel interface designed from one consumer, which the kernel rules forbid. | Rejected for now; revisit when the second module (e.g. the product catalogue) needs public pages: that is the moment to extract the seam from two real consumers. |
| C | Hand-entered slots only (Taban's model). | Flexible, but tedious and easy to let run out. | Folded into A as per-day edits on top of a weekly template (founder choice: "real slot booking like Taban"; template is Claude's call, see §10). |

## 5. Design

### 5.1 Data (module `appointments`, tables `appointments_<type>`)

All are entities in the module SDK, so they get validated stores, generated commands, dashboard forms and event logging for free.

- **`service`**: name, optional description, duration in minutes, optional price text (shown only), active.
- **`practitioner`**: display name, title (e.g. «متخصص پریودنتولوژی»), optional photo, the services they offer (list of `x-ref` to `service`), active. Generic name: a doctor, a lawyer, a technician.
- **`schedule`**: one row per practitioner per weekday: weekday, one or more time ranges (e.g. 09:00–13:00 and 17:00–21:00), slot length in minutes (default: the service's duration, overridable), valid from/until (optional).
- **`exception`**: a practitioner (or all), a Jalali-entered date or date range, and either **closed** or **extra slots** (a list of times) or **removed slots** (a list of times). This is how a holiday, a day off or one extra evening is expressed.
- **`appointment`**: service, practitioner, local date, start time, end time, patient name, patient mobile (`x-type: phone`), status, tracking code, created/confirmed/status-changed times, reminder-sent time, source (`web` | `staff`). **Personal:** name and mobile are never audit values. **Retention:** declared per entity (see §10).
- **`booking_settings`** (settings group): how far ahead bookings open (default 30 days), minimum lead time (default 2 hours), hold time for an unconfirmed booking (default 10 minutes), reminder on/off and send hour (default 18:00 the day before), whether SMS confirmation is required (default on), the closed weekday(s) (default Friday).

A partial **unique index** (`setup` SQL) on `(practitioner, date, start)` where status is not `cancelled`/`expired` makes double booking impossible; the second concurrent attempt gets a friendly "this time was just taken".

### 5.2 Slot engine (pure functions in the module)

`free_slots(practitioner, service, from_date, to_date, now)`:
1. For each local date in range: skip past dates, dates beyond the booking horizon and closed weekdays.
2. Take the weekday's schedule ranges; cut them into slots of the slot length; apply the day's exceptions (closed → none; removed → drop; extra → add).
3. Drop slots starting before `now + lead time` (site-local time).
4. Drop slots overlapping a live appointment (`held`, `booked`, `confirmed`, `attended`, `no_show`).

Pure, clock-injected (`Ctx`), and exhaustively unit-tested on dates around Nowruz, DST-free Tehran time, month ends in Jalali, and midnight.

### 5.3 Visitor flow (core block `booking` + public routes)

A page block `booking` (props: title, optional fixed service or practitioner, button labels) renders step 1. Each step is a GET page with the choices so far in the query string; nothing is stored until step 4.

1. **Service** (skipped when the pack fixes one or only one exists).
2. **Practitioner**: those offering the service; «فرقی نمی‌کند» (any) picks the earliest free slot across them.
3. **Day and time**: a Jalali week strip (this week, next week links) with free days enabled; then the day's free times as buttons.
4. **Name and mobile** → POST. The server runs `appointment.hold` as `visitor`: re-checks the slot is free, inserts the appointment as **`held`** with an expiry, and sends the SMS code. Shows the code form.
5. **Code** → POST `appointment.confirm`: correct code → **`booked`**, tracking code shown with the summary («کد پیگیری: ن-۱۴۰۵-۰۰۰۴۲»), a confirmation SMS and the owner alert go out (outbox, same transaction). Wrong code: up to 5 tries. Expired hold: the slot is released and the visitor starts again at step 3 with their choices kept.

With SMS confirmation turned off (setting), step 4 books directly.

**Protection** (reusing what the lead form and end-user sign-in already have): honeypot field, per-address limits (generous; many Iranian phones share an address), per-phone limits on codes (one per minute, a few per hour), a site-wide hourly SMS cap, codes stored hashed, and at most one live hold per phone. No proof-of-work in v1 (it needs JavaScript); see §10.

### 5.4 Staff side (dashboard)

- **Setup forms** come from the entities (services, practitioners, weekly hours, exceptions) through the existing generated forms; the pack seeds a sensible template.
- **Day view** (new dashboard page «نوبت‌ها»): a date picker (Jalali), one column per practitioner, each slot showing free / booked / confirmed, the patient's name, and one button per allowed status change:
  - `booked` → `confirmed` (staff called and confirmed), `attended`, `no_show`, `cancelled`;
  - `confirmed` → `attended`, `no_show`, `cancelled`;
  - `attended` ↔ `no_show` (correcting a mistake); `cancelled` is final.
- **Staff booking:** a receptionist books by phone from the day view (source `staff`, no SMS code; the confirmation SMS is still sent).
- **Reschedule:** staff move a booking to another free slot (one command, checked like a new booking); the patient gets an SMS with the new time.
- Every action is a command, so it is permission-checked and event-logged without personal values.

### 5.5 Messages

All through the outbox (retry, backoff, failure visible in the dashboard), fixed Persian templates with the site name, no free text from visitors:
- **Code** (immediate, not through the outbox, like sign-in codes).
- **Confirmation** to the patient: service, practitioner, Jalali date and time, tracking code, the site's phone.
- **Reminder** the day before at the configured hour, sent once (`reminder_sent_at`); a missed hour is caught up the same evening, never the next day.
- **Owner alert** on Bale and SMS through `notify::owner` (PR #209), with name, mobile, service, practitioner and time.
- **Cancellation/reschedule** notice to the patient when staff change it.

If no SMS provider is configured, booking still works with confirmation turned off, and the dashboard says so on the settings page.

### 5.6 Pack integration

- The **clinic pack** seeds: services (from the clinic's list), practitioners, a weekly template matching the clinic's published hours, and a `booking` block on the `booking` page; existing "درخواست نوبت" buttons point to it.
- The lawyer and repair packs later reuse the same module with their own seed (consultation types, lawyers; repair types, technicians).

## 6. What is decided, and by whom

- Real slot booking like Taban, with SMS confirmation: **founder**, 2026-12-12.
- Built as a shared capability, not clinic-only: **founder**, 2026-12-12 (accepted the proposal).
- Weekly template + per-day edits: Claude's call (§10), within the founder's "like Taban".
- Approach A (module + core public surface): Claude's call, from the kernel rules.

## 7. Dependencies and order

1. PR #209 merged (the `sms` outbox channel and owner fan-out).
2. A build with the leads module and SMS provider keys on the target site (preview sites run v0.14.0-f.leads; SMS keys are the founder's to enter).
3. Then this module, in slices: entities + slot engine (tests) → visitor flow without SMS → SMS hold/confirm → staff day view → reminders → clinic pack seed.

## 8. Testing

- Slot engine: unit tests with an injected clock (Jalali boundaries, lead time, exceptions, overlaps).
- Concurrency: two holds for one slot at once → exactly one succeeds.
- Visitor flow: server tests through the public routes (no-JS HTML), including expiry, wrong codes, limits, honeypot.
- Privacy: event log and logs carry no name or mobile (the existing K6 tests extended).
- Pack: the clinic pack applies with the module and renders the booking page in all brands × modes × widths (FD-27 conformance).

## 9. Lessons carried over from Taban

- "Today" in the site's timezone, never UTC.
- Persian digits accepted in mobiles (the engine's phone type already normalises).
- The SMS route is a single point of failure: two gateways with failover, failures visible, and booking still possible with confirmation off.
- No unbounded reads (Directus's 100-row default once hid availability): queries are bounded by the horizon.
- Patient data needs a retention rule (Taban had none).
- A booking endpoint must not accept a booking with missing service/practitioner/date/time (Taban `clinic-next#229`): the command validates every field and re-checks the slot.

## 10. Claude's calls (to check), and what is left to the builder

**Calls made in this design (founder may overrule):**
- Weekly template generates slots; single-day exceptions add/remove/close.
- SMS confirmation **required by default** with a 10-minute hold; a setting turns it off.
- Retention of appointments: **2 years after the visit date** (like leads' 730 days), then erased.
- No proof-of-work in v1 (keeps pages script-free); honeypot + limits instead. Revisit if bots appear.
- Tracking code format `<letter>-<Jalali year>-<5 digits>`.

**Left to the builder:** exact table columns and index names, the Jalali week-strip markup, template wording of SMS texts (Persian, fixed), how the day view lays out on phones, and the split of commands between the module and the server routes, within the boundary in §3.

## 11. Builder check (2026-12-12): resolutions

An independent builder read this design against the code and raised nine questions. Seven are settled here as Claude's calls; two went to the founder (§12).

1. **Different service lengths and overlap (call).** Each practitioner has one **cell length** (default 15 minutes; set on the practitioner). A booking occupies `ceil(service duration / cell)` consecutive cells. Occupancy lives in a separate table `appointments_occupancy(practitioner, date, cell_start, appointment_id)` with a **unique index on (practitioner, date, cell_start)**, written in the same transaction as the appointment. So the database guarantees no overlap whatever the service lengths. The slot engine offers a start only when all its cells are free and inside one schedule range. This replaces the `(practitioner, date, start)` index in §5.1.
2. **Patient SMS (call): server code, not the SDK.** Following Approach A, everything that sends to a patient lives in core/server code that knows appointments (like `/u/sign-in`): the code SMS is sent by the server route after `appointment.hold` commits (invariant K5: commands never call providers). Confirmation, reminder and reschedule SMS are enqueued on the outbox `sms` channel (PR #209) by server-side helpers that call the module's commands for the data. No new SDK surface with one consumer.
3. **Timed jobs (call).** The server runs one periodic task `appointment.run_due` as the system actor (hard-wired next to the retention sweep and the wallet hold expiry). It sends due reminders and marks stale holds `expired`. **Correctness does not depend on it:** occupancy rows of a hold carry the hold's expiry, and `appointment.hold` deletes expired occupancy for the requested cells before inserting, in the same transaction.
5. **The clinic pack (call).** In scope: a `booking` block and a booking page added to the three clinic packs already ported (Taban, Yousefi, Implant Rescue; private per-clinic packs), seeded with each clinic's services, doctors and published hours from their sites. The layered industry-pack design (capability → industry pack → customer overlay) is a separate project; this plan adds a minimal generic `packs/clinic` only if the second clinic would otherwise copy the first.
7. **Bookings per mobile (call).** At most **one live hold** per mobile, and at most **3 future bookings** per mobile while SMS confirmation is on (a parent with children); **1** while it is off. Both are settings. Staff bookings are not capped.
8. **Code machinery (call).** Reuse the end-user code store and limiters (hashed codes, per-phone and per-address limits, one code per minute), with a separate `purpose` so a booking code can never sign anyone in. Booking codes count against the same site-wide hourly SMS cap. Booking does **not** require `[end_users]` to be enabled; it requires an SMS provider. A confirmed booking does **not** sign the visitor in.
9. **Multiple references and Jalali dates in the dashboard (call).** Extend the engine: an `x-ref` **array** field (validated, with a multi-select picker) and a **Jalali date / date-range widget**. Both are needed again soon (a lawyer's practice areas, a product's categories; any date the owner types), so this is not a one-consumer surface. Until they land, the first slice may seed practitioners' services from the pack.

## 12. Founder decisions on the open questions (2026-12-12)

- **Q4 → a visitor-only permission.** Two narrow commands, `appointment.hold` and `appointment.confirm`, may be run by the anonymous `visitor` actor through a new, explicit visitor allowlist; they stay non-`Auto`, so the owner's AI agent cannot book or confirm on its own. The H0 safety test F1 is extended, not loosened: visitors still run only what is explicitly listed for visitors. Abuse protection in v1 is the SMS code plus the limits in §5.3 and §11.7; a challenge (e.g. proof-of-work, or a no-JS puzzle) is added later only if abuse appears.
  - **Why (founder):** patients must be able to book on their own, and later an **admin will book by talking to the backend** for patients who phone in. That conversational path belongs to the AI engine being designed for the whole business (aiautobiz v2 decisions D15/D16, `~/aiautobiz.irv2/docs/superpowers/specs/2026-12-12-aiautobiz-v2.md`; governance research `~/aiautobiz.irv2/docs/research/2026-12-12-agent-governance.md`: agency levels A0–A4, risk tiers R0–R4, approval in chat). Booking commands are therefore written so that engine can call them later as a governed tool (staff booking `appointment.book_by_staff` is a normal permissioned command with a declared risk tier), without ever opening them to anonymous visitors.
- **Q6 → start empty.** Taban moves on a cut-over date with no imported appointments; staff re-enter the few future bookings by hand. No patient data crosses systems.
