# What is left of Booking in the server, and its first piece · `claude/row-booking-facts`

On `claude/row-booking-pages` `d1696ecd8`. For 5, F, F2 and G. Lines as
`LEAVES.md` counts them; the needs are read from the code, not tried.

## The list: 1,418 lines before this branch, 1,349 after it

| Piece | Where | Lines, about | What it still needs from the server |
|---|---|---|---|
| Questions of others | `booking_facts.rs` | 69 of 168 | **gone here**: `modules.ask(name, …)` |
| Questions of the pages below | `booking_facts.rs` | 99 | nothing; goes with them |
| The block in a page: service, person, day, time | `booking.rs` `BookingQuery`, `find_slots`, `block_view`, `service_zone` | 310 | a block whose module gives its data, with the page's `?s&p&d&w` and language, called while the page is drawn (`public.rs`); "is it filled"; "can the site send an SMS" |
| Taking a time | `hold`, `questions`, `release_hold`, `code_text` | 370 | a form that comes back **inside the page of its block**, with what was typed; one-time codes: per address, per phone, per site, each given back when nothing was sent; `send_now(phone, text, code)`; the site's own origin in the command's input |
| The code page and confirming | `render_code`, `code_page`, `confirm`, `summary` | 270 | `Address::runs()` as it is, and a count of wrong codes which only a wrong one raises |
| Shared by those three | routes, language, notices, limits, constants | 300 | goes with them |

Others that still name booking: `readiness.rs` (which pages hold its block, for
the sitemap), `onboarding.rs` (one of the first steps), `addresses.rs` (the
right of its visitors), `app.rs` (the limits, `booking_module`).

**Order:** the questions first (here): no visitor reaches them, no phone is
taken, no code is sent. What is left after it is the booking page itself; it
goes last and alone, in the order code page, block, taking a time. The block
and the form in its page need two shapes from F before any code; I write them
down as a draft first.

## Moved here

`brief`, `onboarding`, `proactive` and `karb pack` asked five functions of the
module. They ask four named reads now:

| Read | Gives | Asked by |
|---|---|---|
| `appointments.seeded` | any, as_seeded, providers | first steps, `karb pack` |
| `appointments.written_hours` | weekday, start, end | when a card may appear |
| `appointments.contact` | mobile, local_date of one booking | the brief's cards |
| `appointments.to_approve` | id, start_at, mobile, body of a day's | the evening's cards |

**Same answers:** a test asks each by name and the module's own function beside
it, with booking on and off (`what_the_program_asks_by_name_is_the_modules_own_answer`).

**For F to read:**
1. `ModuleRegistry::ask(pool, name, narrow)`, the name from the answers: what
   the program asks, on or off as before; `None` in a build without the module;
   an unknown name of a module that is there is an error. It loads as a module's
   question does: the owner's read, which asks nobody.
2. It reads with the sight `modules.read` gives, as before.
3. Two more reads give a mobile (`contact`, `to_approve`). No module asks them
   and no screen shows them; `NAMED_READS` would show one that did.

**A difference:** if one of tomorrow's messages cannot be written, no card of
that evening's bookings is made in that run; before, those ahead of it were.
Both end the rule's run with an error.

**Counts:** server lines that name a module 60 -> 52.

**Run, green:** unit tests of the server, `booking_*`, `addresses`, `proactive`,
`onboarding`, `brief_api`, `morning_brief`, `linked_cards`, `pack_*`,
`demo_packs`, `entitlement`, `role_reads`, `h0_safety`, `command_list`,
`empty_shop`, `sample_gate`, `kernel_invariants`, `named_read`, all of
`karb-module-appointments`; without booking `no_booking` and `onboarding`;
clippy in both builds; `boundary-check`. **Not run:** the 22 parts,
`join-current`.
