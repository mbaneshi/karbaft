# Roles, staff and end-user accounts: design (port gap, epic #421)

Status: **draft for the founder**, 2026-12-20. Docs only; nothing here is built. Author: the `port` session.

> **Changed since (2026-12-27):** a first part is in `dev`: colleagues (`crates/core/src/staff.rs`, the dashboard's `/colleagues` screen, carried by #1374). The code is the fact for what exists; the rest of this draft is not built.

## 1. Why

The native rebuild of a dental clinic site (sample customer 4, a clinic, one of the ported sites) needs people other than the owner to sign in: a receptionist who handles the day's bookings, a doctor who sees only their own patients, an admin who manages the staff, and patients who see their own bookings. The founder ruled on 2026-12-20 that Karbaft serves any industry, so this is built as **general abstractions** (roles, staff, accounts, per-record scoping), never as code for sample customer 4. The earlier "patient accounts and the staff dashboard are not ported" ruling is superseded.

The same abstractions serve a lawyer's client portal (capability C8 in the capability-layer spec), a salon's stylists, a school's teachers.

## 2. What exists today (read from `dev`, 2026-12-20)

| Part | State | Where |
|---|---|---|
| Permissions | a string `<entity type>:<action>`, with wildcards (`*:*`, `page:*`). Deny by default. | `core/auth.rs` (`Actor::can`), `core/policy.rs` |
| Roles | rows in `roles (name, perms JSON)`, joined to users by `user_roles`. **Only `admin` (`*:*`) is seeded.** A user's permissions are the union of its roles, read on every request. | migration 0001, `auth.rs` |
| Creating a role | **no command, API or screen.** Roles are only inserted by the kernel's seed and by tests. | `auth.rs` (`insert_user` reads, never writes roles) |
| Staff accounts | `users` rows (human or agent). Made by the CLI (`karb user add --role`) or a one-time setup link (#201). **No dashboard page lists or edits users.** | `auth.rs`, CLI |
| Phone sign-in for staff | merged (#192): one verified phone per user, 5-digit code, an unknown number gets no code and fails like a wrong one, every step audited with the last 3 digits only. | `core/phone_signin.rs` |
| Deactivating a user | **missing.** No `active` column; the only way out is deleting the user (sessions cascade). | migration 0001 |
| End users (visitors with accounts) | merged (#91): phone-code sign-in, a separate table and cookie so an end-user token can never resolve to staff permissions; `end_user.id` is an opaque subject other capabilities key rows by; erased after 365 inactive days. | `core/end_user.rs` |
| Per-record read scope | **missing.** A read permission is per entity type: holding `appointment:read` means every appointment. | `core/entity` |
| Booking | the `appointments` module has providers, services, schedules, a receptionist's commands (book for a caller, move, change status, read one day) and the visitor flow. **A booking is not linked to an end user, and a provider is not linked to a staff user.** | `modules/appointments` |
| Audit | every command writes an event with the actor; personal data stays out of events (K6). | `core/eventlog` |

So the building blocks are about half there: identity (staff and end users), phone codes, audit and roles-as-data exist. What is missing is **managing** them (roles, staff screen, deactivate), **scoping** ("own records only") and the **links** between an account and a domain record (a doctor user ↔ a provider; a patient ↔ their bookings).

## 3. Requirements (general form of the clinic's list)

The sample customer 4 hub supplied the clinic's needs (the hub's roles and permissions document, kept outside this repository); stated generally:

1. **Named roles** made of permissions, created and edited by the site owner; a few ready-made roles ("templates") shipped by modules so an owner does not have to know permission strings.
2. **Staff accounts** added by phone number with one or more roles; deactivated and reactivated; deactivation works on the **next request** (sessions end at once).
3. **A user can never grant themselves a role.** Only a holder of a role-management permission writes roles; an agent never does (like the existing `changeset:*` rule).
4. **Per-record scoping:** a role may be limited to "my own" records (a doctor sees only their own bookings), decided on the server from the verified identity, never from a request parameter.
5. **No number enumeration:** sign-in for an unknown phone answers exactly like a wrong code (exists already).
6. **Every staff action is audited** (who, role, action, target, before/after). Exists; the staff screen must use it.
7. **End-user accounts with "my records":** a patient or client signs in by phone and sees only their own bookings/files, and can cancel their own where the module allows.
8. **A way in when SMS fails.** The clinic's SMS phone has been offline for weeks; a login that only works by SMS locks everyone out.
9. **Nothing personal in events, logs or error text** (K6), as today.

Non-goals: a general ACL engine, per-field permissions, groups of groups, SSO/OAuth to foreign identity providers (Iranian providers only at runtime), a payroll or HR system, a patient-facing medical record.

Anti-goals (would make this a failure even if it works): any name specific to sample customer 4 in the kernel; a role screen that exposes raw permission strings to an owner as the only way to configure; scoping enforced only in the browser.

## 4. Decisions to make, with options

Each has a recommendation; the first three are the real forks.

### D1. Where roles come from

| | Option | Trade-off |
|---|---|---|
| **A (recommended)** | Roles stay **data** (`roles` rows). Add commands `roles.save` / `roles.delete` and `users.set_roles`, `users.deactivate/reactivate`. Modules **declare role templates** in their manifest (`[[role]] name, label, perms`); picking a template creates the role. A dashboard **Staff** page (users, roles) for holders of `staff:manage`. | Needs a small kernel change (the commands, an `active` flag, the template declaration), so a `core-change` label. Matches "manifests seed, the dashboard owns". |
| B | Fixed roles in code (an enum: owner, staff, viewer). | No kernel data model, but a clinic cannot have "reception" vs "doctor"; every industry asks for a new enum value. Rejected. |
| C | An external policy engine (Casbin, OPA). | Big dependency, hard to explain to an owner, against "build capabilities in-house" (FD-41). Rejected. |

### D2. Per-record scoping ("a doctor sees only their own bookings")

| | Option | Trade-off |
|---|---|---|
| **A (recommended first)** | **Module-level scoping, no kernel change.** The module offers its own commands for the scoped role (for appointments: `appointments.my_day`, `appointments.my_booking_status`) and does the filtering from the verified identity (`ctx.actor.sub` → the provider linked to that user). The scoped role is **not** given the generic `appointment:read`, so the generic list API and the data browser stay closed to it. | Each module repeats the filter. A role that is later given the generic read by mistake sees everything, so the role template for "provider" must not include it, with a test that pins this. No kernel line. |
| B | **Kernel scope on a grant:** `appointment:read@own`, where an entity type declares which field holds the owner (`provider`) and the kernel appends the filter to list/get/count/export. | One mechanism for every module and the data browser, safest long term. Touches the entity read path in `crates/core` (kernel change, F20 line budget, risk to every list). |
| C | Row filter hooks per entity (a callback each module registers). | Flexible, but every list goes through arbitrary code; hard to audit. |

Rule from `KERNEL.md`: **two consumers to enter the kernel, three to freeze it.** The clinic (doctor) is the first consumer; a second (a lawyer's client portal, a salon stylist) justifies **B**. Start with A, and write B's design after the second consumer appears.

### D3. How a user links to a domain record

| | Option | Trade-off |
|---|---|---|
| **A (recommended)** | The module holds the link: `provider.user` (optional id of a staff user), set on the provider form. A user without a provider row is not a provider. | Module-local, no kernel. Another module (a stylist, a teacher) adds its own field. |
| B | A kernel "person" primitive that every module's records point to (the E1 experiments already named "person" as a gap). | Elegant, but a large kernel addition for one consumer. Revisit after D2-B. |

### D4. End-user "my records" (patients and clients)

| | Option | Trade-off |
|---|---|---|
| **A (recommended)** | Each module that has a client-facing record stores the end-user **subject id** on it (appointments: `booking.subject`, set when the patient is signed in at booking, or linked later by a matching verified phone) and exposes `…/my` public commands. The site gets a generic **"my account"** page that lists whatever the enabled modules return for the subject. | Module-local data, one shared page. The phone is matched only after the code is verified, never by typing a number. |
| B | One kernel "owner" column on every row. | Wide kernel change, wrong for modules that have no owner. Rejected. |

### D5. A way in when SMS fails

| | Option | Trade-off |
|---|---|---|
| **A (recommended)** | The **one-time sign-in link** that already exists for owners (#201) extended to staff: an admin generates a single-use link for a staff user (shown once, expires in minutes, audited). | No new provider. Needs a staff user who can still sign in to make it, so the first admin keeps a **password + phone** and the CLI can always mint a link. |
| B | A second code channel: Bale message (a provider adapter exists; Iranian). | Works for people who use Bale; needs a verified Bale id per user. Add later as a provider failover, not as the only path. |
| C | Password for every staff user. | Familiar, but passwords on a clinic reception PC; weaker than a code. Kept only for the first admin. |

## 5. Recommended design

Stages are independent PRs; the founder's `core-change` label gates the ones marked **K**.

**Stage 1 (K): staff and roles management.**
- `users.active` (default true); `users.deactivate/reactivate` also deletes the user's sessions in the same transaction. Sign-in (password and phone code) refuses an inactive user the same way as a wrong code.
- Commands `roles.save`, `roles.delete` (refused while assigned), `users.set_roles`, all behind a new `staff:manage` permission held by `admin` (`*:*` already covers it). An agent never gets `staff:manage` (stripped in `agent_for`, like `changeset:*`). A user cannot change their own roles.
- `ModuleBuilder::role_template(name, label, perms)`: modules declare templates; a template is **data copied into `roles` when chosen**, never a live link (the owner may then edit it).
- Dashboard **Staff** page: list users with roles and status, add by phone + role (creates the user, sends the setup link), change roles, deactivate. Role editor shows templates and grouped permissions in words, with the raw permission list under "advanced".
- Audit: every command emits events with actor, target user id (never the phone), before/after role names.

**Stage 2: appointments provider and reception roles (module, no kernel).**
- Templates `reception` (appointments read/write, leads read, no settings) and `provider` (no generic reads; only the commands below).
- `provider.user` link; commands `appointments.my_day` and `appointments.my_booking_status` filter by the provider linked to `ctx.actor.sub`, refuse any other provider id in the input, and are covered by a test that a doctor cannot read another doctor's booking by any route (command, entity list, data browser, export).

**Stage 3: end-user accounts.**
- `booking.subject` and a verified-phone link step; public `…/my` commands; a generic "my account" page listing each module's own-record view; cancel own booking where `self_cancel` allows.
- Erasure: end-user erase (exists) also unlinks or deletes their records per the module's retention rule.

**Stage 4 (K, only after a second consumer): kernel scope (D2-B).** Written then, with the clinic and the second consumer as the two use cases.

**Fallback for SMS (D5-A)** ships with Stage 1: `users.sign_in_link` for staff, shown once.

## 6. How the clinic's five roles map

| Clinic role (hub doc) | General form |
|---|---|
| Patient | an **end user** (D4); no staff permissions |
| Reception | staff with the `reception` template |
| Doctor | staff with the `provider` template, linked to a provider row (D3), scoped commands (D2-A) |
| Admin | staff with `admin` (or a narrower `manager` template that has `staff:manage` but not settings/billing) |
| Content editor | staff with a `content` template (`page:write`, `post:write`). Today "published" is just a field of a page, so an editor who can write can also publish; the clinic's "only Admin publishes" rule would need a separate publish permission, which is a kernel change and is **left out** (default: editors may publish) |

## 7. Security properties and the tests that pin them

1. A deactivated user's next request fails and their sessions are gone (test at the HTTP level with a live cookie).
2. An unknown phone and a known-but-inactive phone both answer exactly like a wrong code (same status, same body, similar timing bound).
3. `roles.save`, `users.set_roles`, `users.deactivate` refuse a caller without `staff:manage`, refuse an agent, and refuse self-escalation.
4. A `provider` user cannot read another provider's booking through the command, the entity list, the item route, the export route, or the data browser (one test per route).
5. Events and error text never contain a phone number (existing K6 test pattern).
6. The sign-in link is single-use, expires, and appears in the audit without its token.

## 8. Kernel impact

Stage 1 changes `crates/core` (`auth.rs`, a migration for `users.active`, the role template declaration in `module.rs`, three command families). Estimated 250 to 350 lines; the F20 budget is 27,100 and the kernel is at 27,078 lines (22 of headroom, before #664 linked cards), so Stage 1 includes a **budget decision** for the founder (raise by ~350, or move `phone_signin`/`end_user` helpers out). Stage 2 and 3 are modules plus server and dashboard; no kernel. Stage 4 is a separate RFC.

## 9. Questions for the founder (short options plus a default)

1. D1 role data model: A (data + commands + templates), default **A**.
2. D2 scoping: start module-level (A) and write the kernel scope after a second consumer, default **A**.
3. D5 fallback: staff sign-in link now, Bale code later, default **A**.
4. F20 budget for Stage 1: raise the cap by about 350 lines, or trim elsewhere first. Default: **raise, with the number written in the PR**.
5. Does the clinic's operator accept a `manager` template (staff management without billing) as the "admin" for day-to-day? Default **yes**; the very first admin is still made by the server command.

## 10. Out of scope here

Booking availability for providers (its own design doc), patient medical records, SSO, per-field permissions, the role names specific to sample customer 4 (they are only template labels in the clinic's own pack).
