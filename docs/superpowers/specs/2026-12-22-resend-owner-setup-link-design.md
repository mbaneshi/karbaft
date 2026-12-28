# Spec: resend the owner's setup link (a `relink` job through the host agent)

**Status:** accepted by the founder on 2026-12-22 (answers in section 9); nothing is built. **Decision owner:** the founder. **Issue:** #355. **Related:** #354 (the reason on a waiting row), #356 (SMS reliability), `2026-12-11-host-agent-wireguard-rfc.md` (the agent's trust model), `2026-12-22-host-agent-outbound-mode.md` (jobs carried in a check-in answer).

> **Changed since (2026-12-27):** slice R2, the agent's `relink` verb, is merged (#799). Slice R1 (`reissue_setup_link`) is not in `dev`.

**Box:** control room (the button, the state, the SMS), engine (one CLI subcommand on the site), and the host agent with its job runner.

## 1. Intent

On 2026-12-14 the first real demo site was built, but the SMS with the owner's setup link was not delivered: the phone gateway was asleep and the second provider's line was not active. The request went to `link_failed`. The setup token is never stored, by design, so the dashboard had nothing to send again. The founder created a second owner by hand on the host.

A failed SMS must not end in work on a server. The operator presses one button, the site issues a new one-time link for the same owner, and the control room texts it.

## 2. Goals, non-goals, anti-goals

**Goals**
- From the dashboard, one action sends the owner a fresh setup link for a site that is built.
- The token keeps its present life: made on the site, carried once to the control room, sent by SMS, written nowhere.
- Every resend is signed, audited on both sides and rate-limited on both sides.
- The row says why the first send failed.

**Non-goals**
- Resetting the password of an owner who already has one. This is a resend, not a reset (answer 1).
- A general "run a command on a site" verb. The agent gains one narrow verb.
- Retrying the SMS on its own. A person presses the button.

**Anti-goals**
- A setup token in a database, a log, the outbox or an audit row.
- Two live setup links for one owner.
- The control room taking over a site whose owner is already working in it.

## 3. Starting point (verified in `dev` on 2026-12-22)

- `karb user create-owner <name> --setup-link` creates the owner and prints one token; `core::auth::issue_setup_link` stores only its hash, for 72 hours. Redeeming it sets the password, deletes the row and ends the user's sessions.
- The job runner (`deploy/karb-job-runner`) runs that command in step `owner_created`, checks the token's shape (`token_ok`) and moves it to `results/<job>.token`, readable by the agent only.
- The agent returns it once in `JobState.setup_token` (`GET /v1/job`).
- The control room's follower (`crates/server/src/fleet/jobs.rs`) sends the link straight through the SMS capability. A failed send sets `link_failed`; the error kind goes to the log only.
- The agent has three lifecycle verbs: `provision`, `suspend`, `resume`. The last two take `SiteJobRequest { job_id, site }` and are refused for a site the runner did not provision.
- The site has no command that issues a link for an owner who already exists.

## 4. Approaches

| | What | Trade-off |
|---|---|---|
| A | Store the token (encrypted) in the control room and send it again | Smallest change. Breaks "the token is written nowhere", and an old token stays valid while it sits there. Rejected. |
| B | Create a second owner on each resend | What was done by hand. Leaves unused admin accounts on the customer's site. Rejected. |
| **C** | **A new `relink` job: the site replaces the owner's unused link with a new one, and the token travels the path provision already uses** | **One new verb, no new secret path. Needs a release of the site binary, the runner and the agent.** |
| D | Let the owner ask for a link from the site's sign-in page by phone | Good later, with phone-code sign-in (#192). It needs the site itself to send SMS, which a new demo site may not have. Not for this issue. |

**Chosen: C.**

## 5. Design

### 5.1 The site: `karb user setup-link <username>`

A new CLI subcommand next to `create-owner`. In one transaction it:

1. finds the user, who must hold the `admin` role;
2. requires an unused setup link for that user (a row in `setup_link`), and exits with code 3 and nothing on stdout when there is none, which means the owner already set a password;
3. deletes that user's rows in `setup_link`, so the old link stops working;
4. issues a new link for 72 hours and prints the token alone on stdout;
5. appends `setup_link.reissued` to the event log as the system actor, without the token.

Steps 2 to 4 belong in one function in `core::auth` (`reissue_setup_link`), next to `issue_setup_link`. That is a kernel change and needs the `core-change` label.

One edge: redeeming an expired link deletes its row in v0.18.35, after which step 2 would refuse. From this change an expired row stays. A used link is removed, as before; "already used" is the owner's `user.password_changed` event, so there is no new column and no migration, and v0.18.35 still opens the database. The event log must stay untrimmed for that event.

### 5.2 The runner: verb `relink`

- `parse_job` accepts `verb=relink`; like `suspend` and `resume` it carries a site and no vars file, and is refused for a site the runner did not provision.
- It runs `ctl exec <site> -- user setup-link --config /etc/karb/<site>.toml owner`, writes stdout to the job's root-only directory, checks it with `token_ok` and moves it to `results/<job>.token`, exactly as `owner_created` does.
- Steps: `queued`, then `link_issued`. Exit code 3 from the site fails the job at step `owner_active`; any other failure at `link_issued`.
- Its own limit, separate from the provision limits: `RELINK_MAX_PER_SITE_PER_DAY` (default 3), counted from a history file. Over it: refused, step `preflight`.
- `test-job-runner.sh` gains cases for each of these.

### 5.3 The agent and the protocol

