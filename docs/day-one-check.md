# What can the business do on the day its site is built?

`scripts/day-one-check` (needs `scripts/upgrade_owner.py` beside it). Invented data only; nothing leaves the machine.

Every pack, each on a fresh site it makes itself, ending in one table:

    scripts/day-one-check PATH/TO/karb

Three questions of a site that is already running (on this machine or under `.test`), signed in as an owner made
for the test. One line each for appointment, order and enquiry: yes, no, or can't be tested here. Exit 1 on a no.

    DAY_ONE_PASSWORD=... scripts/day-one-check --url=http://127.0.0.1:PORT --owner=NAME [--host=SITE_HOST]

It enters nothing for the owner, but leaves a test enquiry, appointment and order behind. From outside it cannot
see whether anyone is told by SMS, nor finish a booking that asks the visitor for a code.
