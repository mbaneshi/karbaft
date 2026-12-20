# Booking for the ported clinic: what exists, what is missing, the plan

Status: **draft for the founder**, 2026-12-20. Docs only. Author: the `port` session. Companion to `2026-12-20-roles-staff-and-accounts-design.md` (roles, staff and end-user accounts).

## 1. The finding that shapes this document

The port epic expected "booking with provider availability" to be a large missing capability. **It is not.** The `appointments` module (about 4,350 lines, designed in `2026-12-12-appointments-design.md` with Taban's own booking as prior art, then built) already covers the core of what the clinic does today. The remaining work is a handful of **small gaps and one data-migration question**, plus the staff/doctor/patient access that the roles design covers. No new booking design is needed; this document lists the gaps so each can be a small PR.

## 2. The clinic's booking needs, checked against the code

Needs come from the Taban hub's checklist (`karbaft-port-site-checklist-2026-12-20.md`, section 2) and roles document. "Verified" means read in `dev` on 2026-12-20; nothing was run against Taban's data.

| Clinic need | Today in Karbaft | Status |
|---|---|---|
| Wizard: service, doctor (or "any doctor"), day, time | `booking` page block, server-rendered steps, "any provider" offers the earliest free time across providers | **exists** |
| Doctor availability by date, weekly hours, days off | `availability_rule` (weekday ranges, several per day) and `availability_override` (closed or extra-open dated ranges, entered in Jalali) per provider or whole location | **exists** |
| Jalali calendar | Jalali dates throughout (`kernel jalali`), local timezone per location | **exists** |
| No double booking, ever | `occupancy` table with a UNIQUE (calendar, 5-minute cell) guarantee | **exists** |
| A cancelled booking frees its slot | release path (`cancel.rs`, `release.rs`) deletes the occupancy cells | **exists** (verify in a clinic-shaped test) |
| SMS confirmation code | `sms_code` switch, code page, holds expire | **exists** |
| What if the SMS phone is offline | `sms_code` off plus `confirmation = staff_approval`: the booking waits as `pending_approval` for reception, no code needed | **exists** (an operating mode, to document for the clinic) |
| Reminder the day before; owner alert on a new booking | `appointment.run_due` reminder; owner alert on Bale and SMS | **exists** |
| Patient cancels from a link | signed link in the SMS until the cancellation window | **exists** |
| Bot protection | honeypot, per-IP limiter, per-phone limit shared with sign-in, wrong-code limit (the original also used proof of work) | **exists, different** (no proof of work; the SMS code is the stronger gate) |
| Reception: day list, book for a caller, move, change status | receptionist commands in `staff.rs`; dashboard route `appointments` | **exists** (screen parity to be checked in a browser) |
| Confirmation page with a tracking code | `/b/<page>/<block>/done/<booking>` shows tracking code, status, service, day, time | **exists, thinner** (see G1) |
| Printable **ticket** per booking (clinic name, address, phone, patient name, Jalali date and time, doctor) at `/booking/ticket/<ref>` | none; the done page has no provider, clinic contact or print layout | **gap G1** |
| Alert the owner when **open slots run short** (Bale) | none; `run_due` only expires holds and sends reminders | **gap G2** |
| Official **holidays** closed automatically | a closed range must be entered by hand per day | **gap G3** |
| Doctor sees only their own bookings; reception sees all | no per-provider scoping; no link from a staff user to a provider | **roles design, stages 1 and 2** |
| Patient account: "my bookings" | bookings are not linked to an end user | **roles design, stage 3** |
| Staff list, roles, activation | no screen | **roles design, stage 1** |
| Move the clinic's **configuration** (doctors, services, hours) | no import; entered in the dashboard or seeded by a pack | **question Q1** |
| Move the clinic's **booking history** | no | **question Q2** |
| Look and feel of the wizard (Jalali date picker, step flow) | no-JavaScript, buttons per step (a project rule: at most 2 KiB of decorative JS) | **question Q3** |

## 3. The gaps, each a small PR

### G1. Booking ticket (module + server, no kernel)
A page per booking, reachable by the tracking code that the patient already receives, with the clinic name, address and phone, the service, the provider, the Jalali day and time, the status and a print layout (`@media print`: one page, no chrome). Patient name and phone are **personal data (K6)**: the ticket shows the **first name only** (or none) by default, never the phone; a per-site switch can show the full name for the printed copy that reception hands over, behind staff sign-in only. The tracking code is already a bearer secret, so the public page stays free of anything else personal. Size S. Tests: the page for a valid code, a wrong code (404 the same as unknown), no phone anywhere in the HTML, print stylesheet present.

### G2. "Open slots are running short" alert (module job + existing owner alert)
`appointment.run_due` gains a check: per provider (or the whole location), count free slots over the next N days (default 7); when the count drops below a threshold (default 6), send **one** owner alert per day through the existing owner-alert path (Bale first, SMS fallback), saying who and how many. A switch per site (default off), threshold and horizon in `booking_settings`. Size S to M. Tests: alert fires once at the threshold, not again that day, not when switched off, not for an inactive provider.

### G3. Official holidays as data (pack, no code)
A list of closed dates for a year (Iranian official holidays, entered as Jalali dates) shipped as `availability_override` rows by the pack or imported from a file with a dry run (reuses the planned CSV importer pattern from redirects). The list itself comes from the operator or a published official calendar, **not scraped by us**; rows are editable in the dashboard afterwards. Size S. Open question: who maintains next year's list (Q4).

## 4. Where the clinic's wishes meet the project's rules

- **No JavaScript and nothing foreign at runtime** (project rule FD-27): the original wizard's JavaScript date picker is not reproduced; Karbaft's server-rendered steps are the form. If the operator insists on a calendar-grid picker, it is a small progressive-enhancement script under the 2 KiB budget, decided later (Q3).
- **Personal data:** a booking holds name and mobile; nothing personal enters events, logs or the ticket's public HTML beyond the first name (K6, retention per entity).
- **Production data:** the hub cannot read Taban's production Directus, and this session never touches it. Any import is of files the operator exports and approves.

## 5. Order of work

1. G1 ticket, G2 alert, G3 holidays: three independent small PRs; none needs the kernel.
2. Roles design stages 1 to 3 (staff screen, doctor scoping, patient "my bookings").
3. The clinic's native pack (pages, services, providers and hours from Q1), built last, because its doctor scoping and ticket depend on 1 and 2. It stays a private preview, with no public URL and no DNS, until the operator settles patient-face consent.

## 6. Questions (short options and a default)

- **Q1. The clinic's doctors, services and weekly hours.** (a) The operator exports them from Taban's admin as a file and I turn it into a pack seed (default). (b) The operator re-enters them in the Karbaft dashboard. (c) Read them from production Directus (**not allowed**).
- **Q2. Old bookings.** (a) Leave history in the old system, read-only, until it is retired, and start Karbaft with future bookings only (default). (b) Import past bookings from an operator export; personal data, retention and consent rules apply and need the operator's explicit go.
- **Q3. Wizard look.** (a) Server-rendered steps with Jalali date buttons, styled to the clinic's colours (default). (b) Add a small calendar-grid enhancement later.
- **Q4. Holidays.** Who supplies and refreshes the yearly list: the operator (default) or a Karbaft-maintained file in the pack.
- **Q5. Ticket privacy.** First name only on the public ticket (default) or full name.

## 7. Out of scope here

Payment before booking (modelled, not needed by the clinic), resource pools and chairs (modelled, none seeded), multi-branch, calendar sync, patient medical records.
