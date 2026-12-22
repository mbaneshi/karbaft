# Issue #804 (operator home), Step 1: A Read-Only Home Screen for the Operator, Drawn from a Screen Document, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**The kernel does not change.** Nothing under `crates/core` is touched: no `core-change` label, no claim file under `crates/core/line-budget/`, no migration. No block is cut. What the four blocks need beyond today's code is data under `crates/server` (four declared reads, five view Definitions) and dashboard code. If a step seems to need a kernel line, stop that step and report it.

**Three findings from the code that shape this plan. Read them first.**

1. **A view type reads exactly one read.** `crates/core/src/view.rs`: `ViewDecl.reads` is one optional name, and `bind_check` refuses with `bind.source` any `bind.from` that is not that name. Today every view that shows a fact (`stat-card`, `report-panel`, the three charts) reads `bazdid.overview`, and every records view (`data-table`, `list-detail`, `entity-form`) reads `daftar.browse` or `daftar.row`. So "a stat card over the wallet" or "a data table over the inbox" cannot pass `check_view` today, whoever fetches the data. Without a kernel change, each new read needs a view type of its own. The clean form (a view Definition that may name several reads) is a kernel change and is not taken here; it is named in H1 and in "What step 1 leaves ready".
2. **"Money and usage" is this site's own wallet.** The only routes that exist are `GET /v1/wallet` and `GET /v1/ai/invocations` of the site the dashboard runs on. No route serves the money of the customer sites to the control room. Step 1 shows the operator site's wallet and says so on the screen's record; it does not show the business's income.
3. **Step 2 will meet two things that are not there yet.** `check_view` refuses `on` on every view node, so an action inside a document needs either a kernel change or the route handing a command runner with the read's answer. And of step 2's three actions, "send a setup link again" is not a command on `dev`: it is in the open pull requests #797 (reissue an owner's unused setup link), #799 (the agent's relink verb) and #801 (send the setup link again from the demo page).

**Goal:** On the operator's site, a person who holds `fleet:read` opens the dashboard and sees one read-only screen with four blocks, each over data an existing route already serves: what waits for a decision (`GET /v1/inbox`), every host and site with its state and last check (`GET /v1/fleet/status`), site requests in progress (`GET /v1/entities/{type}` for `fleet_site_request`), and money and usage (`GET /v1/wallet`). Each block links to its full screen. The screen is a view document checked by `crates/server/tests/screens.rs` like the two that exist. On a customer's site nothing is offered and nothing a person sees changes.

**Architecture:** The screen is `web/dashboard/src/lib/screens/operator-home.json` (with an English twin): a `view-stack` of four `view-section` nodes, each holding one block view bound to one declared read. Four reads are declared in `crates/server/src/views.rs` as names for routes that exist. Five view Definitions are added as data under `crates/server/src/views/`: the layout view `view-section` (a visible heading and a link to the full screen), three list views that share one component and one set of props (`inbox-list`, `host-list`, `request-list`) and `wallet-figures`. The dashboard turns each route's answer into its read's item with one pure function per read (as `bazdidItem` does), and `apiReads` gains the four reads. The route keeps only the frame: who may see the screen, the header, a refresh button. `ViewTree` draws the content, and `ViewNode` draws each block's waiting and failed state as it does today. The home address `/` draws the operator home in place of the site overview when the site is the control room and the person holds `fleet:read`; the site overview keeps an address of its own.

**Tech Stack:** SvelteKit 2 with Svelte 5 runes, vitest with jsdom and `@testing-library/svelte`, Playwright 1.66; Rust 2024 for data files, one field list and three test files. No new dependency.

**Spec:** issue #804 (operator home) is the brief. ADR 0047 (`docs/adr/0047-views.md`), `docs/adr/0670-screens-on-the-tree.md`, the stage 6b-2 plan `docs/superpowers/plans/2026-12-22-ui-primitives-stage6b2-screens.md` (Z1 to Z14), FD-24 (three boxes: this screen is the control room), FD-27 (every block is a catalog entry).
**Status:** a plan for the founder's eye. The decisions H1 to H19 below are defaults. The three decisions the issue leaves to the founder are listed separately with the issue's defaults.
**Branch:** `feat/804-operator-home`, base `dev`, one pull request into `dev` saying `Part of #804`.
**Code read:** the worktree of this branch at `4bdbcc51`, which is `origin/dev` on 2026-12-22. Reading and `grep` only; nothing compiled, nothing run.

## The pull request

| Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|
| `feat/804-operator-home` | `dev` | Four declared reads; five view Definitions with their components, renderers and catalog entries; one function per read that makes its item; four more reads in `apiReads`; the screen document and its English twin; the frame, the gate and three addresses (`/`, `/control`, `/overview`); a server test of who may read; unit and browser tests; 28 new baselines; one decision record | On the control room, for a holder of `fleet:read`: `/` draws the operator home and the site overview moves to `/overview`. Everywhere else: nothing a person sees. `GET /v1/views` lists five more Definitions and four more reads (descriptions only) | None: no label |

Opened as a draft. Box (FD-24): control room; it lives in the operator's own site and reads other sites only through what `GET /v1/fleet/status` already holds.

## Global Constraints

