# Sign-in and staff, name by name

31 December, on `claude/row-sign-in`, from `train/2` `55924c08f`. The four files that are left to leave were read
whole: `server/api/auth.rs` 506, `server/phone_codes.rs` 193, `server/api/colleagues.rs` 161, `server/colleagues.rs`
150, together 1,010 lines. `core/staff.rs`, `core/phone_signin.rs` and `core/otp.rs` (1,183 lines) stay in the kernel
(the closed list, §5) and were not read for this page. Line counts are whole files, tests included, and each line is
counted once. The kernel's list is `docs/architecture/kernel-closed-list.md` on `claude/f-answers` (`589e2cc7b`).
"Not built" means: not in the tree of this branch.

## In short

| Group | Lines |
|---|---|
| Waits for "who" (`actor.customer()`, `db.caller`) | 0 |
| Waits for `Answer::SignedIn` / `SignedOut` | 173 |
| Waits for `db.sms().send_now`, and `req.after` with it | 59 |
| Waits for `req.after` alone | 0 |
| Calls the kernel's sign-in functions: no name on the closed list | 136 |
| Waits for a named read of the kernel's | 59 |
| Waits for `Refuse::Said` | 57 |
| Switching a colleague off | 81 |
| Needs nothing that is not there today | 158 |
| Stays | 194 |
| Go with their file: module notes, `use` lines, the list of addresses | 93 |
| **Together** | **1,010** |

- **No file goes whole today.** The 158 lines are pieces of files that wait.
- **Nothing waits for "who".** Step 1 (`164f24427`), the customer's records (`df2d2bbea`) and `db.caller` (step 3) are
  about a signed-in customer. These four files are about the site's own people and read or write no customer's record.
- Signing someone in takes more than `Answer::SignedIn`: the password check, the code and the session are written by
  kernel functions that no module may call, and the closed list names no door to them. This decides the row.

## Waits for "who"

None.

## Waits for `Answer::SignedIn` / `SignedOut`

| File, names | What it does | Also needs | Lines |
|---|---|---|---|
| `api/auth.rs`: `cookie_header` | writes and clears the session cookie; becomes the kernel's part of the two answers | | 11 |
| `api/auth.rs`: `login` | signs in by name and password | `PasswordGate::login` (no name on the list); `m.limit`, `req.limit`, `req.caller()` are there | 51 |
| `api/auth.rs`: `logout` | ends this session | `auth::logout` (none) | 14 |
| `api/auth.rs`: `setup` | first password from a set-up link, then signs in | `redeem_setup_link`, `PasswordGate::login` (none); `Refuse::Said` | 30 |
| `api/auth.rs`: `verify_code` | signs in by code | `check_sign_in`, `miss`, `finish_sign_in`, `user_by_id`, `check_password` (none); `Refuse::Said` | 67 |

## Waits for `db.sms().send_now` and `req.after`

| File, names | What it does | Also needs | Lines |
|---|---|---|---|
| `phone_codes.rs`: `deliver` | sends a code after the caller is answered, by SMS and by Bale, and records how it went | sending by Bale now (no name on the list); `site().name` and `req.t` (listed, not built); `bale_chats`, `delivered` (none) | 47 |
| `phone_codes.rs`: `kind` | names a sending error for the log | goes with `deliver` | 12 |

`req.after` has no other user in these files.

## Calls the kernel's sign-in functions: no name on the list

| File, names | What it does | Calls | Lines |
|---|---|---|---|
| `api/auth.rs`: `ask_code`, `admit` | takes a request for a sign-in code | `request_sign_in`; then `deliver` | 45 |
| `api/auth.rs`: `ask_phone_code` | a code to a number the person wants to add | `request_verify`; then `deliver` | 28 |
| `api/auth.rs`: `verify_phone` | adds that number | `confirm_verify` | 23 |
| `api/auth.rs`: `change_password` | the caller's password | `PasswordGate::change_password`, with this session | 17 |
| `api/auth.rs`: `revoke_sessions` | ends the caller's other sessions | `revoke_other_sessions`, with this session | 13 |
| `api/auth.rs`: `code_sent` | the answer to an accepted request | `CODE_TTL_SECS`, a kernel constant | 10 |

