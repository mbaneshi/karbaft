# Booking (appointments) as one module: changed, tested, disabled, and what prevents more

Branch `demo/appointments-independence` from `dev` b812767b8. All numbers come from two runs through `mac-turn` (8 build jobs, every file touched first). The raw logs are in `raw/` (run 1: `00-run.txt`, A1, A2, B1, C1; run 2: `10-run2.txt`, A3, A4, A5, C2).

## Changed: one real rule

**The rule.** The default time a slot stays held while the visitor waits for the SMS code goes from 10 to 15 minutes (`crates/modules/appointments/src/switches.rs:292`, one line).

**Files touched to make it green: 8.**
- The rule: 1 line.
- The module's own tests: 6 tests in 5 files that had 10 minutes written in (`confirm.rs` ×2, `hold.rs`, `messages.rs`, `once_jobs.rs`, `switches.rs`).
- **Outside the module: 2 files, no code.**
  - `crates/server/tests/booking_flow.rs`: one server test advances the clock 11 minutes.
  - `web/dashboard/src/lib/fixtures/engine-defaults.json`: the dashboard keeps a copy of the module's defaults. The module regenerates it (`UPDATE_FIXTURES=1 cargo test -p karb-module-appointments --test switches`).

**Run 1, the rule changed and the tests not yet (A1, A2).** Six module tests went red, and in the whole workspace one server test (`booking_flow`) as well. Nothing else in the 4,702 noticed.

**Time.**

| | Wall time | Tests |
|---|---|---|
| The module alone (`cargo test -p karb-module-appointments`) | **63 s** (A4; 65 s in A1) | 178 passed |
| The whole workspace (`cargo test --workspace`) | **2,278 s, about 38 min** (A5; 2,318 s in A2) | 4,702 passed, 0 failed, 13 ignored |

So a booking change is checked about 36× faster in the module alone. It is not done there, though: one server test and one dashboard fixture also carry the rule.

## Tested: what the module's own tests cover without the server

- **178 tests** in `karb-module-appointments` run with no server: holding and confirming, the code, slot finding, overlap, the staff day screen, cancelling by link, reminders and expiry jobs, the switches, the setup steps, counts and rows.
- **What only server tests cover** (from the 63 server test files that name booking):
  - the public pages and their forms (`booking_flow`, 39 tests);
  - the second language (`booking_language`);
  - logging (`booking_logs`);
  - retention (`appointments_retention`);
  - the proactive booking card (`proactive`);
  - the confirm-tomorrow task rule (`work_rules`);
  - opening hours (`working_hours`);
  - the brief (`morning_brief`);
  - selling and locking (`entitlement`);
  - the kernel rules (`kernel_invariants`, `h0_safety`).
- **Which server tests to run for a booking change:** those 11. In this change only `booking_flow` needed an edit.

## Disabled

**Built without it** (`--no-default-features` with every default except `appointments`, B1, 1,046 s):
- The server compiles, and 1,476 of its tests pass.
- 2 fail: `entitlement::a_demo_loads_nothing_into_a_locked_module` and `a_price_takes_nothing_from_a_site_that_held_the_module`. Both load the dental pack, which needs booking ("pack needs module appointments, which this build does not have"), and neither test checks whether booking is built in. That is a test gate missing, not the module leaking. I did not repair it here.

**Built with it, switched off, on a site with one booking** (`crates/server/tests/booking_off_and_on.rs`, C2):

| | On | Switched off | On again |
|---|---|---|---|
| The page with the booking block (`/book`) | 200, the service choice | 200, the "closed" note instead | 200, the service choice |
| The booking's "done" page and ticket (by their link) | 200 | **200, still shown** | 200 |
| The owner's day screen (`appointment.day`) | answers | refused, `module.disabled` | answers |
| Booking rows, services | 1, 1 | 1, 1 (nothing deleted) | 1, 1 |
| The module's run-once jobs (hold expiry, reminder) | 2 | **2, still queued** | 2 |

After switching on again, everything is exactly as before (the test asserts it).

**Two things to know:**
- A visitor holding a link still sees an existing booking's "done" page and ticket while the module is off. They show the code, the service and time, the provider and the place, but no name or mobile.
- The module's queued run-once jobs stay while it is off. This run did not show what happens to one that falls due in that time.

## Prevents: what stops booking from being fully independent

Each item with the cheapest honest way out, or "leave it".

1. **The server owns booking's public pages** (`crates/server/src/booking.rs`, about 1,480 lines; routes `/b/...`; its rate limiter `forms::booking`; `AppState.booking_limiter` and `booking_limits`). Way out: the module serves its own pages through `ModuleBuilder::public_page`. They need the visitor rate limit, the SMS-code limits and the page frame, which the sdk does not offer a module today. **This needs a new kernel concept** (a module's public form flow with limits): written down, not started.
2. **`booking_facts.rs`, the server asking the module's tables** (8 functions, its 5 `feature` lines). It goes when its users go: the pages (1), the proactive card (3), the task rule (4), onboarding and the CLI (`hours_as_seeded`, `has_any_hours`), and the pack's sample rows. Leave it until those move.
3. **The proactive booking card** (`proactive.rs`: pending approvals, `approval_text` called on the module crate directly, provider hours). Way out: the "card with an action" part of the owner-work hook (version A, not chosen). Leave it: it is the second user that should decide that hook.
4. **The confirm-tomorrow task rule** (`work_rules.rs`). Way out: a small task hook. It has two users, leads and booking; medium cost. Not now.
5. **The brief line and the setup list** (`brief.rs`, `readiness.rs`). Already solved by the owner-work hook on `refactor/owner-work-hook`, which is waiting for the founder.
6. **Booking's words live in the server** (`wording.rs`, `wording_pt.rs`, keys `bk_*`). Way out: the module ships its words with `ModuleBuilder::wording`, which the sdk already has. Small to medium; worth doing.
7. **The booking block is defined in the shared blocks module** (`crates/modules/blocks`: `BookingProps`, the catalogue entry) and its template is in the theme (`themes/default/blocks/booking.html`). Way out: the module registers its own block with `ModuleBuilder::block`, which the sdk has. Medium.
8. **The kernel knows booking by name in two places.** `crates/core/src/config.rs` has `[appointments] codes_per_hour` (`AppointmentsConfig`). `crates/core/src/site/source.rs:59, 315` reserves the word "booking" and treats the booking block as a form. Way out for the config: modules' own config sections, which is **a new kernel concept**, written down. For the block: a flag on the module's block ("takes input"). Small, but it touches the kernel.
9. **The dashboard keeps a copy of the module's defaults** (`engine-defaults.json`, found by this change). Way out: the dashboard reads them from the site. Leave it: the module regenerates it, and a test catches drift.
10. **Two server tests assume booking is built** (see Disabled). Way out: a `cfg` gate on the two tests, a few minutes. Not done here: no repairs.
11. **Smaller mentions**, leave all:
    - colleague roles name `booking:read` and `booking:write`;
    - `home.rs` and `pack_demo.rs` list `booking_settings`;
    - keyed API commands list `appointment.find_slots`;
    - `opening.rs` speaks of booking hours.

    These are data or wording, not code paths.

New kernel concepts this demonstration ran into: (1) a module's public form flow with rate limits, and (8) a module's own config section. Both are written down above and not started.
