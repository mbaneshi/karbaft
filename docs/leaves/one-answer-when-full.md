# One answer when a limit is full

The code is in `df25a94a04242d776222112cbd115aa700e4586e`, on top of v0.18.47's join `f608debed`. The files of `claude/steward-docs-1` do not carry it; its history does.

Every full limit now answers 429, the place's own code and `Retry-After` with the real wait. One function gives it: `RateLimiter::full` in `forms.rs`, used by pages directly and by the API through `Problem`. `RateLimiter::take` counts a hit or says how long to wait. The wait is rounded up, so whoever waits that long is let in.

| Place | Before | Now |
|---|---|---|
| Sign-in, sign-in codes, bot, API keys, MCP, buyer sign-in, booking codes | the real wait, each in its own way | the same wait, through the one function |
| Forms, booking send, confirm and cancel, plans, module pages | always 600 | the real wait |
| Visitor and member uploads, webhooks | no wait | the real wait |
| "A code was sent a moment ago" in `api/auth.rs` (not on the list) | no wait | the real wait |
| Studio queue, a document in the chat (`document.busy`, `document.no_room`), `AuthError::Busy`, a member's upload already running | no wait | 5 seconds, because only so many run at once |
| The page counter's beacon | no wait | only the header |

## What a client can notice

- A webhook over its limit gets a problem with the code `rate_limited`. Before, it got the plain words "slow down".
- A buyer's private page still redirects first. The 429 comes when the page is read, and tells what is left by then. The redirect has no header.
- No other code or text changed. No limit's number, key or window changed, and nothing is stored.

## Left as it is

- The host agent's check-in (`fleet/checkin.rs`) answers 401 on its limit, and an existing test expects that.
- `api.too_many_waiting` in `api/keyed.rs` waits for the owner's decision. Nobody knows that wait, so it has no header.
- The 503 of the write turn.

## A question for F

`AuthError::Busy` and a member's upload already running say `rate_limited`, although they are about how many run at once. An existing test expects that code for the upload. Should they say `server.busy`?

## The map

| | Lines | Calls |
|---|---|---|
| Booking | 1,727 to 1,715 | |
| Keys and MCP | 1,438 to 1,416 | |
| Agent and brief | 7,321 to 7,312 | |
| Members and plans | 3,315 to 3,294 | |
| Sign-in and staff | 2,210 to 2,188 | |
| Files | 4,233 to 4,230 | |
| Page builder and look | 18,840 to 18,839 | 244 to 247 |
| Languages | | 69 to 67 |
| Stays: server | 8,158 to 8,182 | |

No `Raises` line. Two numbers went up, and no guard holds either. The page builder's three calls are there because the limiter lives in `forms.rs`, in its row, and three more files now use it. "Stays: server" grew by the shared answer in `problem.rs` and its neighbours.

Room came from code that stood twice: dropping old hits, the page in its second language, the form with what was typed, and bytes as hex.

## Checked

On `df25a94a0`: the whole workspace with `--features mcp,charges,content,channels` (482 groups, none failed, `boundary_ratchet` and `debt_guard` among them), clippy with warnings as errors, fmt, the dashboard build, and `scripts/boundary-check` with `leaves_map`. The new tests check that the wait is there and true; where a test holds the clock, a second earlier is refused and the told wait is let in. No existing expectation changed.

Not run: `scripts/mac-check` and the browser suites. No kernel file changed.
