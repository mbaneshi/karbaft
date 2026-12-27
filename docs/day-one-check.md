# What can the business do on the day its site is built?

`scripts/day-one-check` (needs `scripts/upgrade_owner.py` beside it). Invented data only; nothing leaves the machine.

Every pack, each on a fresh site it makes itself, ending in one table:

    scripts/day-one-check PATH/TO/karb

Three questions of a site that is already running (on this machine or under `.test`), signed in as an owner made
for the test. One line each for appointment, order and enquiry: yes, no, or can't be tested here. Exit 1 on a no.

    DAY_ONE_PASSWORD=... scripts/day-one-check --url=http://127.0.0.1:PORT --owner=NAME [--host=SITE_HOST]

It enters nothing for the owner, but leaves a test enquiry, appointment and order behind. From outside it cannot
see whether anyone is told by SMS, nor finish a booking that asks the visitor for a code.

## Result, 2026-12-27 (dev b812767b)

| pack | appointment taken, seen, answered | order from the country | enquiry reaches owner | owner is told (after entering a mobile) |
|---|---|---|---|---|
| dental | yes | n/a | yes | after entry |
| dental-leads | n/a | n/a | yes | after entry |
| engineering | n/a | n/a | yes | after entry |
| handicrafts | n/a | after entry | yes | after entry |
| law-office | yes | n/a | yes | after entry |
| mobile-shop | n/a | after entry | yes | after entry |
| one-page | n/a | n/a | yes | after entry |
| professional | n/a | n/a | yes | after entry |
| restaurant | yes | after entry | yes | after entry |
| salon | yes | n/a | yes | after entry |
| showcase | n/a | n/a | n/a | n/a |

"after entry": it works once a person has entered what was missing. No fresh site tells anyone until the owner's
mobile is entered. A shop needs a product, a delivery method and its payment settings first. Booking works as
delivered, but with the pack's placeholder staff and hours: a visitor can book those staff names on day one, and
"yes" for a booking says nothing about the business's own opening hours. showcase is a demonstration
pack and is not checked. Shops take cash on delivery and card to card only; there is no online payment to try.

Portuguese pack, made for Portugal with the shop switched on (`--country=PT --pack=showcases/showcase-portuguese`):
on dev the order is not taken (the form asks for an Iranian province and refuses the number); on
claude/lane-c-any-country (328b7dcb) it is. On both, a euro site cannot be made yet, so the run is in rial.

## Sign-in and the owner's own changes (every pack but the demonstration one)

- Signs in from the setup link: yes. Changes a home page text, the site's name, a post and a staff name, and a
  visitor sees each: yes (through the API the dashboard uses; the dashboard screens were not driven).
- Gets back in alone after forgetting the password: yes, by a code on their phone, once the phone is on the
  account. A new site does not have it there.

## Answered by tests that already exist, run as they are

- A paid feature ends without losing data: `entitlement` on claude/lane-e-paid-features (0f287212), 30 of 30.
- A site rebuilt from its home carries on: `home_export` 29 of 29 and `home_roundtrip` 16 of 16 on
  claude/home-keeps-everything (bb00654e). As those tests state, a rebuilt salon takes no booking until staff
  and hours are entered again.

## Sites made by a real order (claude/rehearsal merged in)

    scripts/day-one-check PATH/TO/karb --ordered

A real `karb-order` and job runner; only `karb-ctl`'s host work is stood in for. No order carries `open`, as the
example order has none. Invented data, this machine only.

| pack | appointment taken, seen, answered | order from the country | enquiry reaches owner | owner is told |
|---|---|---|---|---|
| dental | after entry | n/a | yes | yes |
| dental-leads | n/a | n/a | yes | yes |
| engineering | n/a | n/a | yes | yes |
| handicrafts | n/a | after entry | yes | yes |
| law-office | after entry | n/a | yes | yes |
| mobile-shop | n/a | after entry | yes | yes |
| one-page | n/a | n/a | yes | yes |
| professional | n/a | n/a | yes | yes |
| restaurant | after entry | after entry | yes | yes |
| salon | after entry | n/a | yes | yes |

- The owner is told with nothing entered: the order's mobile reaches the alerts.
- Appointment "after entry": the working hours. The order says itself that they are missing.
- Order "after entry": a product, a delivery method, the payment settings.
- Sign-in and the owner's own changes: as in the tables above, for all ten.
- **Fails in all ten:** an order whose business name has a half-space (U+200C), as Persian names often do, is
  refused: "'business' holds one line of text each". `deploy/karb-order` tests each value with `isprintable()`,
  which is false for that character. The other questions were asked after ordering with a space instead.
