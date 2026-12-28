# Keeping visitors out until the new program is checked

For session 5. Written by session accounts, 28 December. **Built** on claude/cut-proof-rollback (not in a
release, not run under systemd).

## What it does

`upgrade`, `deploy` and `upgrade-release` close the site from before the new program starts until it has
passed. Nobody can have written, so any failure before opening goes back over the backup with no comparison,
a migration's own changes included. A power cut in the window is taken back at the next start.

The digest of every row has one job left: a return somebody asks for **after** the site has opened
(`karb-ctl rollback`), and the upgrade of a program without maintenance mode, which goes up open as before.

## Who tries again after a 503

| sender | tries again? |
|---|---|
| payment gateway's return (`GET /pay/callback`) | the maintenance page reloads itself every 20 s; `payment.reconcile` asks the gateway about intents open over 15 min and settles the paid ones. The gateway's own time limit to verify was **not checked** |
| webhooks (`POST /hooks/…`) | no real provider sends one today (only the fake one for tests) |
| Bale | nothing is sent to the site; the server polls |
| Bale hub | asks again every 5 s for up to 15 min |
| host agent | calls out to the control room and retries with backoff |
| visitors and apps | `Retry-After: 120` |

## A job that runs in between

None runs. Module jobs (the outbox and subscriptions among them), sends, sweeps and flushes wait for the
site to open and run then; visitors, webhooks and payment returns get 503. What does write: the migration,
the start-up bookkeeping (job rows, expired wallet holds released) and the heartbeat. All of it is undone by
the backup and done again by whichever program starts. Read in the code, and seen once: closed for 90 s, an
empty site's data stayed equal. A sender that does not retry after 503 was not checked.

## Seconds closed

`deploy` of a salon site with demo data, from v0.18.35 (debug build) to this branch (release build), 4 cores,
two runs each, the backup included. Stand-in systemd, so no unit start-up time.

| database | visitors not served | of it, new program up and closed |
|---|---|---|
| 2 MB | 2.0 s | 0.5 s |
| 1 GB | 5.2 and 5.6 s | 0.5 s |

The stop, backup and migration were closed to visitors before this too: the window adds about the last
column. The 1 GB is one added table of 1,000-byte rows, which no migration touches; a large event log
(the smoke test verifies it) and large uploads were **not measured**. A failed start stays closed up to 60 s.

## Seen on the real program

With the run held inside the window: a visitor's page, a booking POST, a webhook, and a payment return (GET
and POST) each got 503; no row changed (heartbeat apart); `/healthz` answered; after opening, pages serve.

## The three extra tables

`heartbeat` is one time. `subscription_bookmark` is a name, a number and a time. `job_state` is job names,
run times, outcome codes, a failure count and `paused`; a person pausing a job also writes an event, which
is compared. No customer's work can be read from any of them.

The event an idle site was said to write after about 20 s: not reproduced, closed.