- **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (body files under the scratch directory or `.claude-drafts/`). If the base moves, report it; do not rebase a pushed branch. Never add the `core-change` label (this part needs none).
- **No kernel change.** `git diff --name-only origin/dev...HEAD -- crates/core` prints nothing at every commit.
- **No new door to data.** No route is added or changed. A read is a name for a route that exists; each route keeps its own permission check. The dashboard asks none of the four reads until the gate has passed.
- **Nothing visible changes off the control room, and no existing baseline moves.** Without `--update-snapshots`, every PNG that exists under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/` passes with its file untouched. `src/routes/+page.svelte` of today becomes `src/routes/SiteOverview.svelte` with the same bytes.
- **A baseline is only ever written by the project `chromium`.** A new baseline is made by deleting the file first (when one exists) and running with `--update-snapshots`, which `scripts/e2e-docker.sh` pins to `--project=chromium`.
- **No regex over `innerHTML` or markup anywhere, tests included.** Two drawings are compared with `web/dashboard/src/lib/testing/drawing.ts` (`drawing`, `settle`).
- **Personal data.** A block shows no more than the screen it gathers from. A site request's phone and city never leave the function that makes the read's item. An inbox summary can be a visitor's or a model's text: it is drawn as text only.
- **The repository is public.** Commits and the pull request state what the product guarantees and which test proves it, never a weakness.
- **Words.** Persian first, right to left, Jalali dates. Dashboard wording goes in `web/dashboard/src/lib/messages/*` with its English counterpart; the document's own words have an English twin.
- Local runs: `export CARGO_BUILD_JOBS=3`; one cargo target folder for this worktree alone (`a `CARGO_TARGET_DIR` of this worktree's own`); `df -h /` before any command that compiles Rust and **stop under 40 GB free** (found on 2026-12-22: 98 GB free); sums in `python3 -I -c`, never `bc`; `pnpm`, never `npm`; `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test (the worktree has no `node_modules` yet). Docker e2e one at a time, under the lock, as one shell command: `until /bin/mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap '/bin/rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; /bin/rmdir ~/.local/share/karbaft-ops/e2e.lock`. Below, "under the lock" means exactly that form. The Docker volume `karb-e2e-target` is shared: if the site-suite build fails on code that is not in this branch, run it from a fresh copy of the committed tree.
- Test passwords are built from the process id and the clock (as `password()` in `crates/server/tests/views.rs`).
- zsh is the shell: quote globs, use absolute paths. Plain English in comments and documents, no em dashes.

## Review Focus

1. **Who gets the screen** (Tasks 1, 8): the gate is `control_room === true` and `fleet:read`; nothing is asked before it passes; the server refuses each read on its own.
2. **Off the control room nothing differs** (Tasks 8, 9): `SiteOverview.svelte` is today's `+page.svelte` byte for byte; `overview.spec.ts`, `frame.spec.ts` and `fleet-requests.spec.ts` pass unrefreshed.
3. **Facts only through paths** (Task 7): every row and figure is `{{item.<field>}}` into its read; the document has no argument.
4. **No more personal data** (Task 6): the request rows hold a site name, a business name, a state and a date, and nothing else of the record.
5. **One read, one request** (Tasks 6, 7): each read is bound by one node, so each route is called once per drawing.
6. **The five new catalog entries pass the conformance suite** (Task 5): gallery and tree drawings are the same nodes and the same pictures.

## The finding in full: one view type, one read

`check_view` accepts a `bind` only when `bind.from` is the read the node's Definition names (`view.rs: bind_check`, the arm `(Some(r), _) => match read(r).filter(|_| *r == bind.from)`). A path (`{{item.x}}`) is accepted only on an `x-fact` prop of a node that binds a scalar read with declared fields. A layout view may bind, but only a public source (what any visitor of the site sees), never a dashboard read. An argument of a screen document never fills a fact (`screens.rs: an_argument_names_a_filter_or_a_prop_that_is_not_a_fact`).

So the sentence in issue #804 (operator home) that "a new screen is data, not hand-written markup" holds today only for a screen whose facts are Bazdid's overview or a Daftar table. For any other route, three ways exist:

| Way | What it costs | Taken |
|---|---|---|
| (a) A view Definition per new read, as data under `crates/server/src/views/`, with a renderer and a catalog entry | Five Definitions here. Three of them have the same props, because they differ only in what they read | **Yes** (H1) |
| (b) Let a view Definition name several reads (`reads` as a list in `ViewDecl`, `bind_check`, the Definition's served form, the dashboard's `ViewDefinition`) | About 20 kernel lines, the founder's `core-change` label, and an eye on #805 (the assistant answers with views, stage 6b-3), which edits the same file | No: the brief rules a kernel change out |
| (c) Show only what Daftar already lists (`data-table` over `daftar.browse`) | No Definition and no read, but only site requests and registered customer sites are tables; the inbox, the hosts' state and the wallet are not. The request table would also show every column, a masked phone cell, no state filter and no newest-first order | No |

## Decisions this plan takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `dev`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| H1 | How four blocks over four routes pass `check_view` | **(a)** Four declared reads and five view Definitions under `crates/server` (not kernel) | (b) A kernel change: a view may name several reads. (c) Daftar tables only | (b) is ruled out by the brief and needs the founder's label; (c) cannot show three of the four blocks |
| H2 | Who reads the data | **(a)** The tree, through `apiReads`: four more reads there, each the route that already serves it | (b) The route reads and hands a provider made of what it loaded (`givenReads`, Z1 of the stage 6b-2 plan) | See "How the screen gets its data". Z1 chose the route because several views shared one read and the screen had one whole-screen state. Here each block is one node over its own read, and one failing read must not blank the other three |
| H3 | The shape of a block | **(a)** A new layout view `view-section` (a visible level 2 heading and an optional link to the full screen) that holds one block view | (b) Each block view carries its own title and link | The heading and the "see all" link are the same for every block, need no read, and steps 2 and 3 reuse them. A layout view has no read, so finding 1 does not bite it |
| H4 | The three list blocks | **(a)** One component `StatusList` and three view types with the same props (`inbox-list`, `host-list`, `request-list`), each bound to its own read. The rows are made by the dashboard from the route's answer, with the words of the message files | (b) Three components made for purpose. (c) `data-table` over Daftar for site requests | The three blocks are the same thing to the eye: a short list of rows, each with a name, a second line, a state and a time. (b) is three times the markup. (c): see the table above. When a view may name several reads, the three types fold into one with no change to the component |
| H5 | The money block | **(a)** One view `wallet-figures` bound to `wallet.status`; its component draws the figures as stat cards in a grid | (b) A copy of `stat-card` bound to the wallet, three times in a `view-grid` | (b) would copy the stat card's whole Definition for another read. (a) is one small entry that says what it is |
| H6 | Which site requests are "in progress" | **(a)** States `requested`, `accepted`, `provisioning`, `suspending`, `resuming` and `link_failed`, and a `failed` one for seven days after its last change. A `requested` one comes first (it waits for the operator's accept) | (b) Every request, as the full screen lists them. (c) Leave `failed` out | `ready` and `suspended` are settled. A failure is news for a few days and then noise. The fleet module registers no inbox source, so a request that waits for accept is not in the inbox: it must be first here |
| H7 | The hosts and sites block | **(a)** Every host as a row (its state, its last report as an age, how many sites and how many are not ready), then every site as a row, the ones that are not ready first, cut at 12 rows with "and N more" | (b) Every site always. (c) Hosts only | The issue asks for every site and host; a fleet of fifty demos must still read on a phone. The cut is a prop of the node (`limit`), so it is a one-word change |
| H8 | Who sees the screen | **(a)** `control_room === true` in `GET /v1/site/info` and `fleet:read` in the person's permissions. A block whose own read refuses the person (no `wallet:read`, no `fleet_site_request:read`) shows the route's Persian refusal in its place; the other blocks draw | (b) Ask for all three permissions before showing anything | There is no single "control-room permission" in the code. `fleet:read` is what `GET /v1/fleet/status` and the menu entry «سایت‌های مشتری» ask. Today only the owner (`*:*`) uses the control room, so (a) and (b) show the same; (a) does not hide the screen from a later role that may see servers but not money |
| H9 | Where it lives | **(a)** At `/`, in place of the site overview, on the control room for a holder of `fleet:read`. The site overview keeps its bytes and gets the address `/overview` with a menu entry under «تنظیمات و ابزار» and a link in the operator home's header. The operator home also has a permanent address `/control` | (b) Only at `/control` with a menu entry, `/` unchanged. (c) `/` sends the operator to `/control` | The issue's default is the first screen after sign-in, and a signed-in session opens `/`, not the sign-in page. Drawing in place has no jump between addresses. `/control` exists so that turning the default off is one line |
| H10 | The state on merge | **(a)** On: `OPERATOR_HOME_FIRST = true` (the issue's default) | (b) Off on merge: the screen is at `/control` with a menu entry, `/` is today's; one line turns it on after the founder has looked (what stage 6b-2 did with its switches) | The founder asked for this screen and the issue names this default. The screen is read-only and the old home is one click away. If he prefers to look first, (b) is the same code with one word changed |
| H11 | A `TREE_SCREENS` switch | **(a)** None. `operator-home` is in `SCREENS` and not in `TREE_SCREENS` | (b) An entry, off on merge | That switch chooses between a route's own markup and its document. This screen has no other drawing. What can be turned off is where it shows (H10) |
| H12 | Waiting, failed and retry | **(a)** Per block, by `ViewNode` as built in stage 6b-1: three grey lines while a read is pending, the kit's error panel with the route's Persian message when it fails. The header has one button «تازه‌سازی» that reads all four again | (b) One waiting and one failed state for the whole screen (the frame of #805 (the assistant answers with views, stage 6b-3)) | Today's home says why: "each section loads on its own, so one failing endpoint never blanks the page". (b) is right for an answer in a conversation, not for four independent blocks |
| H13 | Words | **(a)** The document holds the four titles, the four link labels and the empty-state words, with an English twin. A row's words (a state's name, an age, a source's name) come from the message files through the function that makes the item | (b) Message keys in the document | Z3 of the stage 6b-2 plan; the Bazdid read already carries words this way (`trend.label`) |
| H14 | Where the reads and Definitions are installed | **(a)** On every site, as today's (`views::install` at boot): `GET /v1/views` then lists them everywhere as descriptions | (b) Only when the site has `[control_room]` | (b) makes the served list differ per site, and the dashboard's renderer list, its catalog test and `e2e/fixtures/views.json` are one list. A description names a route; `GET /v1/fleet/status` still answers 404 off the control room |
| H15 | Where the server's permission test lives | **(a)** A new file `crates/server/tests/operator_home.rs`, no feature gate, in every CI leg | (b) Inside `fleet.rs`, `wallet_api.rs`, `inbox_api.rs` | One file states the screen's guarantee in one place. The fleet module is compiled into every build (`crates/modules/all/src/lib.rs` pushes it with no feature), so no gate is needed |
| H16 | A decision record | **(a)** `docs/adr/0804-operator-home.md`, two-way, no row added to `docs/adr/README.md` | (b) None | Records are numbered by issue since 2026-12-22 and the release pull request writes the rows. H1, H2, H8 and H9 are decisions no record holds |
| H17 | Catalog versions | **(a)** The five new entries start at `1.0.0`; no existing entry is bumped | (b) Bump `view-stack` | No existing drawing or behaviour changes |
| H18 | Baselines | **(a)** 20 for the five gallery pages (360 and 1280, light and dark) and 8 for the screen (loaded and empty, at the same four) | (b) Only the loaded screen | The empty state is what a new control room shows on its first day |
| H19 | What "money and usage" shows | **(a)** Three figures of this site's wallet: available (`available_rial`), held (`held_rial`) and spent so far (the sum of `totals[].spent_rial`, with the sum of `totals[].uses` under it); in free mode the usage screen's own notice | (b) Add this month's spend from `GET /v1/overview` | (b) is a second read behind `site:status`; it can be a later block |

## The three decisions issue #804 (operator home) leaves to the founder

| Question | The issue's default | What this plan does with it |
|---|---|---|
| Lift the hold on #378 (server dashboard) and #377 (sales loop) for these slices | Yes, for these slices only | Builds only step 1. The open pull request #818 (the sales loop and the server dashboard come off hold, FD-59) records the founder's yes for both; if it merges, this question is settled |
| What the screen opens on | Waiting decisions first, then sites and hosts | The document's order: waiting decisions, hosts and sites, site requests, money. On a phone they stand in that order; from the tablet width up they are two rows of two. A change is a reorder of four nodes in two JSON files |
| Where it lives | The first screen of the operator's site after sign-in | H9 and H10. To switch back: set `OPERATOR_HOME_FIRST` to `false` in `web/dashboard/src/routes/control/gate.ts` |

## The four blocks

| Block | Route that serves it today, and its own permission | Fields read from the answer | Catalog view | Empty | "See all" |
|---|---|---|---|---|---|
| What waits for a decision | `GET /v1/inbox` (`api/inbox.rs`); signed in, and each source lists only what the person may read | `items[].source`, `.id`, `.summary`, `.created_at`, `.detail.provenance`; `failed[]` | `inbox-list` in a `view-section` | «چیزی منتظر تصمیم شما نیست.» with «هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید.» (today's `INBOX.empty`, `INBOX.emptyText`). Not shown when a source failed to answer: then the line `INBOX.partial` shows | `/inbox`, link text `INBOX.title` «صندوق تأیید» |
| Every host and site, its state and last check | `GET /v1/fleet/status` (`api/fleet.rs`); `fleet:read`, and 404 off the control room | `stale_after_secs`; `hosts[].host_id`, `.received_at`, `.ok`, `.error`, `.last_ok_at`, `.report.sites[].site`, `.domain`, `.ready` | `host-list` in a `view-section` | «هنوز سروری گزارش نداده است.» with «وقتی نخستین سرور گزارش بدهد، این‌جا نشان داده می‌شود.» (today's `FLEET.empty`, `FLEET.emptyText`) | `/fleet`, link text `FLEET.nav` «سایت‌های مشتری» |
| Site requests in progress | `GET /v1/entities/{type}` with `fleet_site_request`, as `listSiteRequests()` asks it (`sort=updated_at&desc=true&limit=100`); `fleet_site_request:read` | `items[].id`, `.updated_at`, `.data.site`, `.data.business_name`, `.data.state` | `request-list` in a `view-section` | «درخواستی در جریان نیست.» with «درخواست‌های آماده و متوقف در «ساخت دمو» هستند.» (new words) | `/fleet/requests`, link text `REQUESTS.nav` «ساخت دمو» |
| Money and usage | `GET /v1/wallet` (`api/wallet.rs`); `wallet:read` | `mode`, `available_rial`, `held_rial`, `totals[].spent_rial`, `totals[].uses` | `wallet-figures` in a `view-section` | No empty state: the three figures always show. In free mode the line `USAGE.freeMode` shows under them | `/usage`, link text `USAGE.nav` «گزارش مصرف» |

**What a row holds.** The dashboard makes every row; the component only draws it.

- Inbox: the row's name is `summary` (as text), its second line is the source's name (`INBOX.sources[source]`, or the source's own name), its time is `jalali(created_at)`, and it carries the state `INBOX.untrusted` in the warning tone when `detail.provenance` is `untrusted`, as the inbox card marks it. The route's order is kept; five rows show, and the rest is a count.
- Hosts: the name is `host_id`, left to right. The state is `FLEET.errorLabel(errorKind(error))` in the danger tone when the last poll failed, `FLEET.silent` in the warning tone when no healthy report came within `stale_after_secs` (the fleet screen's `silence`), «سالم» in the success tone otherwise, and «بدون گزارش» when the poller has not reached the host yet. The second line is how many sites it reported and how many are not ready. The time is the age of `received_at` (`ageText`).
- Sites: the name is `domain`, left to right; the second line is its host; the state is `FLEET.statusUp` or `FLEET.statusDown`, or «نامعلوم» in the neutral tone when its host is failing or silent (the fleet screen dims these); the time is its host's.
- Requests: the name is `data.site`, left to right; the second line is `data.business_name`; the state is `REQUESTS.states[state]` in `stateTone(state)`; the time is `jalali(updated_at)`. `data.phone` and `data.city` are not copied.
- Figures: `USAGE.available`, `USAGE.held` and «مصرف تا امروز», each in rial through the stat card's `format: 'rial'` with no comparison.

## How the screen gets its data (H2)

| What is needed | (a) The tree reads through `apiReads` (default) | (b) The route reads, `givenReads` (Z1) |
|---|---|---|
| New declared reads in `crates/server/src/views.rs` | 4 | 4 (a node's `bind.from` must still name a declared read) |
| New view Definitions | 5 | 5 (finding 1 holds whoever fetches) |
| Lines in `apiReads.ts` | About 25 | 0 |
| One function per read that makes its item | 4, about 150 lines in a new file | The same 4 |
| New provider code | None | `givenReads` holds one item and one records source. It would need an answer per read name and a way to say "this read failed", about 40 lines, plus about 60 lines of state in the route |
| Waiting and failed per block | `ViewNode` as built | To be built |
| Requests per drawing | 4, one per read, because each read is bound by one node (a test holds it) | 4 |

Recommended: (a). It is the first screen that uses `apiReads`, which stage 6b-1 built for exactly this. The route still decides who may see the screen, and no read is asked before that.

## Who sees it

- **The gate** (`web/dashboard/src/routes/control/gate.ts`): `operator()` asks `siteInfo()`; when `control_room` is not `true` it answers no without asking anything else; otherwise it asks `me()` and answers `allowed(perms, 'fleet:read')`. Any failure answers no.
- **The server**, unchanged: `GET /v1/fleet/status` is 401 signed out, 404 off the control room and 403 without `fleet:read` (tests exist: `fleet.rs: fleet_status_requires_login`, `fleet_status_is_404_off_the_control_room`). `GET /v1/entities/fleet_site_request` is 403 without `fleet_site_request:read`. `GET /v1/wallet` is 403 without `wallet:read` (`wallet_api.rs: wallet_is_forbidden_without_permission`). `GET /v1/inbox` answers an empty list to a person who may read none of its sources (`inbox_api.rs`).
- **What is exact about "nothing on a customer's site":** the screen is not offered there, its menu entries are not there, and the one read that crosses sites (`fleet.status`) is a 404 there. The inbox, the wallet and the entity list are each site's own data and stay served on every site to whoever holds their permission, as today.
- **Tests:** `crates/server/tests/operator_home.rs` (Task 1) and `web/dashboard/src/routes/home.test.ts` (Task 8), listed under "Contracts and their tests".
- **Personal data:** the inbox block shows a summary, a source and a date (the inbox shows these and more); the hosts block shows host names, domains, states and ages (the fleet screen shows these and more); the requests block shows a site name, a business name, a state and a date (the requests screen shows these and the city, never the phone); the money block shows three sums (the usage screen shows the ledger). A test fails if a request's phone or city reaches the item.

## Where it lives (H9, H10)

- **For the operator today:** `/admin/` shows the site overview of the operator's own site (health, version, backup, migration, follow-ups, the funnel, services, money and visits). **After:** `/admin/` shows the operator home. The site overview is at `/admin/overview`, reached from the header link «وضعیت همین سایت» and from a menu entry of the same name under «تنظیمات و ابزار». Nothing on it changes. `/admin/control` draws the operator home too and has no menu entry while the default is on.
- **For a customer's site:** nothing a person sees. `/` draws the same overview from the same file. Its sections start loading after `GET /v1/site/info` has answered (one small request more on that page). No menu entry is added. `/overview` and `/control` exist as addresses of the app: the first draws the same overview, the second says the screen is not here and asks none of the four reads.
- **To switch back:** set `OPERATOR_HOME_FIRST` to `false`. Then `/` draws the site overview on every site with no wait at all, the entry «وضعیت همین سایت» goes, and the operator home is at `/control` with the menu entry «اتاق کنترل» under «کارگاه کاربافت».

## The screen document

`web/dashboard/src/lib/screens/operator-home.json`. Every node carries `props`; there is no argument.

```json
{
  "screen": "operator-home",
  "arguments": {},
  "root": {
    "id": "", "type": "view", "props": {},
    "children": [
      { "id": "blocks", "type": "view-stack", "props": { "gap": "l" },
        "children": [
          { "id": "first", "type": "view-stack", "props": { "gap": "l", "direction": "row-from-tablet" },
            "children": [
              { "id": "waiting", "type": "view-section",
                "props": { "title": "منتظر تصمیم", "href": "/inbox", "more": "صندوق تأیید" },
                "children": [
                  { "id": "waiting-list", "type": "inbox-list",
                    "props": { "rows": "{{item.rows}}", "count": "{{item.count}}", "note": "{{item.note}}", "limit": 5,
                               "emptyTitle": "چیزی منتظر تصمیم شما نیست.",
                               "emptyText": "هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید." },
                    "bind": { "from": "inbox.waiting" } } ] },
              { "id": "fleet", "type": "view-section",
                "props": { "title": "سرورها و سایت‌ها", "href": "/fleet", "more": "سایت‌های مشتری" },
                "children": [
                  { "id": "fleet-list", "type": "host-list",
                    "props": { "rows": "{{item.rows}}", "count": "{{item.count}}", "limit": 12,
                               "emptyTitle": "هنوز سروری گزارش نداده است.",
                               "emptyText": "وقتی نخستین سرور گزارش بدهد، این‌جا نشان داده می‌شود." },
                    "bind": { "from": "fleet.status" } } ] } ] },
          { "id": "second", "type": "view-stack", "props": { "gap": "l", "direction": "row-from-tablet" },
            "children": [
              { "id": "requests", "type": "view-section",
                "props": { "title": "درخواست‌های در جریان", "href": "/fleet/requests", "more": "ساخت دمو" },
                "children": [
                  { "id": "requests-list", "type": "request-list",
                    "props": { "rows": "{{item.rows}}", "count": "{{item.count}}", "limit": 5,
                               "emptyTitle": "درخواستی در جریان نیست.",
                               "emptyText": "درخواست‌های آماده و متوقف در «ساخت دمو» هستند." },
                    "bind": { "from": "fleet.requests" } } ] },
              { "id": "money", "type": "view-section",
                "props": { "title": "پول و مصرف", "href": "/usage", "more": "گزارش مصرف" },
                "children": [
                  { "id": "money-figures", "type": "wallet-figures",
                    "props": { "figures": "{{item.figures}}", "note": "{{item.note}}" },
                    "bind": { "from": "wallet.status" } } ] } ] } ] } ]
  }
}
```

`web/dashboard/src/lib/screens/en/operator-home.json` is the same file with its words in English. Titles: `Waiting for a decision`, `Servers and sites`, `Requests in progress`, `Money and usage`. Link texts, from `web/dashboard/src/lib/messages/en/`: `Approvals` (`INBOX.title`), `Customer sites` (`FLEET.nav`), `Build a demo` (`REQUESTS.nav`), `Usage report` (`USAGE.nav`). Empty words: `Nothing is waiting for your decision.` and `When something needs your approval, it shows up here.` (`INBOX.empty`, `INBOX.emptyText`); `No server has reported yet.` and `When the first server reports, it will show up here.` (`FLEET.empty`, `FLEET.emptyText`); `No request is in progress.` and `Ready and suspended requests are on "Build a demo".` (new, its inner quotation marks escaped in JSON). A vitest pins the eight words that the message files already hold, in both languages.

## Interfaces (fixed against `dev` at `4bdbcc51`)

```rust
// crates/server/src/views.rs
pub const DEFINITIONS: [(&str, &str); 15] = [
    // the ten of today, then, leaves before the layout view that holds them:
    ("inbox-list", include_str!("views/inbox-list.json")),
    ("host-list", include_str!("views/host-list.json")),
    ("request-list", include_str!("views/request-list.json")),
    ("wallet-figures", include_str!("views/wallet-figures.json")),
    ("view-section", include_str!("views/view-section.json")),
];
pub fn reads() -> [(&'static str, ReadDecl); 7] { /* the three of today, and: */
    ("inbox", ReadDecl { name: "inbox.waiting", label: "منتظر تصمیم", shape: Shape::Scalar, filters: &[],
        fields: &["rows", "count", "note"], route: "GET /v1/inbox",
        permission: "signed in; each source lists only what the person may read" }),
    ("fleet", ReadDecl { name: "fleet.status", label: "سرورها و سایت‌ها", shape: Shape::Scalar, filters: &[],
        fields: &["rows", "count"], route: "GET /v1/fleet/status",
        permission: "fleet:read, and only on the control room" }),
    ("fleet", ReadDecl { name: "fleet.requests", label: "درخواست‌های سایت", shape: Shape::Scalar, filters: &[],
        fields: &["rows", "count"], route: "GET /v1/entities/{type}",
        permission: "fleet_site_request:read" }),
    ("wallet", ReadDecl { name: "wallet.status", label: "کیف پول", shape: Shape::Scalar, filters: &[],
        fields: &["figures", "note"], route: "GET /v1/wallet", permission: "wallet:read" }),
}
```

```json
// crates/server/src/views/view-section.json: group "layout", accepts "views", no reads, variant "section"
"schema": { "type": "object", "x-order": ["title", "href", "more"], "required": ["title"], "additionalProperties": false,
  "properties": {
    "title": { "type": "string", "x-label": "عنوان" },
    "href":  { "type": "string", "pattern": "^/[a-z0-9/_-]*$", "x-label": "نشانی صفحهٔ کامل" },
    "more":  { "type": "string", "x-label": "متن پیوند" } } }

