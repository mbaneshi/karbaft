# The server's state and the page's frame: would cutting either free a row?

**1. No. No cut of `AppState` or of the frame frees a stuck row.** What holds each is a missing door or a decision; `AppState` and the frame's names are at most 7 of a row's doors (Booking 7 of 24, Control room 5 of 20, Members 5 of 47, Dashboard shell 6 of 60).
**2. Cost if cut anyway:** the state, up to 67 files (544 lines name `AppState`, 822 read a field); the frame, 123 call lines in 18 files (fewer if `public.rs` keeps the old names). Neither turns a row to zero.
**3. "The state empties as rows leave" is a third true:** 15 of its 44 fields are read by leaving rows only; the server itself reads the other 29. It still needs no cut first: a row that leaves through an address takes no `AppState`.

Counted on `ddcfa82cf` (the head of `train/3`; not `dev`). Read and counted by script, nothing built.

## How it was counted

- Each file of `crates/server/src` belongs to the row whose list in [`LEAVES.md`](../architecture/LEAVES.md) names it.
- Comments and `#[cfg(test)]` items are cut first; `crates/server/tests` is not counted.
- A field is read where `state.<field>` stands (also `app.`, `s.`, and `self.` where that is the state; checked by hand). Building the state is not a read. A number is a count of reads, not of functions.
- A call is `public::name`, or a name brought in by `use` from `public`, per line outside `public.rs`.
- Only direct reads and calls: a row that calls the frame also depends on what the frame reads, and that is not added to the row. Calls through a method or a macro may be missed (unsure), so the numbers are lower bounds.
- "Rows" are all 15 of `LEAVES.md` with files in the server, not only the eight big ones; "Server" is "Stays: server". Short names: Book, MCP (Keys and MCP), Fleet (Control room), Agent (Agent and brief), Page (Page builder and look), Visits (Visitor numbers), Shell (Dashboard shell).
- The kernel session's answer of 31 December (`claude/f-answers`) says 45 fields in 73 files; without test code this count gives 44 and 67.

## 1. `AppState`'s fields

### Read by no row that leaves (the server's own): 9

| Field | Rows that read it (lines of access) | The server itself |
|---|---|---|
| `registry` | - | 3 |
| `jobs` | - | 2 |
| `inbound` | - | 4 |
| `flash` | - | 2 |
| `beacon_limiter` | - | 1 |
| `audit` | - | 2 |
| `analytics` | - | 4 |
| `bazdid` | - | 5 |
| `readiness` | - | 2 |

### Read by one row (leaves with it, if the server column is empty): 14

| Field | Rows that read it (lines of access) | The server itself |
|---|---|---|
| `bus` | Fleet 1 | 1 |
| `passwords` | Sign-in 4 | - |
| `inbox` | Notices 1 | - |
| `agent` | Agent 4 | 2 |
| `assistant` | Agent 13 | 1 |
| `readers` | Agent 1 | 1 |
| `booking_limiter` | Book 2 | - |
| `booking_limits` | Book 7 | - |
| `login_by_ip` | Sign-in 2 | - |
| `login_by_user` | Sign-in 2 | - |
| `bot_limits` | Agent 1 | - |
| `mcp_limits` | MCP 4 | - |
| `sample_forms` | Packs 1 | - |
| `plans` | Members 4 | - |

### Read by two or three: 10

| Field | Rows that read it (lines of access) | The server itself |
|---|---|---|
| `read_pool` | Fleet 3, Page 6, Shell 2 | 10 |
| `maintenance` | Fleet 2, Agent 2, Files 1 | 7 |
| `entities` | Studio 1, MCP 1 | 5 |
| `changesets` | Agent 4, Page 2 | - |
| `proposals` | MCP 3, Agent 2 | - |
| `intake_limiter` | Book 1, Page 1 | - |
| `payments` | Members 2, Wallet 2 | - |
| `tasks` | Fleet 2, Agent 2, Files 1 | 10 |
| `end_users` | Book 4, Page 2, Members 14 | 2 |
| `phone_codes` | Fleet 1, Sign-in 8, Shell 1 | - |

### Read by four to eight: 4

| Field | Rows that read it (lines of access) | The server itself |
|---|---|---|
| `settings` | Studio 2, Fleet 3, Agent 3, Page 11, Sign-in 3, Lang 4, Packs 1, Shell 5 | 6 |
| `live` | Book 2, Page 5, Members 2, Sign-in 2, Lang 1, Shell 2 | 2 |
| `renderer` | Book 1, Fleet 1, Page 13, Members 3, Packs 1, Shell 1 | 4 |
| `files` | Studio 3, Agent 4, Members 1, Files 29 | 1 |

### Read by nine or more of the 14 rows that read the state at all: 7