- `fleet-proto`: no new type. `relink` takes `SiteJobRequest`, and the answer is the existing `JobState` with `setup_token`.
- `agent`: one more entry in the verb registry (`POST /v1/relink`, class `Lifecycle`), handled by the same `submit` as `suspend`. `GET /v1/capabilities` lists it, so the control room can tell an agent that has it from one that does not.
- Signing, the nonce cache, the body cap and the spool are unchanged. In outbound mode the job rides in the check-in answer like any other lifecycle verb.

### 5.4 The control room

- **State.** `RequestState` gains `Relinking`, in flight. Allowed from `link_failed` only (answer 1). A new job id is made for each resend.
- **Command.** `fleet.request.relink { id }`, permission `fleet_site_request:write`. It refuses when the host's capabilities do not list `relink`, when a job is in flight for the request, or when the request had 3 resends in the last 24 hours. It sets `Relinking` and the new job id. The operator who ran it is in the audit log through the command.
- **Follower.** `Relinking` posts `/v1/relink`. When the answer carries the token, the existing `send_link` runs. Sent: `ready`. Not sent: back to `link_failed`. Failed at `owner_active`: `ready`, since the owner is already in.
- **Phone.** While a request is `link_failed`, its phone number may be edited (answer 3); in every other state after `requested` it stays fixed.
- **Reason.** `SiteRequest` gains `link_error`: one of `invalid_recipient`, `quota`, `auth`, `unavailable`, `no_zone`. It is the kind the follower already computes and only logs. No provider message is stored.
- **Alert.** When a request enters `link_failed`, the operator is told once through `notify::owner_via` on Bale only, never on the SMS path that just failed. The text names the site, not the phone.

### 5.5 The dashboard

On a `link_failed` row: the reason in plain words, and a button «ارسال دوبارهٔ پیوند ورود». While `Relinking`, the row shows progress like a provision job. The button is absent when the host's agent does not list `relink`, with a line saying the host needs an upgrade.

| `link_error` | Row text |
|---|---|
| `unavailable` | درگاه پیامک در دسترس نبود |
| `auth`, `quota` | فراهم‌کنندهٔ پیامک پیام را نپذیرفت |
| `invalid_recipient` | شمارهٔ موبایل پذیرفته نشد |
| `no_zone` | دامنهٔ سایت‌های تازه تنظیم نیست |

## 6. Security

- **Who can ask.** Only the control room's signed request reaches the agent. The runner still treats it as untrusted: it checks the verb, the site name and that it provisioned the site, and keeps its own daily limit.
- **What a stolen control-room key gains.** With `relink` it can make the site issue a link, but the token only comes back to the holder of that same key, and only for an owner who never signed in. It cannot reset an active owner (section 5.1, step 2).
- **One live link.** Issuing deletes the old rows first, in the same transaction.
- **No token at rest.** Unchanged: root-only job directory, then `results/<job>.token` for the agent, removed when read, then one SMS.
- **Personal data.** No phone number, name or token in any log or audit row. `link_error` is a fixed word.

## 7. Slices

| | What | Needs |
|---|---|---|
| R1 | `core::auth::reissue_setup_link` and `karb user setup-link`, with tests | `core-change` label |
| R2 | Runner verb `relink`, its limit, `test-job-runner.sh` cases; agent registry entry and tests | — |
| R3 | Control room: `Relinking`, `fleet.request.relink`, follower, `link_error`, the Bale alert, tests | — |
| R4 | Dashboard: reason, button, progress; unit and e2e tests | — |
| R5 | Install: site release, runner and agent on arvan-box | the founder's go (FD-50) |

R1 and R2 can go in parallel. R3 needs R2's verb name only. Nothing reaches a host before R5.

## 8. How it will be checked

- R1: the old token stops working after a reissue; a redeemed owner is refused with exit code 3 and empty stdout; the event is logged without the token.
- R2: a relink for a site the runner did not make is refused; the fourth relink in a day is refused; a token that fails `token_ok` fails the job and leaves no file.
- R3: with a fake transport and a failing SMS stub, `link_failed` → resend → `ready`; three resends then a refusal; a host without the verb is refused before any call.
- R4: the button appears only on `link_failed` with a capable host; the reason text matches `link_error`.
- End to end, on a test host only: provision with SMS off, see `link_failed`, turn SMS on, resend, open the link, set a password, resend again and see `owner_active`.

## 9. The founder's answers (2026-12-22)

1. **Resend only.** The action works from `link_failed`, for an owner who never signed in. It never resets an owner who already has a password; that owner uses phone-code sign-in.
2. **A used link stays as a row.** Reversed on 28 December 2026: no migration may enter `dev` for now, so a used link is removed on use and the event log answers instead.
3. **The operator may correct the phone number** before a resend, only while the request is `link_failed`, through the request's normal edit, which is audited.
4. **Limits:** 3 resends per request per 24 hours in the control room, and 3 per site per day on the host.

## Status, 28 December: finished, on `claude/setup-link-for-dev`

This branch is the setup link joined with `dev` at `c7f3845da`, and nothing else. No migration and no
schema change: `git diff --name-only v0.18.35 -- 'crates/*/migrations/*' crates/engine/src/schema.rs`
is empty.

- Ran on this tree: `cargo test -p karb-core` 1260 passed, 0 failed; `cargo test -p karb-server`
  1837 passed, 0 failed; clippy on both with warnings as errors; `cargo fmt --check`.
- Ran earlier on the same code over an older `dev`, not repeated here: the check against a v0.18.35
  database (a used link is refused, an unused one is replaced, v0.18.35 `audit verify` passes).
- Not run: CI, the other crates' tests, the browser tests, a real server.
- `claude/order-for-dev` must not enter `dev` as it is. Its `deploy/karb-order` builds a site with its
  own steps, a second engine beside `karb-job-runner`, and it brings an order file whose form is not
  agreed. Take this branch for the setup link. The guard against a second engine is on
  `claude/one-engine-for-dev`.
