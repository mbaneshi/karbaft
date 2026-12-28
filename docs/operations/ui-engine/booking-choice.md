# The booking's day and hour as choices from data (UI_ENGINE.md, point 8 "E")

Base: `8a78d4726` (v0.18.44's head). Branch `claude/booking-read-and-choice`.
A trial: `GET /b/{page}/{block}/choose` (and under `/{lang}`), on no menu, no
link. Today's booking page is unchanged. Nothing is stored that was not before;
no new command, permission, SDK name or wording key.

![360 px, right to left, made-up clinic](booking-choice-360.png)

## The read, as data

`crates/server/src/booking/choose.json` names the read and, for each choice,
which list of the answer it draws, which field is its value and label, what
makes an item unavailable, and which choice must come first.

The read is `appointment.find_slots`, permission `appointment:visit` (a
visitor). It takes:

| Asked for | What `appointments` offers today |
|---|---|
| service | `service` |
| person | `provider`, or `any` |
| from, to | **neither.** `page` gives 14 days from today, cut at the booking horizon |
| free hours | for one `day` only |

## The choice

Radio groups in a plain GET form (service, person, day), then the hours and the
details in a POST form to today's `hold`. A closed day is a disabled radio.

- Without a script: a button reloads the page after each choice.
- With one (773 bytes compressed, in the page): a change reloads the groups in
  place after 400 ms, keeps the focus and what was typed, and announces the
  next step in a live region. If the fetch fails, the form is submitted.
- Keyboard, walked in Chromium at 360 px: 4 Tabs to the first service; with a
  script 1 or 2 Tabs to each next group, without one 2, 3 and 6 (the page loads
  again and focus starts at the anchor). Inside a group the arrow keys move.
- Right to left; no sideways scroll at 360 px.
- Calendar: Jalali on a Persian page, plain dates on another, as today.

## An hour taken between showing and sending

`hold` checks again inside its write. The second sender gets today's «این زمان
همین حالا گرفته شد» page (409), nothing is written, and the hour is gone on the
next look. Held by `crates/server/tests/booking_choose_trial.rs`.

## A site without appointments

The module off: 404, no choices.

## What one page reads

SQL statements per page, whole page included, on a test clinic (1 service, 2
doctors, Saturday to Thursday 09:00-12:00):

| Page | Today | Trial |
|---|---|---|
| services | 20 | |
| days, one doctor | 67 | |
| hours, one doctor | 70 | 69 |
| hours, any of two | 143 | 142 |

The count grows with doctors, units and the days looked at; with nothing free
on the shown days the read goes on through the horizon. With the script each
change is one such page (fetched whole, one part kept).

## Worse than today's page

- Changing a day costs the same read but the script fetches the whole page to
  use one part of it.
- Without a script: one more press after every choice, and focus goes to the
  top of the block's anchor each time.
- All groups stay on screen, so the page is long at 360 px (today's collapses
  each made choice into one line).
- Arrow keys through 14 days, slower than 400 ms each, read once per day passed.
- A refused `hold` (bad mobile, a missing answer) and the «گرفته شد» page lead
  back to today's page, not to this one.
- The SMS-code path was not walked here (it is `hold`'s, unchanged).
- No "full" mark on a day besides being disabled; no provider photo (neither
  has one today).
- The words of the "show" button live in the trial's document, not in the
  product's wording.

## Not checked

No screen reader and no real phone: roles, labels and the live region only. No
English, Arabic or Portuguese walk. Only `booking_choose_trial` (5 tests) was
run of the Rust tests; no clippy on the other feature sets.

## For F: what is not there

Nothing was added. To make this a part of the engine:

1. A read's `from` and `to` (or `days`) on `appointment.find_slots`, and hours
   for several days in one answer.
2. A module's public read a page may name, given with the module's one
   registration (today the server code calls `find_slots` itself).
3. A "choice" in the page document: name, the list it draws, value, label,
   unavailable, "needs".
4. The calendar from the site, not from the page's language.
5. A way to ask only for the changed part of a page.

## Against F's answers (2026-12-28)

| F's rule | The trial |
|---|---|
| A named read declares its inputs with a schema and a limit each; `from`/`to`; several days in one answer | **Differs.** The inputs have a schema, no limits; no `from`/`to`; hours for one day. (`claude/booking-fewer-reads` reads any range inside, with no new input.) |
| One read for dashboard and public page: a command with `reads()` that names its callers; the page only names it | **Partly.** The visitor may call it and it returns no personal data; it does not declare `reads()`, and the server code calls it, not the page's document. |
| The choice stands in the address: no script needed, can be sent, "back" is right | **Partly.** No script needed and the address can be sent. With the script the address is replaced, so "back" leaves the page instead of undoing one choice. |
| "Unavailable" comes from the read; no expressions in the document | **So.** A closed day is the read's `free`. The document also has `needs` and a `when` flag for "any", and the server code drops person and day when the service changes. |
| The value reaches the command as a named field; the command checks again | **So.** `token` to `hold`, which re-checks. |
| Calendar and zone are the site's; language gives words and digits | **Differs.** The calendar follows the page's language. |
| No mechanism for a part of a page | **So** on the server: the script fetches the whole page and keeps one part. |

## On v0.18.47's join (`f608debed`), with the booking's fewer reads

Joined on `claude/booking-choice-on-v0.18.47`, no conflict.
`booking_choose_trial` (5) and `booking_flow` (39) pass; the other tests were
not run here. SQL statements per page, the same test clinic with a third doctor
who has no hours:

| Page | Before | Now |
|---|---|---|
| services | 20 | 20 |
| days, one doctor | 67 | 28 |
| hours, one doctor (today / trial) | 70 / 69 | 28 / 27 |
| hours, any doctor (today / trial) | 143 / 142 | 28 / 27 |
| a doctor with no hours | 89 | 29 |

The count no longer grows with doctors or with the days looked at. "What one
page reads" above is the older measure.

## What still needs a word

**F**

1. `from` and `to`, and hours for several days: on `find_slots` now, or only
   with the general way a named read declares its inputs and their limits? The
   reading inside already takes a range.
2. `find_slots` declaring `reads()`, and the page document naming the read, so
   that the server code no longer calls it itself.
3. The names of "choice" and of its parts in the page document. Are `needs`
   and the `when` flag (offer "any") data, or already an expression? Where does
   "a changed service drops the person and the day" belong?
4. Where the site's calendar and zone are read from, so that an Iranian site
   keeps Jalali on an English page.

**The founder**

1. Whether this shape of page (all choices on screen, long on a phone) is one
   they want, beside today's collapsing one. The picture is above.
2. Without a script: one press more after every choice.
3. The words of the "show" button and of the announcements.

**Needs no word**, only the next pass: "back" undoing one choice with the
script (the address is replaced today), and a refused send returning to this
page with what was typed.

## Where it stands (2026-12-28)

`from`/`to` on the read, "back" undoing one choice and the Jalali month on a
Persian site's other languages are built (the month names in Latin letters need
a word); the booking tests pass and "back" was walked in Chromium, but the
whole workspace was not run through: stopped at the founder's word. Clippy and fmt pass.