| Field | Rows that read it (lines of access) | The server itself |
|---|---|---|
| `pool` | Book 3, Studio 2, MCP 8, Fleet 8, Agent 16, Page 17, Members 19, Sign-in 21, Files 2, Lang 11, Notices 1, Wallet 5, Shell 20 | 26 |
| `config` | Book 4, Studio 2, Fleet 5, Agent 8, Page 1, Members 5, Sign-in 13, Files 3, Lang 1, Wallet 1, Packs 1, Shell 12 | 18 |
| `commands` | Book 5, MCP 3, Fleet 2, Agent 5, Page 9, Members 2, Sign-in 2, Lang 1, Wallet 1 | 16 |
| `policy` | Studio 2, MCP 2, Fleet 3, Agent 9, Page 3, Members 2, Sign-in 2, Files 3, Lang 1, Notices 1, Wallet 2, Shell 5 | 8 |
| `clock` | Book 7, Studio 1, MCP 7, Fleet 12, Agent 14, Page 11, Members 12, Sign-in 9, Files 12, Notices 2, Wallet 2, Shell 4 | 25 |
| `ids` | Book 3, Studio 1, MCP 2, Fleet 3, Agent 6, Page 9, Members 4, Sign-in 1, Files 1, Notices 2, Wallet 2, Shell 2 | 10 |
| `modules` | Book 8, Studio 3, MCP 13, Fleet 2, Agent 5, Page 6, Members 2, Wallet 2, Shell 12 | 32 |

## By row

'Of them no one else reads' is what the row could take with it. It is an upper bound: some stay as the host's wiring even then (`payments`, by `rows-next.md`).

| Row | Fields it reads | Of them no one else reads | Names of `public.rs` it uses | Those plus `AppState`, against the row's doors in `LEAVES.md` |
|---|---|---|---|---|
| Booking | 12 | `booking_limiter`, `booking_limits` | 6 | 7 of 24 |
| Studio | 9 | - | 0 | 1 of 14 |
| Keys and MCP | 9 | `mcp_limits` | 0 | 1 of 16 |
| Control room | 14 | - | 4 | 5 of 20 |
| Agent and brief | 17 | `bot_limits` | 3 | 4 of 77 |
| Page builder and look | 14 | - | (its own file) | 1 of 82 |
| Visitor numbers | 0 | - | 0 | 0 of 3 |
| Members and plans | 13 | `plans` | 4 | 5 of 47 |
| Sign-in and staff | 12 | `passwords`, `login_by_ip`, `login_by_user` | 0 | 1 of 37 |
| Files | 8 | - | 0 | 1 of 28 |
| Languages | 6 | - | 2 | 3 of 26 |
| Notices and inbox | 5 | `inbox` | 0 | 1 of 11 |
| Wallet's shop front | 8 | - | 0 | 1 of 21 |
| Packs and samples | 4 | `sample_forms` | 2 | 3 of 9 |
| Dashboard shell | 11 | - | 5 | 6 of 60 |

## 2. The page's frame: `public.rs`

22 names are called from outside the file (a few are types or constants, not functions):

| Item of `public.rs` | Rows that call it (call lines) |
|---|---|
| `server_error` | Book 7, Fleet 3, Page 8, Members 13, Packs 2, Shell 1, Server 14 |
| `base_ctx` | Book 2, Fleet 1, Page 1, Members 3, Shell 1, Server 3 |
| `FormState` | Book 1, Agent 1, Page 5, Server 3 |
| `not_found` | Fleet 2, Members 3, Shell 1, Server 16 |
| `base_ctx_in` | Book 1, Packs 1, Server 2 |
| `load_page` | Book 1, Page 2, Members 1 |
| `FORM_WIDE_ERROR` | Book 1, Page 1 |
| `counted` | Shell 1, Server 2 |
| `fallback` | Fleet 1, Server 1 |
| `render_page` | Agent 1, Page 3 |
| `SOURCE_READ_LIMIT` | Shell 1 |
| `base_ctx_drafts` | Page 1 |
| `business_contact` | Server 1 |
| `load_page_by_id` | Agent 2 |
| `nav_pages` | Page 1 |
| `newest_first` | Lang 1 |
| `newest_published_on` | Page 1 |
| `public_router` | Server 1 |
| `render_page_drafts` | Page 1 |
| `render_page_in` | Page 2 |
| `sort_newest` | Lang 1 |
| `static_etag` | Server 1 |