`kernel-closing-list-2.md` (door 5) asked `req.session()` for "all but this one". The closed list has the two answers
and not that name.

## Waits for a named read of the kernel's

On the closed list, "with its row"; not built.

| File, names | What it does | Lines |
|---|---|---|
| `api/auth.rs`: `me` | who is signed in, with a hint of their phone (`phone_of`, `end_user::phone_hint`) | 17 |
| `api/colleagues.rs`: `Alerts`, `current`, `alerts` | whether the owner alerts are this person's (`phone_of`, `bale_chats`, the `NotifySettings` group) | 42 |

`me` also says the caller's name and rights. An address's `Request` hands out none of them today; a command has them
in `ctx.actor`.

## Waits for `Refuse::Said`

| File, names | What it does | Lines |
|---|---|---|
| `api/auth.rs`: `invalid_phone`, `code_problem`, `too_many_codes` | the refusals with their codes and the tries left | 45 |
| `api/auth.rs`: `retry_after` | a refusal that says when to try again (`Refuse::Full` is there; the code with it is `Said`'s) | 12 |

## Switching a colleague off

| File, names | What it does | Needs | Lines |
|---|---|---|---|
| `api/colleagues.rs`: `routes`, `may_manage`, `internal`, `switch_off` | switches a colleague off and changes the owner alerts in the same step | `req.run` for `users.set_active` and `settings.update` is there. Checking the new settings **before** the switch, and reading them, have no plain door. The note in the event log: a command with `tx.audit`, whose stored row differs from today's | 81 |

## Needs nothing that is not there today

| File, names | What it does | Lines |
|---|---|---|
| `colleagues.rs`: `subscriptions`, `SwitchedOff`, `Ended`, `EndTurns`, `register` | the command run when a colleague is switched off; `sdk` names only (`m.on`, `m.command`) | 55 |
| `api/auth.rs`: `LoginBody`, `PasswordBody`, `SetupBody`, `PhoneBody`, `CodeBody`, `user_key` | what the addresses take, and the key a name is counted under | 40 |
| `api/colleagues.rs`: `Change`, `OffBody` | what switching off takes | 16 |
| `phone_codes.rs`: `is_operator`, its test | whether this person also gives a password | 35 |
| `api/auth.rs`: `methods`; `phone_codes.rs`: `ready` | whether a code can be sent (`db.has("sms")`, `db.has("messenger")`) | 12 |

Only the first line is a piece that could move by itself; the rest go with the address or function that uses them.
Its subscription stands under the owner `server` today. Whether it may stand under another owner with nothing stored
changing was not checked.

## Stays

Proposals of this page, but for the counters.

| File, names | What it does | Why it stays | Lines |
|---|---|---|---|
| `api/auth.rs`: `CurrentUser`, `token_from`, `Statistics` | who is signed in, from the cookie | the server's own door: its `/v1` files and `addresses.rs` use it | 43 |
| `phone_codes.rs`: `RESEND_SECS`, `PhoneCodes` (but `ready`) | counts codes and wrong tries | the closed list, §4: the kernel counts codes beside the codes, so these go down, not out | 70 |
| `colleagues.rs`: `SECRETARY`, `WRITER`, `ORDERS`, `ensure_roles` | the ready roles, written at start | name many modules' rights; `staff::ensure_role` has no door, and `staff` stays | 81 |

## For the kernel session

1. How does a module's address reach the password check, the codes and the sessions? Either names are added to the
   closed list (the founder's yes), or these addresses stay with the server and only the pieces leave.
2. `req.session()`, and sending by Bale now: on the list or not.
3. The ready roles: stays, as proposed, or a declaration a module can make.

## Not sure of

The split by door is from reading; nothing was compiled outside its place. Whether `db.has` means the same as
`configured()` in every build was read in `capability/mod.rs`, not tried. Whether `read.proposed` or `m.settings`
covers the check before switching off was not tried.
