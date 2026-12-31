# claude/crm-booking-1 against dev, by use

**Correction, 31 December, 05:40 UTC.** The first run behind this page (735c93219) compared the old program with itself: one shared cargo target, and cargo took the second build for fresh. Done again with a target for each side; the two programs differ (SHA-256) and the new one no longer holds the old SQL. **The answers are the same, 0 of 686 differ in each of the four runs.** Two things on the page were wrong:

- *Times.* In this debug build the brief got slower, 35 to 65 ms at 3,000 bookings: the day's count by `Find`. `claude/appt-count` brings it back. The done and ticket pages take 1 to 5 ms more.
- *Tests on `5e0b20aaa`.* The runs named below were made in that same target and prove nothing about this commit.

By session m2, 31 December 2026. m2 wrote appt-0, so this is not the second session's reading; it is a comparison of answers.

**Compared:** the program of dev `97fed9c54` with the program of `5e0b20aaa`, one after the other on a copy of the same database. `7048a26b3` changes one number in `boundary_ratchet.json` and nothing in the program.

**Data, invented:** the dental pack, three places (Tehran, Lisbon, none named), 3,000 bookings in all nine statuses around today and up to 300 days back, some without a provider or with a provider or service that is gone; three open requests.

## Result: every answer the same

| Asked | Answers a run |
|---|---|
| the day, eight days | 8 |
| the bookings ahead, past, live | 3 |
| the brief, before and after the jobs | 2 |
| onboarding | 1 |
| the code, done and ticket pages, for bookings of every kind and two that don't exist | 651 |
| the booking page, with and without a service and a provider | 14 |
| a visitor books, from the free times to the result page | 3 |
| the task rules' tasks, the proposed cards, the rows and events they leave | 4 |

686 answers a run: status, address and body. In Persian and in Portuguese with the booking card on, and in Persian with it off, with the provider open today and closed today: 0 differ. Masked: moments written during the run, ids and codes made during the run.

- The brief said 95 bookings today in both; the task rule said 31 to confirm for tomorrow in both; the same 20 cards with the same texts.

## Tests

| Where | What | Result |
|---|---|---|
| `5e0b20aaa` | booking_absent, booking_flow, booking_language, brief_api, morning_brief, onboarding, proactive, work_rules, working_hours | 132 passed, 0 failed |
| `5e0b20aaa` | boundary_ratchet | **red:** L4 fell and was not written; right on `7048a26b3`, 8 passed |
| `5e0b20aaa` | debt_guard, leaves_map | 35 passed |
| `5e0b20aaa` | the module's counts, rows and slots_yardstick (to its end, 161 s) | green |
| `7048a26b3` | no_booking, in the build without booking (`--no-default-features`); in the usual build it runs no test | 1 passed |

## Not seen

- A card for an unanswered request: on this site none was made, neither by the old program nor by the new. So the working hours' effect on those cards was not seen by use. The hours themselves were compared with the old query directly, on 60 invented rules: the same.
- Sending: no text message provider was set, nothing left the machine.
- crm-0 is not in this head. The whole 22 parts were not run.