The other 43 functions are called only inside `public.rs`, so by "Page builder and look" alone (routes included): `old_address`, `answered`, `old_address_or`, `alias_served`, `without_trailing_slash`, `ok_html`, `theme`, `base_ctx_with`, `chrome`, `menu_items`, `render_slot`, `render_chrome`, `without_privacy_links`, `to_privacy`, `not_found_in`, `menu_pages`, `privacy_published`, `published_pages`, `bound_data`, `render_node`, `render_container`, `render_block`, `first_picture_eager`, `with_banner`, `home`, `home_inner`, `page_by_slug`, `lang_page`, `lang_inner`, `date_key`, `has_published_post`, `published_post_on`, `parse_published`, `published_posts`, `published_posts_on`, `blog`, `blog_inner`, `blog_post`, `blog_post_inner`, `lang_blog`, `lang_blog_post`, `lang_blog_inner`, `static_file`.

The other direction, the frame calling a row: `booking::routes`, `booking::with_lang` and `booking::block_view` (Booking); `fleet::demo_routes` (Control room); `whats_new::whats_new` (Dashboard shell); `api::visits::count` (server); `language::*` (Languages).

## What is stuck, and why a cut does not help

From `docs/handover/row-*.md` on the `claude/*` branches. Those pages were read on other trees than this one, and what was built since is not checked here.

| Row | What it waits for | Would a cut help? |
|---|---|---|
| Booking | limits, a form's body, sending a code, and a module's block drawn inside a page with the visitor's choices (`row-booking.md`) | No. The one tie to the frame runs from `public.rs` to `block_view`; it needs a new way in, not a split. Its frame calls are answered by a module's page address |
| Members and plans | a hook for what a paid intent grants, an answer that sets the session cookie, a page for a signed-in customer (`row-members-and-plans.md`) | No |
| Sign-in and staff | nothing: F ruled after that page that it stays (`claude/f-answers`, 06:06 UTC) | No |
| Control room | network code handed over by the host, job and check-in doors (`row-control-room.md`) | No |
| Keys and MCP | about six doors more than listed (`row-mcp.md`) | No |
| Dashboard shell | named reads, the config handed over, every module's owner steps (`row-dashboard-shell.md`) | No. `whats_new` uses the frame, which a page address already gives |
| Page builder: forms, `phone_ui`, `pages_cli` | the drawing to move first; the tree; a way for a tool to run beside the server (`row-page-builder*.md`, `row-settings-library.md`) | Not alone. `pages_cli` takes `AppState`; passing it the parts it reads is a change to that one file, not a cut of the state, and it still waits for the tree |
| Notices and wallet | the kernel itself sends the owner's notice; commands that read and settle (`rows-notices-wallet.md`) | No |

Studio, Languages, Files, Packs and Agent: I read no page naming what stops them now, so I say nothing of their blockers; the door counts above still stand.

Visitor numbers reads no field of the state, and its own page reports it at 0 lines and 0 doors on `claude/row-visitor-numbers` with no cut first. Its two fields (`analytics`, `bazdid`) stay: the server counts and flushes with them.

## For the question put to the kernel session

The reviewer's cut would move code and free nothing that is stuck. The answer "no" holds. Its reason holds in part: the state shrinks by at most 15 fields of 44 as rows leave, so a smaller state for the server itself is a separate wish, to be judged on its own after the rows are out.

## Next missing door, row by row (code of every `claude/*` head, 31 December, about 07:20 UTC)

| Row | Next missing door | On the closed list? | Who builds it | What then moves |
|---|---|---|---|---|
| Booking | `Answer::Go` and a page's `status`; later the block inside a page | yes (the block: §2) | nobody seen (`row-booking.md`: asked of k1) | done and ticket pages, about 230 lines, with `req.t` and the site's name |
| Keys and MCP | `Who::Key`, `Takes::Bytes`, `Refuse::Said`, the agent's door | yes | `mcp`, `claude/tender-tesla-k25k7k-mcp-move` | MCP about 650, with keys 1,453 |
| Control room | none new for step 1: the host hands over the network code | yes (§4) | `steward worker 3` (`NOW.md`); crates on `claude/row-fleet-network` | settings, domain check, transport: about 690 |
| Members and plans | a hook for what a paid intent grants | no SDK name (F, 05:56) | nobody seen (row: `contract-crate`, after "who") | plans can then leave; lines not counted |
| Dashboard shell | none for onboarding's steps to their owners | - | `contract-file`, `claude/row-shell-2` | part of 526; `whats_new` (110) goes with `karb-public`, nobody seen |
| Page builder and look | no door first: the page tree under the kernel | F's yes (05:12) | `engine-spec` | the tree, 5,320; the drawing and forms after |
| Notices; wallet | the whole inbox as a read; the wallet's reads | yes | inbox: nobody seen; wallet: `provision-fixes` (not begun, 07:15) | about 83 lines; `status`, `ledger`, `may_spend` |
| Sign-in and staff | none: it stays (F, 06:06) | - | - | nothing |