// inbox-list.json, host-list.json, request-list.json: group "patterns", accepts "nothing",
// reads "inbox.waiting" / "fleet.status" / "fleet.requests", variant "list"; the same schema:
"schema": { "type": "object", "x-order": ["rows", "count", "note", "limit", "emptyTitle", "emptyText"],
  "required": ["rows", "emptyTitle"], "additionalProperties": false,
  "properties": {
    "rows": { "type": "array", "x-fact": true, "x-label": "ردیف‌ها",
      "items": { "type": "object", "required": ["key", "title"], "additionalProperties": false,
        "properties": { "key": { "type": "string" }, "title": { "type": "string" }, "ltr": { "type": "boolean" },
          "sub": { "type": "string" }, "state": { "type": "string" },
          "tone": { "type": "string", "enum": ["neutral", "info", "success", "warning", "danger"] },
          "when": { "type": "string" } } } },
    "count": { "type": "integer", "x-fact": true, "x-label": "شمار همه" },
    "note":  { "type": ["string", "null"], "x-fact": true, "x-label": "یادداشت" },
    "limit": { "type": "integer", "minimum": 1, "maximum": 50, "x-label": "بیشترین ردیف" },
    "emptyTitle": { "type": "string", "x-label": "عنوان حالت خالی" },
    "emptyText":  { "type": "string", "x-label": "متن حالت خالی" } } }

// wallet-figures.json: group "data", accepts "nothing", reads "wallet.status", variant "figures"
"schema": { "type": "object", "x-order": ["figures", "note"], "required": ["figures"], "additionalProperties": false,
  "properties": {
    "figures": { "type": "array", "x-fact": true, "x-label": "رقم‌ها",
      "items": { "type": "object", "required": ["key", "label", "value"], "additionalProperties": false,
        "properties": { "key": { "type": "string" }, "label": { "type": "string" }, "value": { "type": "number" },
          "format": { "type": "string", "enum": ["number", "rial", "compact"] }, "hint": { "type": "string" } } } },
    "note": { "type": ["string", "null"], "x-fact": true, "x-label": "یادداشت" } } }
```

Each Definition's fixtures hold literal props and no `bind` (as `stat-card`'s do), so the gallery needs no read for them:

| Definition | Fixtures (id: what it shows) |
|---|---|
| `view-section` | `with-link`: a title, a link and one `stat-card` child. `plain`: a title only |
| `inbox-list` | `waiting`: three rows, one marked from outside content. `more`: `count` above the rows shown. `partial`: no row and a note. `empty` |
| `host-list` | `hosts`: one healthy host, one silent host, three sites (one not ready, one unknown). `empty` |
| `request-list` | `requests`: one row in each of four states. `empty` |
| `wallet-figures` | `prepaid`: three figures. `free`: zeros and the note |

```ts
// web/dashboard/src/lib/view/operatorItems.ts (new)
export type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';
/** One row of a status list: made by the dashboard, drawn as text. */
export interface StatusRow { key: string; title: string; ltr?: boolean; sub?: string; state?: string; tone?: Tone; when?: string }
export interface Figure { key: string; label: string; value: number; format?: 'number' | 'rial' | 'compact'; hint?: string }
/** `inbox.waiting`: { rows, count, note }. */
export function inboxItem(v: InboxView): Item;
/** `fleet.status`: { rows, count }; `now` in milliseconds, read once per load. */
export function hostsItem(s: FleetStatus, now: number): Item;
/** `fleet.requests`: { rows, count }; the requests of H6, a waiting one first. */
export function requestsItem(list: { items: { id: string; data: SiteRequest; updated_at?: string }[] }, now: number): Item;
/** `wallet.status`: { figures, note }. */
export function walletItem(w: WalletStatus): Item;

