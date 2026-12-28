# Members and plans: the 49 doors that are left

Session `provision-fixes`, 28 December, on `claude/leave-members-2` (from `1c9149d0b`). The destinations are a proposal; `F` decides.
**Nothing named here is built.**

| Members and plans | Lines | Doors | Calls |
|---|---|---|---|
| `1c9149d0b` | 3,315 | 54 | 18 |
| `claude/leave-members-2` | 3,300 | 49 | 18 |

Five doors closed: the server registers the kernel's entitlement commands itself (`server/entitlements.rs`), which was never
members' work. "Stays: server" goes 7,920 → 7,945; no other row moves.

**When this is joined to a train that has the map:** add `server/entitlements.rs` under "Stays: server" in `LEAVES.md`.

## Where each door's thing ends up

**1. The kernel's "who"** (a member's account, sign-in code and session). If `core/end_user.rs` is the kernel's, these close with
**no name**, by moving its file to "Stays: kernel": `new_token`, `token_hash`, `FixedClock`, `IdGen`, `UuidV7`, `ascii_code`,
`code_hash`, `judge`, `Judged`, `new_code`, `normalize_international` (11 doors, only that file uses them). `to_db`, `begin_write_in`,
`NewEvent`, `append` are also used by `core/plans.rs` and stay until group 3 is settled.

**2. What the shared program then asks of "who"** (needs names):

| Name for | Doors | Guarantee it would hold |
|---|---|---|
| ask a member to sign in by code, and judge the code | `CODE_DIGITS`, `CodeError`, the calls into `end_user` | a code is stored hashed, expires, is rate-counted, and is judged in one place |
| who is signed in on this request | `SubjectResolver`, `Clock` | a subject comes only from a live session; a failed lookup means nobody |

**3. Plans' money** (shared program over the kernel's payments):

| Name for | Doors | Guarantee |
|---|---|---|
| start a payment for a purpose and hear it verified | `Payments`, `NewIntent`, `Purpose`, `Verified`, `MIN_TOPUP_RIAL`, `MAX_TOPUP_RIAL` | the amount is inside the gateway's bounds, the intent and the purchase commit together, a payment is applied once |
| a write transaction with its event | `begin_write_in`, `NewEvent`, `append`, `to_db` | no change without its event, through the one write queue |
| register the two plan commands | `Commands` | closes by registering as a module does; no name of its own |

**4. A page of the site** (needs the frame door F is reading, `module-address-wide.md`): `AppState`, `CurrentUser`, `Problem`,
`base_ctx`, `not_found`, `server_error`, `load_page`, `lang_of`, `t`, `available`, `full`, `Decision`.
Guarantee: the page is drawn in the site's frame and language, and the caller's right is checked before the program's code.

**5. Limits and the origin check** (F's own question, "limits as something an address declares"): `ClientKey`, `RateLimiter`,
`same_origin`. Guarantee: counted once, by the kernel, for every row; a form from elsewhere never reaches the code.

**6. Providers and files** (each a kernel thing a program is handed): `SmsSender`, `CapabilityError`, `EndUsersConfig` (sign-in texts);
`Storage`, `Scope`, `StorageError`, `BlobError`, `MemberLimits` (a member's files). Guarantees: a number is never logged and a send is
metered; a member reaches only their own files, within their cap, and erasing the account erases them.

## Looked at and left

`same_origin` could be laid on in `app.rs` today and the door would close, but the guard would stand away from the routes it
protects. `Decision` could be replaced by `Actor::can`, which would walk past the policy seam. `dates::full`, `lang_of`: a second copy
of each. `Clock`: the resolver has no `Ctx`.
