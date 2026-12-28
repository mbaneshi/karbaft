# The 29 other one-module files: what holds each (2026-12-28)

From each file's imports, setup and addresses; not every test was read. None was moved or run for this.

**Kinds.** *name*: only a test-only name is missing. *commands*: boots the whole server only to run the module's commands or call `/v1`; the code under test is the module's. *server code*: the module's own code is in `crates/server`. *page*: the server draws the page under test. *files*: reads files of the repository.

| file | tests | kind | what holds it |
|---|---|---|---|
| `channels_retention` | 2 | name | `retention::sweep` |
| `crm_direct_channels` | 6 | name | already on `TestSite`; builds a context at a fixed time with `karb_core::clock::FixedClock`, which `core::sdk` does not give |
| `charges` | 1 | commands | log in and `POST /v1/commands` |
| `content_job_only` | 1 | commands | the same |
| `faq_module` | 2 | commands | `/v1/modules`, `/v1/entities`, `/v1/agent/tools` |
| `crm_module` | 6 | commands | `/v1`, and one retention sweep |
| `client_notice` | 7 | commands | booted server, `/v1` |
| `client_loop` | 1 | commands | booted from a config file |
| `content_plan` | 5 | commands | booted server, commands only |
| `content_publish` | 2 | commands | the server's job runner |
| `channels_proposal` | 2 | commands | the engine's approvals |
| `fleet` | 27 | server code | `crates/server/src/fleet/` (the poller) and its API |
| `fleet_checkin` | 13 | server code | the same folder (check-in) |
| `fleet_jobs` | 39 | server code | the same folder (job follower), pack apply |
| `fleet_demos` | 23 | server code | the same folder; its public `/demo` pages |
| `mcp_door` | 15 | server code | `crates/server/src/api/mcp.rs` |
| `studio_api` | 11 | server code | `crates/server/src/api/studio.rs` and storage |
| `studio_queue` | 1 | server code | the server's drawing queue |
| `content_delivery` | 2 | server code | `karb_server::content_deliver` |
| `offer` | 11 | page | the offer's public page |
| `demo_link` | 10 | page | `/d/<tag>` |
| `empty_shop` | 3 | page | shop sections on public pages |
| `shop_order_path` | 29 | page | checkout and order pages |
| `licenses_pages` | 6 | page | list, detail and sitemap |
| `seo_head` | 13 | page | the head of public pages |
| `redirects` | 9 | page | public addresses |
| `aliases` | 5 | page | public addresses |
| `forms` | 26 | page | the lead form's public routes |
| `client_templates` | 4 | files | reads `packs/` and `karb_server::sample_text` |

| kind | files | tests | share |
|---|---|---|---|
| server code | 8 | 131 | 46 % |
| page | 9 | 112 | 40 % |
| commands | 9 | 27 | 10 % |
| name | 2 | 8 | 3 % |
| files | 1 | 4 | 1 % |
| all | 29 | 282 | |

**No kind carries more than half, so no helper is sketched.** `fleet`'s 102 tests are not of the `/v1` kind: they test code that lives in the server (`src/fleet/`, about 2,400 lines), so no test helper frees them. Server code and pages together are 243 of 282 tests (86 %): for those the code has to move before the tests can.