// web/dashboard/src/lib/view/apiReads.ts: item(bind) also answers the four reads above, each
// through its client (`inbox`, `fleetStatus`, `listSiteRequests`, `wallet`) and its function; a
// refusal becomes `new Error(problemMessage(e))`, anything else `new Error(NETWORK_ERROR)`.

// web/dashboard/src/lib/view/registry.ts: VIEWS gains
'inbox-list':     { component: StatusList, takes: 'item', adapt: plain },
'host-list':      { component: StatusList, takes: 'item', adapt: plain },
'request-list':   { component: StatusList, takes: 'item', adapt: plain },
'wallet-figures': { component: WalletFigures, takes: 'item', adapt: plain },
'view-section':   { component: ViewSection, takes: 'none', container: true, adapt: layout }

// web/dashboard/src/lib/view/StatusList.svelte: props
{ rows: StatusRow[]; count?: number; note?: string | null; limit?: number /* 5 */; emptyTitle: string; emptyText?: string }
// WalletFigures.svelte: { figures: Figure[]; note?: string | null }
// ViewSection.svelte:   { title: string; href?: string; more?: string; children?: Snippet }

// web/dashboard/src/lib/screens/index.ts
export type ScreenName = 'bazdid-overview' | 'daftar-table' | 'operator-home';
/** The screens that also have a route's own drawing, and so a switch. */
export type SwitchedScreen = Exclude<ScreenName, 'operator-home'>;
export const TREE_SCREENS: Record<SwitchedScreen, boolean>;   // both false, as today
export function useTree(screen: SwitchedScreen): boolean;

// web/dashboard/src/routes/control/gate.ts (new)
export const OPERATOR_HOME_FIRST = true;
export const HOME_PERMISSION = 'fleet:read';
/** Whether this person, on this site, gets the operator home. Asks `me()` only on the control room. */
export function operator(): Promise<boolean>;

