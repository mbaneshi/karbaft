# Keeping visitors out until the new program is checked

For session 5. Written by session accounts, 28 December. A proposal, not built.

## Can it be done

Yes, with what is already there. The server has a closed mode (`maintenance.rs`): a file in the data
folder, visitors get 503 and a short page, `/readyz` still answers, a request with the file's one-time value
is served, and background jobs wait. `karb-ctl upgrade-release` already upgrades this way. `upgrade` and
`deploy`, the commands a person runs, do not.

## The cheapest way

Let `upgrade` and `deploy` use the same two steps: `close_site` after the backup and before the new program
starts; remove the file after readiness and the smoke test (for `deploy`, its version check too). About 20
lines of karb-ctl and their tests. Two things it must do:

- hold the upgrade lock until the file is gone, or `karb-recover@` removes it at the next start;
- on failure, leave the file until the way back is decided, then remove it.

A new program without closed mode cannot be closed; `upgrade-release` refuses it, and `upgrade` would
have to say so and go on open. v0.18.35 and the current train both have it.

## What it costs

The site is already stopped for the backup. Added to that: the time from starting the program to the end of
the smoke test, now served open and then closed. In this container, debug builds, an almost empty site:
about 0.4 s to ready (1 s on the very first start), 0.06 s for the smoke commands, plus karb-ctl's readiness
poll of 1 s. **About 2 seconds**, not measured through systemd-run, on a server or with a large database.
The smoke's `audit verify` grows with the log. A failed upgrade keeps visitors out up to the 60 s
readiness timeout.

## What it does and does not settle

While closed, visitors write nothing, so "something was written" would mean the program or its operator.
On a fresh site with no pack I saw no event from an idle program, open or closed, in 90 s; I did not
reproduce the event after about 20 s, so which job writes it, and that it waits while closed, is to be
checked on the site where it was seen. Rows changed by a migration still count as written.