// web/dashboard/src/lib/messages/home.ts with en/home.ts (new): HOME = bilingual({ nav, title, intro,
//   refresh, siteStatus, notHere, hostOk, hostNoReport, siteUnknown, sites(n), sitesDown(n, down),
//   more(n), spent, uses(n) }, EN_HOME)
```

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| A person without the permissions reads none of the home's data | `crates/server/tests/operator_home.rs: a_person_without_the_permissions_reads_none_of_the_home` | 1 |
| A customer's site does not serve the fleet's status | `operator_home.rs: a_customer_site_does_not_serve_the_fleet_status` | 1 |
| The answers hold the fields the screen reads | `operator_home.rs: the_operator_reads_all_four_with_the_fields_the_screen_uses` | 1 |
| Every view Definition is served, has one catalog entry and a renderer, and its fixtures equal the gallery's | `crates/server/tests/views.rs: the_views_route_lists_every_view_as_a_definition`; vitest `catalog.test.ts: every view definition has one catalog entry and a renderer`, `each view fixture equals its gallery fixture` | 2, 3, 4 |
| A read names a route that exists | `views.rs: a_dashboard_read_names_a_route_that_exists` (unchanged test, four more reads) | 3, 4 |
| The dashboard's copy of the Definitions is current | `views.rs: the_dashboard_copy_of_the_views_is_current` (refreshed file) | 2, 3, 4 |
| A view draws the same through the tree as on its own | vitest `ViewTree.test.ts: renders each fixture through its registered component` (unchanged test, five more Definitions); e2e `catalog.spec.ts: tree: <id> <width> <mode>` | 2 to 5 |
| A section is a named region with its link; a list is a list; text is drawn as text | vitest `blocks.test.ts` (the tests named in Tasks 2 to 4) | 2, 3, 4 |
| The five entries pass the conformance suite | e2e `catalog.spec.ts`: `<id> <width> <mode>` and `axe: <id> <mode>` for the five ids (20 new baselines) | 5 |
| Each read's item holds exactly its declared fields | vitest `operatorItems.test.ts: each item holds exactly the fields its read declares` | 6 |
| No more personal data | `operatorItems.test.ts: a request row holds no phone and no city` | 6 |
| Jalali and Persian digits | `operatorItems.test.ts: times are Jalali in Persian digits` | 6 |
| `apiReads` calls the four routes that exist, and a refusal is said in Persian | `operatorItems.test.ts: apiReads answers the four reads from their routes`, `a refusal is the route's Persian message` | 6 |
| The document is a view tree the kernel accepts, written as the kernel reads it, and its twin differs only in words | `crates/server/tests/screens.rs`: its five tests (the file list grows by two; `more` joins the word props) | 7 |
| The document names only what exists; each read is bound once; each link is a screen | vitest `screens.test.ts: each screen document names only registered views` (unchanged test), `each read of the operator home is bound by one node`, `each block links to a screen in the menu` | 7 |
| The words are today's messages, in both languages | `screens.test.ts: the words of the operator home are today's messages, in both languages` | 7 |
| No switch for a screen with one drawing | `screens.test.ts: the switch is off for every screen on merge` (adapted), `the operator home has no switch` | 7 |
| Only the operator gets the screen, and nothing is asked for anyone else | vitest `home.test.ts` (the tests named in Task 8) | 8 |
| One failing read leaves the other three; refresh reads again | `home.test.ts: a read that fails leaves the other three drawn`, `refresh reads the four again`, `each read is asked once per drawing` | 8 |
| The site overview is today's | `diff` of `git show origin/dev:web/dashboard/src/routes/+page.svelte` and `SiteOverview.svelte` prints nothing; vitest `overview.test.ts` (one import line changed); e2e `overview.spec.ts` unrefreshed | 8, 9 |
| It reads at 360 and 1280, in both themes, Persian and right to left | e2e `operator-home.spec.ts` (8 new baselines, axe, keyboard, the checks named in Task 9) | 9 |
| No kernel change | `git diff --name-only origin/dev...HEAD -- crates/core` empty; `architecture.rs`, `sdk_boundary.rs` unchanged | 10 |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/server/tests/operator_home.rs` (create) | Who may read the four routes; the fields the screen uses | 1 |
| `crates/server/src/views/view-section.json` (create); `web/dashboard/src/lib/view/ViewSection.svelte`, `ViewSection.catalog.ts` (create) | The section view | 2 |
| `crates/server/src/views/inbox-list.json`, `host-list.json`, `request-list.json` (create); `web/dashboard/src/lib/view/StatusList.svelte`, `InboxList.catalog.ts`, `HostList.catalog.ts`, `RequestList.catalog.ts` (create) | The three list views | 3 |
| `crates/server/src/views/wallet-figures.json` (create); `web/dashboard/src/lib/view/WalletFigures.svelte`, `WalletFigures.catalog.ts` (create) | The figures view | 4 |
| `crates/server/src/views.rs`, `crates/server/tests/views.rs` (modify); `web/dashboard/e2e/fixtures/views.json` (regenerate) | The Definitions' list, the four reads, the counts, the served copy | 2, 3, 4 |
| `web/dashboard/src/lib/view/registry.ts`, `ViewTree.test.ts`, `web/dashboard/src/lib/components/catalog.test.ts` (modify); `web/dashboard/src/lib/view/blocks.test.ts` (create) | Renderers, the counts, the components' tests | 2, 3, 4 |
| `web/dashboard/src/lib/messages/home.ts`, `messages/en/home.ts` (create) | The home's words and the rows' new words | 3, 6, 8 |
| `web/dashboard/e2e/catalog.spec.ts` (modify); 20 PNGs under `web/dashboard/e2e/__screenshots__/catalog.spec.ts/` (create) | The gallery proof | 5 |
| `web/dashboard/src/lib/view/operatorItems.ts`, `operatorItems.test.ts` (create); `apiReads.ts` (modify) | From each route's answer to its read's item | 6 |
| `web/dashboard/src/lib/screens/operator-home.json`, `en/operator-home.json` (create); `screens/index.ts`, `screens.test.ts` (modify); `crates/server/tests/screens.rs` (modify) | The document and its checks | 7 |
| `web/dashboard/src/routes/SiteOverview.svelte` (today's `+page.svelte`, moved); `src/routes/+page.svelte` (create anew); `src/routes/overview.test.ts` (one import line); `src/routes/home.test.ts` (create) | The home address chooses | 8 |
| `web/dashboard/src/routes/control/gate.ts`, `OperatorHome.svelte`, `+page.svelte`, `menu.ts` (create); `src/routes/overview/+page.svelte`, `menu.ts` (create) | The gate, the frame, the two addresses, the menu entries | 8 |
| `web/dashboard/e2e/operator-home.spec.ts`, `e2e/operatorHomeMock.ts` (create); 8 PNGs under `e2e/__screenshots__/operator-home.spec.ts/` (create) | The browser proof | 9 |
| `docs/adr/0804-operator-home.md` (create); `KERNEL.md` (one cell) | Records | 10 |

Not touched: anything under `crates/core`; `crates/server/src/api/`; `crates/modules/`; `web/dashboard/src/lib/api/`; `ViewTree.svelte`; `ViewNode.svelte`; `adapters.ts`; `reads.ts`; `galleryReads.ts`; `src/routes/+layout.svelte`; `src/lib/menu.ts`; `src/routes/fleet/`, `inbox/`, `usage/`, `wallet/`; `messages/fleet.ts`, `messages/usage.ts`, `routes/inbox/messages.ts`; `playwright.config.ts`; `e2e/fixtures.ts`; every existing spec but `catalog.spec.ts`.

**Seams with open pull requests.** #805 (the assistant answers with views, stage 6b-3) also edits `crates/server/src/views.rs`, `web/dashboard/e2e/catalog.spec.ts` (the list `ENTRIES`) and the View row of `KERNEL.md`, and it changes `crates/core/src/view.rs`. It does not touch `registry.ts`, `catalog.test.ts`, `crates/server/tests/views.rs` or `e2e/fixtures/views.json`. Whoever merges second keeps both sides of each list. If that pull request is on `origin/dev` when this build starts, read `check_view` for a person again before Task 2 and say what differs. #790 (say why an accepted site request waits) and #801 (send the setup link again from the demo page) edit `web/dashboard/src/lib/api/fleet.ts` and `messages/fleet.ts`; this plan reads both and edits neither, and the second of the two refreshes four `fleet-requests` baselines that this plan does not touch.

---

## Step 1 (branch `feat/804-operator-home`)

### Task 0: The worktree, a green base, what differs

No code changes.

- [x] **Step 1: The worktree.** It exists: the worktree of this branch, on `feat/804-operator-home` at `4bdbcc51`, with `.sid-identity`, `.envrc` and its line in `~/.local/share/karbaft-ops/lanes.tsv`. `git fetch origin dev`; if `origin/dev` has moved and nothing is committed yet, start from the new `origin/dev` and note what it adds. `direnv allow .`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-issue-804-operator-home-step1.md` as the first commit (`docs(plan): the operator home, step 1: a read-only screen from a document (#804)`).
- [x] **Step 2: Confirm the base.** `df -h /` first (under 40 GB free: dashboard-only, say so). `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build`, then `cargo test -p karb-server --locked --test screens --test views --test fleet --test wallet_api --test inbox_api --test docker_embeds`, then `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: all pass. A failure is the base's: stop and report.
- [x] **Step 3: Read and note differences** from this plan's names, for the pull request: `crates/core/src/view.rs` (`bind_check`, `props_check`); `crates/server/src/views.rs`; `crates/server/src/api/{inbox,fleet,entities,wallet,site}.rs`; `web/dashboard/src/lib/view/{ViewNode.svelte,adapters.ts,apiReads.ts,registry.ts}`; `src/lib/api/{inbox,fleet,wallet,site,auth}.ts`; `src/routes/+page.svelte`, `fleet/+page.svelte` (`silence`, `isCurrent`), `fleet/requests/+page.svelte`, `inbox/logic.ts`; `src/lib/messages/fleet.ts` (`ageText`, `errorKind`, `stateTone`); `src/lib/screens/index.ts`; `src/lib/components/catalog.test.ts`; `e2e/catalog.spec.ts`. Check which of these open pull requests have merged: #805 (the assistant answers with views, stage 6b-3), #790 (say why an accepted site request waits), #801 (send the setup link again from the demo page) and #818 (the sales loop and the server dashboard come off hold).

### Task 1: The four routes refuse who they should (today's server, before anything is built)

**Files:** Create `crates/server/tests/operator_home.rs`.

This test adds no behaviour. It states, in one file with no feature gate, what the screen relies on. It should pass on its first run; a failure means the screen's ground is not as read, so stop and report.

- [x] **Step 1: Write the tests.** Helpers as in `crates/server/tests/fleet.rs` (`modules()`, `control_room_api(state, hosts)`, `control_room(key_file)`, `host(id)`), with `Config::minimal`, two users made with `create_user` (the owner with the role `admin`; a second with a role whose permissions are `["page:*"]`) and passwords from the process id and the clock.

```rust
// crates/server/tests/operator_home.rs
#[tokio::test] async fn a_person_without_the_permissions_reads_none_of_the_home() {
    // On the control room, signed in as the second user:
    // GET /v1/fleet/status -> 403; GET /v1/entities/fleet_site_request -> 403; GET /v1/wallet -> 403;
    // GET /v1/inbox -> 200 with items == [] and failed == []. Signed out, each of the four is 401.
}
#[tokio::test] async fn a_customer_site_does_not_serve_the_fleet_status() {
    // No [control_room]; the owner (every permission): GET /v1/fleet/status -> 404 and
    // GET /v1/site/info says control_room == false.
}
#[tokio::test] async fn the_operator_reads_all_four_with_the_fields_the_screen_uses() {
    // On the control room, as the owner, after one `fleet.site.request` through POST /v1/commands
    // (if the command refuses in this setup, make the record through POST /v1/entities/fleet_site_request and say so):
    // /v1/fleet/status has stale_after_secs and hosts[0] with host_id, received_at, ok, error, report, last_ok_at;
    // /v1/entities/fleet_site_request?sort=updated_at&desc=true&limit=100 has items[0] with id, updated_at and
    //   data.site, data.business_name, data.state == "requested";
    // /v1/wallet has mode, available_rial, held_rial, totals; /v1/inbox has items and failed;
    // /v1/site/info says control_room == true.
}
```

- [x] **Step 2: Run.** `cargo test -p karb-server --locked --test operator_home`, then the same with `--no-default-features`. Expected: pass in both. If the fleet module is not enabled on a fresh site, enable it in the test with `modules.set_enabled` and say so.
- [x] **Step 3: Commit.** `test(server): the four routes behind the operator home refuse a person without their permissions (#804)`.

### Task 2: The section view

**Files:** Create `crates/server/src/views/view-section.json`, `web/dashboard/src/lib/view/ViewSection.svelte`, `ViewSection.catalog.ts`, `web/dashboard/src/lib/view/blocks.test.ts`; modify `crates/server/src/views.rs`, `crates/server/tests/views.rs`, `web/dashboard/src/lib/view/registry.ts`, `ViewTree.test.ts`, `web/dashboard/src/lib/components/catalog.test.ts`; regenerate `web/dashboard/e2e/fixtures/views.json`.

- [x] **Step 1: Write the failing tests.**
  - `crates/server/tests/views.rs`: the count of views in `the_views_route_lists_every_view_as_a_definition` becomes 11, and the file's first comment says how many.
  - `catalog.test.ts` and `ViewTree.test.ts`: the count 10 becomes 11.
  - `blocks.test.ts: a section is a region named by its heading, with its link`: `ViewTree` over a `view-section` with `title`, `href: '/usage'`, `more` and one literal `stat-card` child draws a `region` named by the title, holding a level 2 heading with that text, a link whose `href` is `/admin/usage` and whose text is `more`, and the card (`$app/paths` mocked to `/admin`). `without href there is no link`.
- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --locked --test views` (10 views, not 11) and `pnpm -C web/dashboard test -- blocks catalog ViewTree`.
- [x] **Step 3: Implement.** The Definition as in "Interfaces" with the fixtures `with-link` and `plain`; `("view-section", ..)` at the end of `DEFINITIONS` (its fixture holds a `stat-card`, which is registered before it); the array's length. `ViewSection.svelte`: `const uid = $props.id()`; `<section class="view-section" aria-labelledby="{uid}-title">` with a header holding `<h2 id="{uid}-title">` and, when `href` is set, the kit's `Link` to `{base}{href}` with the text `more` or the title; then the children. Tokens only. The link is at least 44 px tall at 360 px (the rule `gallery.spec.ts` holds for the kit). `ViewSection.catalog.ts`: `id: 'view-section'`, `kind: 'pattern'`, `component: ViewTreeFixture`, `definition: 'view-section'`, `version: '1.0.0'`, fixtures as `{ node }` equal to the Definition's (the form `ViewGrid.catalog.ts` uses). `registry.ts`: the line of "Interfaces".
- [x] **Step 4: Refresh the dashboard's copy and read the diff.** `UPDATE_FIXTURES=1 cargo test -p karb-server --locked --test views the_dashboard_copy`; `git diff web/dashboard/e2e/fixtures/views.json` shows one new Definition and nothing else.
- [x] **Step 5: Run** `cargo test -p karb-server --locked --test views --test screens --test docker_embeds` and `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`. Expected: pass.
- [x] **Step 6: Commit.** `feat(dashboard): a section view, a titled part of a screen with a link to its full screen (#804)`.

### Task 3: The three list views and their reads

**Files:** Create `crates/server/src/views/inbox-list.json`, `host-list.json`, `request-list.json`, `web/dashboard/src/lib/view/StatusList.svelte`, `InboxList.catalog.ts`, `HostList.catalog.ts`, `RequestList.catalog.ts`, `web/dashboard/src/lib/messages/home.ts`, `messages/en/home.ts`; modify `crates/server/src/views.rs`, `crates/server/tests/views.rs`, `registry.ts`, `ViewTree.test.ts`, `catalog.test.ts`, `blocks.test.ts`; regenerate `views.json`.

- [x] **Step 1: Write the failing tests.**
  - `views.rs`: 14 views; the reads are `["bazdid.overview", "daftar.browse", "daftar.row", "fleet.requests", "fleet.status", "inbox.waiting"]`. `a_dashboard_read_names_a_route_that_exists` stays as written and now also checks `GET /v1/inbox`, `GET /v1/fleet/status` and `GET /v1/entities/{type}`.
  - `catalog.test.ts`, `ViewTree.test.ts`: 14.
  - `blocks.test.ts`:
    - `a status list is a list of rows with a state and a time`: the `waiting` fixture's props draw a `list` with three `listitem`s; each holds its title, its second line and its time; the marked row holds its state's text.
    - `a name marked left to right is drawn left to right`: a row with `ltr: true` and the title `clinic.example.ir` sits in an element whose `dir` is `ltr`.
    - `only the first rows show, and the rest is a count`: seven rows, `limit: 5`, `count: 9`: five `listitem`s and the line `HOME.more(4)`.
    - `the empty state shows only when nothing is missing`: no row and no note draws the empty title and text; no row and a note draws the note and no empty title.
    - `a row's text is drawn as text`: a title `<img src=x>` is in the document as text (`getByText`) and the list holds no `img` element.
- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement.** The three reads in `reads()` (the array's length becomes 6) and the three Definitions as in "Interfaces", each with its fixtures; `DEFINITIONS` in the order of "Interfaces". `StatusList.svelte`: a `ul` of `li`; in each, the title (through the kit's `Ltr` when `ltr`), the second line, the kit's `Badge` in the row's tone when it has a state, and the time; then `HOME.more(n)` when `count` is above the rows shown; the note as a paragraph; the kit's `EmptyState` when there is no row and no note. One column at 360 px; tokens only. `home.ts` and `en/home.ts` hold `more(n)` (the other words come with Tasks 6 and 8). The three catalog files: `id` equal to the type, `kind: 'pattern'`, `component: StatusList`, `definition`, `version: '1.0.0'`, `data: { shape: 'records', .. }` naming the route, `permissions` naming the route's own, fixtures equal to the Definition's props. `registry.ts`: three lines.
- [x] **Step 4: Refresh `views.json`**, read the diff (three Definitions, three reads), and **run** as in Task 2 Step 5.
- [x] **Step 5: Commit.** `feat(dashboard): three list views over the inbox, the fleet's status and site requests, each bound to its own read (#804)`.

### Task 4: The figures view and its read

**Files:** Create `crates/server/src/views/wallet-figures.json`, `web/dashboard/src/lib/view/WalletFigures.svelte`, `WalletFigures.catalog.ts`; modify `views.rs` (both), `registry.ts`, `ViewTree.test.ts`, `catalog.test.ts`, `blocks.test.ts`; regenerate `views.json`.

- [x] **Step 1: Write the failing tests.** `views.rs`: 15 views and seven reads, `wallet.status` last. The two dashboard counts become 15. `blocks.test.ts: the figures are stat cards in rial with no comparison`: the `prepaid` fixture draws three `article`s named by their labels, each value in Persian digits with the rial unit and none with the words of a comparison (`KIT_DATA.noPrevious` is absent); `in free mode the note shows under the figures`.
- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement.** The read, the Definition, `WalletFigures.svelte` (a grid of the kit's `StatCard`, each with `compare={false}`, in the columns `ViewGrid` uses for cards; the note as a paragraph with `role="status"`), its catalog entry (`data: { shape: 'scalar', .. }`), the registry line.
- [x] **Step 4: Refresh `views.json`**, read the diff, **run** as in Task 2 Step 5, and **commit.** `feat(dashboard): a figures view over the wallet (#804)`.

### Task 5: The gallery proof of the five entries

**Files:** Modify `web/dashboard/e2e/catalog.spec.ts`; create 20 PNGs under `web/dashboard/e2e/__screenshots__/catalog.spec.ts/`.

- [x] **Step 1: The lists.** `ENTRIES` gains `host-list`, `inbox-list`, `request-list`, `view-section`, `wallet-figures`, each in its alphabetical place. `TREE` gains the four leaf views (`view-section` is a layout view and is always drawn through the tree, as `view-grid` is).
- [x] **Step 2: Run under the lock and see the 20 screenshot tests fail** for want of a baseline: `bash web/dashboard/scripts/e2e-docker.sh catalog.spec.ts`. Every other test of the spec passes, the index test and the 10 axe tests of the five entries included.
- [x] **Step 3: Make exactly those baselines**, under the lock: `bash web/dashboard/scripts/e2e-docker.sh catalog.spec.ts --update-snapshots`. `git status` shows 20 new PNGs and no changed one. Open all 20 and look: right to left, Persian digits, nothing clipped at 360, the badge's tone readable in both modes, the link in reach. Say what was seen.
- [x] **Step 4: Run the spec once more without the flag** under the lock: all pass, the 16 `tree:` tests of the four leaf views against the same files.
- [x] **Step 5: Commit.** `test(dashboard): the gallery pages of the five new views at two widths and two modes (#804)`.

Between Task 2 and this task the dashboard e2e is not green (an entry without its baselines). From this commit on it is.

### Task 6: From each route's answer to its read's item

**Files:** Create `web/dashboard/src/lib/view/operatorItems.ts`, `operatorItems.test.ts`; modify `web/dashboard/src/lib/view/apiReads.ts`, `messages/home.ts`, `messages/en/home.ts`.

- [x] **Step 1: Write the failing tests** (fake `Date` at a fixed instant, as `fleet.test.ts` does):
  - `each item holds exactly the fields its read declares`: for the four functions, the sorted keys of the item equal the sorted `fields` of its read in `e2e/fixtures/views.json`.
  - `the inbox rows are the route's, in its order`: three items give three rows with `key` `<source>:<id>`, the summary, the source's name from `INBOX.sources` (an unknown source keeps its own name) and `jalali(created_at)`; an item whose `detail.provenance` is `untrusted` has the state `INBOX.untrusted` and the tone `warning`; `count` is the number of items; `note` is `null`, and `INBOX.partial` when `failed` is not empty.
  - `a host says how it is and when it last reported`: a healthy host (success, `HOME.hostOk`), a failing one (danger, `FLEET.errorLabel('unreachable')`), a silent one (warning, `FLEET.silent`), one not yet reached (neutral, `HOME.hostNoReport`, no time); the time is `ageText` of the age; the second line counts its sites and the ones not ready.
  - `sites follow the hosts, the ones not ready first`: the order; a site of a failing or silent host has the state `HOME.siteUnknown` in the neutral tone; a site's name is its domain with `ltr: true`.
  - `only requests in progress, a waiting one first`: of rows in all nine states, the six of H6 show and `ready` and `suspended` do not; `requested` is first; a `failed` one changed two days ago shows and one changed eight days ago does not; the state's words and tone are `REQUESTS.states` and `stateTone`.
  - `a request row holds no phone and no city`: the phone and the city of the fixture appear nowhere in `JSON.stringify` of the item.
  - `the wallet's three figures`: available, held and the sum of `spent_rial`, each `format: 'rial'`; the hint of the third is `HOME.uses` of the sum of `uses`; `note` is `USAGE.freeMode` in free mode and `null` otherwise.
  - `times are Jalali in Persian digits`: for `2026-12-08T05:30:00Z` the text holds `۱۴۰۵` and no Latin digit.
  - `apiReads answers the four reads from their routes`: with `fetch` stubbed as in `ViewTree.test.ts: apiReads calls the existing routes`, `item({from})` for each read calls `/v1/inbox`, `/v1/fleet/status`, `/v1/entities/fleet_site_request?sort=updated_at&desc=true&limit=100` and `/v1/wallet`, once each. `a refusal is the route's Persian message`: a 403 answer rejects with `problemMessage` of it; a network failure with `NETWORK_ERROR`. `a read nobody declared is refused`.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- operatorItems`.
- [x] **Step 3: Implement** as in "Interfaces" and "What a row holds". `silence` and `isCurrent` follow `src/routes/fleet/+page.svelte` lines 78 to 86 (the same rule, taking `now`). The four reads sit in a small table in `apiReads.ts` looked up with `Object.hasOwn`; `bazdid.overview` keeps its lines. The new words go into `home.ts` and its twin.
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): the inbox, the fleet's status, site requests and the wallet as reads of a view tree (#804)`.

### Task 7: The screen document and its checks

**Files:** Create `web/dashboard/src/lib/screens/operator-home.json`, `en/operator-home.json`; modify `web/dashboard/src/lib/screens/index.ts`, `screens.test.ts`, `crates/server/tests/screens.rs`.

- [x] **Step 1: Write the failing tests.**
  - `crates/server/tests/screens.rs`: the list in `every_screen_document_passes_check_view` becomes `["bazdid-overview", "daftar-table", "operator-home", "en/bazdid-overview", "en/operator-home"]`; `WORDS` gains `"more"` (nine). No other line: the five tests then check the new document as written, its twin, and that it has no argument to fill.
  - `screens.test.ts`: `FILES` gains the two files, so `each screen document names only registered views` covers them. `the switch is off for every screen on merge` compares `TREE_SCREENS` with every screen but `operator-home`. New: `the operator home has no switch` (it is in `SCREENS` and not in `TREE_SCREENS`); `each read of the operator home is bound by one node` (the four reads, each once); `each block links to a screen in the menu` (the `href` of every `view-section` is the `href` of an entry of `buildMenu(routeMenus, { controlRoom: true, perms: ['*:*'], groups: [], entities: [] })`); `the words of the operator home are today's messages, in both languages` (the four link texts and the four empty words that the message files hold, against `INBOX`, `FLEET`, `REQUESTS`, `USAGE` and their raw English exports); `fill` of the document with no value is equal to its root and is a copy.
- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --locked --test screens` (the list differs) and `pnpm -C web/dashboard test -- screens`.
- [x] **Step 3: Implement.** The two documents as in "The screen document". `index.ts`: the two imports, `ScreenName`, `SwitchedScreen`, `SCREENS['operator-home']` (the twin when `LOCALE === 'en'`), the two narrowed types; its header comment says that a screen with one drawing has no switch.
- [x] **Step 4: Run** `cargo test -p karb-server --locked --test screens --test views` and `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: pass. Any `check_view` error is a mistake in the document: fix the document.
- [x] **Step 5: Commit.** `feat(dashboard): the operator home as a screen document, checked by check_view (#804)`.

### Task 8: The frame, the gate and the addresses

**Files:** Move `web/dashboard/src/routes/+page.svelte` to `web/dashboard/src/routes/SiteOverview.svelte` (`git mv`, no byte changed); create `src/routes/+page.svelte`, `src/routes/home.test.ts`, `src/routes/control/gate.ts`, `OperatorHome.svelte`, `+page.svelte`, `menu.ts`, `src/routes/overview/+page.svelte`, `menu.ts`; modify `src/routes/overview.test.ts` (the import `./+page.svelte` becomes `./SiteOverview.svelte`), `messages/home.ts`, `messages/en/home.ts`.

- [x] **Step 1: Write the failing tests** in `home.test.ts` (mock `$app/paths`, `$lib/api/site`, `$lib/api/auth`, `$lib/api/inbox`, `$lib/api/fleet`, `$lib/api/wallet` and the clients the site overview calls; the home address is rendered from `./+page.svelte`):
  - `on the control room a person with fleet:read gets the operator home at the home address`: the heading `HOME.title`, four `region`s named by the document's titles in order, each with a link to `/admin/inbox`, `/admin/fleet`, `/admin/fleet/requests`, `/admin/usage`, and the link `HOME.siteStatus` to `/admin/overview`.
  - `without fleet:read the home address draws the site overview and asks none of the home's reads`: `OVERVIEW.intro` is in the document, `HOME.title` is not, and `inbox`, `fleetStatus` and `listSiteRequests` were never called.
  - `on a customer's site the owner gets the site overview, and the gate asks only who the site is`: `me` was not called by the gate.
  - `when the site does not say who it is, the home address draws the site overview`.
  - `each read is asked once per drawing`; `refresh reads the four again` (after a press on `HOME.refresh` each client was called twice); `a read that fails leaves the other three drawn` (the wallet rejects with a 403: one `alert` with its Persian message, and the three other regions hold their rows).
  - `the control address draws the same screen, and says so to anyone else` (`HOME.notHere`, none of the four reads asked).
  - `the menu entries`: on the control room with `fleet:read`, `overview/menu.ts` gives one entry (`/overview`, section `system`) and `control/menu.ts` none while `OPERATOR_HOME_FIRST` is true; off the control room, and without the permission, both give none. Each `menu.ts` takes the constant as a second argument with the constant as its default, so the off state is tested too.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- home overview`.
- [x] **Step 3: Implement.**
  - `gate.ts` as in "Interfaces".
  - `OperatorHome.svelte`: `PageHeader` with `HOME.title` and `HOME.intro`; in its actions the link `HOME.siteStatus` to `{base}/overview` and the button `HOME.refresh`; then `{#key attempt}<ViewTree root={fill(SCREENS['operator-home'])} reads={apiReads()} />{/key}`.
  - `src/routes/+page.svelte`: `let who = $state<boolean | null>(OPERATOR_HOME_FIRST ? null : false)`; an effect that sets it from `operator()` while it is `null`; `{#if who === true}<OperatorHome />{:else if who === false}<SiteOverview />{/if}`. Nothing is drawn while it is `null`.
  - `control/+page.svelte`: the same gate; `OperatorHome`, or the kit's `EmptyState` with `HOME.notHere`. `overview/+page.svelte`: `<SiteOverview />`.
  - `control/menu.ts`: on the control room and while the default is off, one entry (`HOME.nav`, `/control`, icon `bell`, order 58, permission `fleet:read`, section `control`). `overview/menu.ts`: on the control room, with `fleet:read` and while the default is on, one entry (`HOME.siteStatus`, `/overview`, icon `globe`, order 48, section `system`). The section `system` is closed unless its page is open, so no existing picture of the menu moves.
- [x] **Step 4: Prove the move.** `diff <(git show origin/dev:web/dashboard/src/routes/+page.svelte) web/dashboard/src/routes/SiteOverview.svelte` prints nothing. `git diff origin/dev -- web/dashboard/src/routes/overview.test.ts` shows one line.
- [x] **Step 5: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`. Expected: pass, `layout.test.ts` included (its count of 17 menu links off the control room does not change).
- [x] **Step 6: Commit.** `feat(dashboard): the operator home is the first screen of the control room for a holder of fleet:read; the site overview keeps its own address (#804)`.

### Task 9: The browser proof

**Files:** Create `web/dashboard/e2e/operator-home.spec.ts`, `web/dashboard/e2e/operatorHomeMock.ts`; create 8 PNGs under `web/dashboard/e2e/__screenshots__/operator-home.spec.ts/`.

`operatorHomeMock.ts` answers, on top of `e2e/fixtures.ts` (whose clock is 17 Azar 1405): `GET /v1/site/info` with `control_room: true`; `GET /v1/inbox` (three items: a proposal, a page change, a message draft marked from outside content); `GET /v1/fleet/status` (one healthy host that reported two minutes ago with three sites, one not ready; one host unreachable since an hour); `GET /v1/entities/fleet_site_request**` (rows in `requested`, `provisioning`, `link_failed`, `ready` and a `failed` one changed two days ago); `GET /v1/wallet` (prepaid, with two capability totals). A second set answers nothing to show: no item, no host, no request, the wallet in free mode.

- [x] **Step 1: Write the tests.**

```ts
// web/dashboard/e2e/operator-home.spec.ts
for (const view of ['loaded', 'empty'] as const) for (const size of SIZES) for (const mode of MODES)
  test(`operator home ${view} ${size.width} ${mode}`, async ({ page, external }) => {
    // mock(page, view); setViewportSize(size); open(page, '/', mode); wait for no [aria-busy="true"] in #main
    // and for the four regions; toHaveScreenshot(`operator-home${view === 'empty' ? '-empty' : ''}-${size.width}-${mode}.png`, { fullPage: true })
  });
for (const view of ['loaded', 'empty'] as const) for (const mode of MODES)
  test(`axe: operator home ${view} ${mode}`, async ({ page, external }) => { /* no violation */ });
test('the operator home is Persian, right to left, with Jalali dates', async ({ page, external }) => {
  // html has dir="rtl" and lang="fa"; #main holds «۱۴۰۵» and no "2026"; a domain sits in a dir="ltr" element
});
test('each block links to its full screen, in order, from the keyboard', async ({ page, external }) => {
  // Tab reaches the four links in the document's order; their hrefs end /inbox, /fleet, /fleet/requests, /usage
});
test('every control is at least 44 px tall at 360 px', async ({ page, external }) => { /* as gallery.spec.ts, on this page */ });
test('a block that cannot be read says so and the others still show', async ({ page, external }) => {
  // /v1/wallet answers 403: one alert in the money region; three lists hold rows
});
test('on a customer site the home address is the site overview and the home asks nothing', async ({ page, external }) => {
  // the fixture's own /v1/site/info (no control_room) with overviewMock: [data-testid="services"] shows; no request went to
  // /v1/fleet/status, /v1/inbox or /v1/entities/fleet_site_request
});
test('without fleet:read the control room shows the site overview', async ({ page, external }) => {
  // control_room: true and /v1/auth/me with perms ['page:*']: the same, and no request to the three
});
```

- [x] **Step 2: Run under the lock and see the eight screenshot tests fail** for want of a baseline: `bash web/dashboard/scripts/e2e-docker.sh operator-home.spec.ts`. The other tests pass.
- [x] **Step 3: Make exactly those eight baselines**, under the lock, with `--update-snapshots`. Open all eight and look: the header with its link and button; four titled blocks, each with its link at the inline end; at 1280 two rows of two; at 360 one column in the order waiting decisions, hosts and sites, requests, money; states readable in both modes; nothing clipped; the empty set shows four calm blocks. Say what was seen. If a block reads badly at 360 px, fix the component and make the gallery baselines of that entry again (delete the files first).
- [x] **Step 4: The whole dashboard suite, both projects, under the lock, without the flag:** `bash web/dashboard/scripts/e2e-docker.sh`. Expected: all pass. `git status` shows no PNG changed. `overview.spec.ts`, `onboarding.spec.ts`, `frame.spec.ts` and `fleet-requests.spec.ts` in particular pass with their files untouched. A picture that differs there is a bug in the chooser or the menu entry: fix it, never refresh it.
- [x] **Step 5: Commit.** `test(dashboard): the operator home in the browser at two widths and two modes, loaded and empty; a customer site keeps its home (#804)`.

### Task 10: Records, the whole set, the draft pull request

- [x] **Step 1: The decision record** `docs/adr/0804-operator-home.md`, titled as `docs/adr/0670-screens-on-the-tree.md` is (`# 0804: <the decision> · two-way`), its next paragraph starting `**Status.**`. Context (issue #804 (operator home); ADR 0047; the 0670 record's "What waits"). Decision: one view type reads one read, so four reads and five Definitions (H1); the tree reads through `apiReads` (H2); the section and the blocks (H3 to H5); what each block shows and leaves out (H6, H7, H19); who sees it (H8); where it lives and how to switch back (H9, H10); no switch (H11); states per block (H12). What is checked. Back-out. What waits. What is not hidden. No row is added to `docs/adr/README.md`.
- [x] **Step 2: `KERNEL.md`.** In the row `View`, the consumers cell gains "the operator home, the first screen that reads through `apiReads` (#804, step 1)". #805 (the assistant answers with views, stage 6b-3) edits the same cell: if it has merged, add to its text; if not, say in the pull request that this one cell will conflict and that both texts are kept.
- [x] **Step 3: No kernel change, and the Dockerfile rule.** `git diff --name-only origin/dev...HEAD -- crates/core`: nothing. The five new JSON files are under `crates/`, which `deploy/Dockerfile` copies whole; the documents are under `web/dashboard/`, which the dashboard stage copies. `cargo test -p karb-server --locked --test docker_embeds`. `grep -rn "crates/" web/dashboard/src/lib/screens web/dashboard/src/routes/control web/dashboard/src/routes/overview`: no import of a file outside `web/dashboard/`.
- [ ] **Step 4: The whole set, before any push, to the end.** `df -h /` first; under 40 GB free, stop and report which of these were left to CI. In this order:
  1. `cargo fmt --all --check`.
  2. The three clippy runs of `ci.yml`: `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo clippy --workspace --all-targets --locked --features cad -- -D warnings`.
  3. `cargo test --workspace --locked --no-fail-fast`.
  4. The legs that leave modules out: `cargo test -p karb-server --locked --no-default-features`; `cargo test -p karb-server --locked --no-default-features --features leads`; `cargo test -p karb-modules --locked --no-default-features`. `operator_home.rs` and `screens.rs` have no feature gate and must pass in each. The fleet module is in every build; if a later change puts a module this plan's tests need behind a feature, the test goes behind `#[cfg(feature = "…")]` like its neighbours.
  5. `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`.
  6. `grep -rnE "innerHTML[^;]*\.replace\(|\.replace\(/<" web/dashboard/src web/dashboard/e2e`: no new hit (the one in `ViewTree.test.ts` was there before).
  7. Under the lock, without `--update-snapshots`: the whole dashboard e2e (both projects), then the site e2e (`pnpm -C web/dashboard e2e:site:docker`; nothing it draws is touched; if its Linux build fails on code that is not in this branch, run it from a fresh copy of the committed tree and say so).
  Write down each run and its result, with the counts.
- [x] **Step 5: The founder's look** (local, not a gate). Copy `operator-home-1280-light.png`, `operator-home-360-light.png` and `operator-home-empty-360-light.png` to `.claude-drafts/ui-program/screens/`, and name the paths in the pull request and the report.
- [ ] **Step 6: The issues for steps 2 and 3** (the last box of the issue's acceptance). File them with `claude-issue new <slug>` and `claude-issue file <slug>` (read `~/.claude/docs/claude-issue.md` first), each naming what "What step 1 leaves ready" says, and link them from issue #804 (operator home) with `~/.local/share/karbaft-ops/gh-karbaft issue-comment`.
- [x] **Step 7: Push and open the draft.** `git push -u origin feat/804-operator-home`; `gh pr create --draft --base dev --head feat/804-operator-home --title "feat(dashboard): the operator home, one read-only screen for decisions, hosts and sites, site requests and money, from a view document (#804)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (the four blocks, H1 to H19 in a table); `Part of #804`; the box (control room); how it was checked (each run and its result; that no kernel file changed; that no existing PNG moved; the 28 new baselines and what was seen; the diff of `views.json`; the proof of the move; Task 0's differences); what the product guarantees and which test proves it; how to switch back; that it needs no label. Report the number with a description in parentheses, and stop: no merge.

---

## Proof

**New files that are pictures (28), each made by `chromium`, opened and looked at:**

- `web/dashboard/e2e/__screenshots__/catalog.spec.ts/{view-section,inbox-list,host-list,request-list,wallet-figures}-{360,1280}-{light,dark}.png` (20).
- `web/dashboard/e2e/__screenshots__/operator-home.spec.ts/operator-home-{360,1280}-{light,dark}.png` (4) and `operator-home-empty-{360,1280}-{light,dark}.png` (4).

**Expected to move, each named, with why:**

| File | Change | Why |
|---|---|---|
| `web/dashboard/e2e/fixtures/views.json` | regenerated | Five Definitions and four reads more; the diff is read at each step and pasted |
| `web/dashboard/e2e/catalog.spec.ts` | two lists | Five entries, four of them also drawn through the tree |
| `crates/server/tests/views.rs`, `catalog.test.ts`, `ViewTree.test.ts` | three counts and one list of reads | 10 becomes 15; 3 reads become 7 |
| `crates/server/tests/screens.rs` | the list of documents and one word prop | Two files more; `more` is a word |
| `web/dashboard/src/routes/+page.svelte` | becomes `SiteOverview.svelte`, same bytes; a new `+page.svelte` of about 20 lines | The home address chooses |
| `web/dashboard/src/routes/overview.test.ts` | one import line | It tests the same file under its new name |
| `KERNEL.md` | one cell | A consumer of View |

No existing PNG, golden or schema fixture is refreshed. No existing spec but `catalog.spec.ts` is edited.

## Back-out

To put the home address back without removing anything: set `OPERATOR_HOME_FIRST` to `false` (one line; then `/` is today's on every site, with no wait). To remove the part: revert the pull request. Nothing is stored: no migration, no row, no setting. If #805 (the assistant answers with views, stage 6b-3) or a later step has offered one of the new views to the assistant or bound one elsewhere, revert that first.

## The kernel line estimate and the size

| Where | Lines (about) |
|---|---|
| Kernel (`crates/core`) | **0**. No claim file, no label |
| Server data: five Definitions with their fixtures, four reads | 700 (JSON) and 50 (Rust) |
| Server tests: `operator_home.rs`, and edits of `views.rs` and `screens.rs` | 250 |
| Dashboard code: three components, five catalog files, the registry, `operatorItems.ts`, `apiReads.ts`, `home.ts` with its twin, `screens/index.ts`, the gate, the frame, three pages, two menus | 900 |
| The two documents | 110 |
| Dashboard tests: `blocks.test.ts`, `operatorItems.test.ts`, `home.test.ts`, `screens.test.ts`, the spec and its mock | 950 |
| Records | 40 |
| Pictures | 28 new PNGs |

**An honest estimate: two working days of one agent session, three if the rows or the cards need a second pass at 360 px.** By task: 0 about one hour (install, build, base checks), 1 one and a half, 2 one and a half, 3 three, 4 one, 5 one and a half (Docker, twenty pictures to look at), 6 two and a half, 7 one and a half, 8 three, 9 two, 10 three (the whole set runs to the end, both e2e suites). In all about 3,000 lines, data and tests included, which is close to three times stage 6b-2, mostly because of finding 1: five Definitions with their catalog entries and pictures where the issue expected none.

## What step 1 leaves ready for steps 2 and 3

- **Rows that can be acted on.** A request row's `key` is the record's id and an inbox row's is `<source>:<id>`, so an action can name its row. The states that step 2 acts on are already told apart: `requested` (accept), `link_failed` (send the setup link again).
- **A place for a block's action.** `view-section` is the frame of a block; a later prop or a slot can hold "make a demo".
- **A decision step 2 must take first.** `check_view` refuses `on` on every view node, for a person too. Step 2 either changes the kernel (the first view that acts, as the 0670 record's "What waits" says, with the founder's `core-change` label) or hands the component its command runner with the read's answer, as the Daftar screen does (Z8 of the stage 6b-2 plan). And "send a setup link again" needs #797 (reissue an owner's unused setup link), #799 (the agent's relink verb) and #801 (send the setup link again from the demo page) merged.
- **A block per new read.** Step 3 (runs, their owners and budgets) is one more read (a name for the route that lists runs then; no `/v1` route lists them today), one function that makes its rows and, until a view may name several reads, one more list Definition over `StatusList`. No new component.
- **Reads the assistant could draw.** When #805 (the assistant answers with views, stage 6b-3) has merged, a block view can be offered to the assistant in its opt-in list, and its frame's read-once walk can replace the rule that each read is bound by one node. Not done here.
- **The kernel option.** If the founder lets a view Definition name several reads, `inbox-list`, `host-list` and `request-list` fold into one `status-list`, and `wallet-figures` into `stat-card`. The component, the rows and the document's shape stay.
- **A fleet inbox source.** If a request that waits for accept should also stand in the inbox, the fleet module can register an inbox source through the SDK (a module change, not a kernel one). Until then the requests block shows it first.

## What is not hidden

- **The issue expected a screen that is only data. It is not.** Five view Definitions, three components and five catalog entries are new, because a view type reads one read. The pull request says so.
- **Three Definitions have the same props.** They differ in their read, their words and their fixtures. That is the price of no kernel change, and it folds away when a view may name several reads.
- **Money is this site's wallet,** not the business's income from its customers. No route serves that today.
- **A request that waits for accept is not in the "waiting for a decision" block,** because the fleet module registers no inbox source. It is first in the requests block.
- **The requests block reads the newest 100 requests,** as the requests screen does. The inbox answers at most 100 items; the block's count is of what the route answered.
- **A block that fails has no retry of its own.** The header's refresh reads all four again.
- **A person with `fleet:read` and without `wallet:read` or `fleet_site_request:read`** sees that block's refusal in Persian where the block would be. Today only the owner uses the control room.
- **The home address waits for `GET /v1/site/info` on every site** before it draws (one small request). With the default off there is no wait.
- **`GET /v1/views` lists the four reads and five Definitions on every site,** as descriptions. `GET /v1/fleet/status` is still a 404 off the control room.
- **`/overview` and `/control` are addresses of the app on every site.** Off the control room the first is the same overview and the second asks none of the four reads.
- **The site overview asks `GET /v1/site/info` itself too,** as today, so the home address asks it twice on a customer's site. The file was moved, not edited, so that its sameness is provable.
- **The customer records of the fleet screen** (brand, "not registered") are not on the home: that is a second read (`fleet_customer_site`).
- **The words of eight document props exist twice,** in the message files and in the documents; a vitest fails when they drift.
- **The dashboard e2e gains about 65 tests** (30 of the gallery pages, 16 of the tree drawings, 18 of the new spec).

## Where issue #804 (operator home), the brief and the code disagreed (the code wins)

1. **Issue: "a new screen is data, not hand-written markup."** Only for facts of `bazdid.overview` and `daftar.browse`. See finding 1.
2. **Issue: four blocks "each over a read that exists today."** The four routes exist. No declared read exists for any of them: `crates/server/src/views.rs` declares three (`bazdid.overview`, `daftar.browse`, `daftar.row`).
3. **Issue, touch points: "the `fleet` module's reads."** The fleet module has no route and no read. The hosts' status is served by the server (`crates/server/src/api/fleet.rs`), site requests by the generic entity route, and the module registers no inbox source.
4. **Issue: "only for a user who holds the control-room permission."** There is no permission of that name. The code has `fleet:read` (the status), `fleet:request` and `fleet:accept` (the commands), `fleet_site_request:read` (the list) and `wallet:read`. Three of the four routes are each site's own and are served on every site.
5. **Issue, step 2: "each one a command that exists."** `fleet.site.request` and `fleet.site.accept` exist. A command that sends a setup link again does not exist on `dev`; and a view node may carry no `on`.
6. **Issue: four numbers listed beside issue numbers as "send an owner's setup link again".** #796 (the design of the relink job), #797 (reissue an owner's unused setup link), #799 (the agent's relink verb) and #801 (send the setup link again from the demo page) are pull requests, all open; their issue is #355 (send the owner's setup link again when the SMS failed).
7. **Issue: #378 (server dashboard) and #377 (sales loop) "stay on hold except for the slices named here."** The open pull request #818 (the sales loop and the server dashboard come off hold, FD-59) says the founder lifted the hold for both on 2026-12-22.
8. **Issue: "money and usage."** The reads are the operator site's own wallet and model calls. See finding 2.
9. **Brief: "the fleet module may be absent in some builds."** It is compiled into every build: `crates/modules/all/src/lib.rs` pushes `Fleet` with no feature, and `karb-module-fleet` is a plain dependency of `karb-server`. What is behind features is `crates/server/tests/views.rs` (`leads` and `shop`), which is why the permission test has its own file.
10. **Brief: the entries a block would be are "stat card, data table, list and detail, view grid and stack".** Of these only `view-stack` is used; the others cannot bind the four reads.
11. **`docs/adr/README.md` says a record's title is written with a dash;** the one record numbered by issue (`0670-screens-on-the-tree.md`) is written with a colon. The new record follows the file.

## How this plan was checked

Read in the worktree of this branch at `4bdbcc51`, reading and `grep` only, nothing compiled or run. Server: `crates/core/src/view.rs` (all of `ViewDecl`, `ReadDecl`, `register`, `register_read`, `check_with`, `bind_check`, `props_check`, `schema_check`), `crates/core/src/definition.rs` (the vocabulary, `check_schema`, `ensure_schema`), `crates/core/src/wallet.rs: status`, `crates/core/src/module.rs: is_enabled`; `crates/server/src/views.rs` and every file of `crates/server/src/views/` (their `reads`, `accepts`, fact props, fixtures); `crates/server/src/api/{mod,fleet,inbox,wallet,ai_usage,outbox,overview,entities,site,views,daftar}.rs` with each permission check; `crates/server/src/app.rs` (where `views::install` is called); `crates/server/tests/{screens,views,fleet,docker_embeds}.rs` in full or in the parts named, and the test names of `inbox_api.rs`, `wallet_api.rs`, `entities_api.rs`, `overview.rs`; `crates/modules/fleet/src/{lib,request}.rs`, `crates/modules/all/src/lib.rs`, the features of `crates/server/Cargo.toml` and `crates/modules/all/Cargo.toml`; `.github/workflows/ci.yml` (the legs and the three clippy runs); `deploy/Dockerfile` (the copies); `docs/adr/0047-views.md`, `0670-screens-on-the-tree.md`, `README.md`; `KERNEL.md` (the View row); the stage 6b-2 plan in full and the stage 6b-3 plan's decisions, frame and tasks 8 and 9. Dashboard: every file of `src/lib/view/` and `src/lib/screens/`; `src/lib/api/{views,fleet,inbox,wallet,aiUsage,outbox,overview,site,auth,core}.ts`; `src/lib/menu.ts`, `src/lib/i18n.ts`, `src/lib/jalali.ts`; `src/lib/components/{catalog.ts,catalog.test.ts,index.ts}`, `data/{StatCard.svelte,StatCard.catalog.ts}`, `patterns/ReportPanel.data.ts`, `frame/SideNav.svelte` (the sections), the props of `PageHeader`, `Link`, `Badge`, `EmptyState`, `ErrorPanel`, `Ltr`, `Skeleton`; `src/lib/messages/{fleet,usage,shell,en/fleet,en/inbox,en/usage}.ts`, `en.test.ts`, `src/routes/inbox/messages.ts`; `src/routes/{+layout.svelte,+layout.ts,+page.svelte,menu.ts,overview.test.ts,layout.test.ts}`, `fleet/{+page.svelte,menu.ts,fleet.test.ts}`, `fleet/requests/+page.svelte`, `inbox/{+page.svelte,logic.ts,menu.ts}`, `usage/+page.svelte`, `wallet/+page.svelte`, `login/+page.svelte` (where sign-in lands), `dev-kit/catalog/[id]/+page.svelte`; `e2e/{fixtures.ts,overview.spec.ts,overviewMock.ts,fleet-requests.spec.ts,screens.spec.ts,gallery.spec.ts}`, the lists of `catalog.spec.ts`, `playwright.config.ts`, `package.json`, `scripts/e2e-docker.sh`, the baseline folders. On GitHub, read only: issue #804 (operator home); the titles of #353 (provisioning that pushes progress), #262 (the demo fleet) and #355 (send the owner's setup link again); the list of open pull requests, and the files of #805 (the assistant answers with views, stage 6b-3), #790 (say why an accepted site request waits), #801 (send the setup link again from the demo page) and #818 (the sales loop and the server dashboard come off hold).

**Not determined, because nothing was run:** whether the fleet module is enabled on a fresh `Config::minimal` site (Task 1 finds out and says what to do); the exact picture of two sections side by side at 1280 and of three stat cards in half that width (Task 9 looks, and the layout is two JSON props); whether the existing specs that open `/` settle on the overview with no change now that the page waits for one answer first (Task 9 Step 4 proves or refutes it); whether `svelte-check` accepts the JSON import of a document whose `arguments` is empty with today's cast in `screens/index.ts`; whether the inbox route's own order is oldest first (the inbox screen says so; the block keeps the route's order either way); whether #805 (the assistant answers with views, stage 6b-3) merges before this is built and what it changes in `check_view` for a person (Task 0 Step 3); the day the plan is committed and so its file name.

## Build notes (2026-12-22)

Built on `e84f5401`, which is `dev` at `d8d4e992` plus the commits of #805 (the assistant answers with a view, stage 6b-3). Where the build differs from this plan, the code won and the task's intent holds:

1. **`entries`, not `rows`.** The list prop of the three list views and the field of their reads are named `entries`. `crates/server/tests/views.rs: the_views_route_carries_no_row_value` holds that no object of the served list carries a key named `rows` beside a ranking's, and that rule is kept as written.
2. **`subLtr`.** A row may mark its second line left to right too, for the host name under a site's domain.
3. **A section's `href`** takes path segments only, with no empty segment: `^/([a-z0-9_-]+(/[a-z0-9_-]+)*)?$`.
4. **Requests in progress** are every state but `ready` and `suspended` (a failed one for seven days), so a state added later shows under its own name. For today's nine states the result is H6's.
5. **A failing or silent host's second line** counts only its sites; how many are not ready is said only for a host whose report is current.
6. **The money block's cards** wrap as a row of cards at least 11rem wide, in place of `ViewGrid`'s columns: an amount in rial stays on one line, and a card left alone on the last row takes the whole row.
7. **Files this plan did not list:** `web/dashboard/src/lib/menu.test.ts` (it pins the control room's menu, which gains `/overview`), `messages/guides.ts` with its twin (every menu screen has a screen guide: `/control` and `/overview`), and `routes/home-off.test.ts` (the off state of `OPERATOR_HOME_FIRST`).
8. **`ViewTree.test.ts: renders each fixture through its registered component`** says how long it may take (30 s): it draws every fixture twice, and the catalogue now holds 37.
9. **The base.** Under #805 `check_view` gained rules for the assistant's trees and an offer per view; a person's tree is checked as this plan read it, and none of the five new views is offered to the assistant. `ENTRIES` in `catalog.spec.ts` had gained `answer-view`. #790 (say why an accepted request waits) is merged: `FleetStatus` gained `zone` and `provision_blockers`, which the home does not read. #818 (the sales loop and the server dashboard come off hold) is merged. #801 (send the setup link again from the demo page) is open; `api/fleet.ts` and `messages/fleet.ts` are read and not edited. `silence` and `isCurrent` are at lines 117 to 127 of `routes/fleet/+page.svelte`.
10. **Task 1.** The fleet module is enabled on a fresh `Config::minimal` site and `fleet.site.request` runs through `POST /v1/commands`, so neither fallback was needed.
11. **Task 5.** A run without a baseline leaves the picture it drew; those files were deleted before the baselines were made on purpose with the update flag. The same for Task 9.
12. **Task 10 Step 5.** The eight pictures of the screen were copied for the founder's look, outside the repository.
13. **Task 10 Step 6** is not done by the build: the text of the two issues was handed to the session that files them.
14. **Task 10 Step 4, what ran on the build machine and what was left to CI.** Ran to the end on the branch's head: `cargo fmt --all --check`; the three clippy runs; `cargo test --workspace --locked --no-fail-fast` (303 result lines, all ok: 3040 passed, 0 failed, 9 ignored); `pnpm check`, `test` (96 files, 1212 tests), `lint:styles`, `tokens:check`; the whole dashboard browser suite in Docker, both projects, no update flag (822 passed, no picture changed). Left to CI, because free disk on the build machine fell under this plan's 40 GB line while another build was running there: the three legs that leave modules out (`cargo test -p karb-server --no-default-features`, the same with `--features leads`, `cargo test -p karb-modules --no-default-features`) and the site suite. `operator_home.rs` had passed with `--no-default-features` when it was written (Task 1).
