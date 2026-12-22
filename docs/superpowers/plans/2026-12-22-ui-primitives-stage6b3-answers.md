# UI Primitives Stage 6b-3: The Assistant Answers with Catalogue UI, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**The kernel changes.** This part touches `crates/core/src` and adds one migration, so the pull request needs the founder's `core-change` label (never add it), one claim file under `crates/core/line-budget/` and one decision record. Estimate: about +520 kernel lines (expect +400 to +700).

**Goal:** In the assistant screen (`/agent`), a reply can carry a small view under its text: a few stat cards, a panel with a chart, a table of records. The view is a `Node` tree under a root of type `view`, built by the model through one tool (`view__show`: operations by id on an empty view, or on the view of the previous answer), made only of catalogue entries the assistant is offered, and checked by the kernel with stricter rules than a person's tree. Every figure in it is a path into a declared read; the dashboard reads the values when the view is drawn, as the signed-in person, through the routes that already serve those screens. The model never receives a value through this path and can never write one. The text reply stays and is always there; Bale and the hub receive only the text.

**Architecture:** The kernel's check (`crates/core/src/view.rs`) gains the assistant's stricter rules and an opt-in list of what the assistant may place (an "offer" per view, with the read fields that fit each fact). A new kernel file `crates/core/src/agent/answer.rs` holds the two tools of a turn that can draw views (`read__views`, the catalogue; `view__show`, the view), the repair loop's bound and the model-facing error hints; `crates/core/src/agent/turn.rs` gets four small seams (the tools, the tool branch, the outcome, the store). The checked tree is stored with its reply in a new nullable column `agent_message.view`: types, words, binds and paths, never a value. The server offers the tools only when the caller says it can draw a view (`ChatIn.views`, sent by `/agent` alone), hands the turn the tables the person may open, returns the tree in the chat reply and with each stored message, and re-checks an old tree before serving it. The dashboard draws a message's view in a frame (`AnswerView`) that reads each distinct read once, shows one waiting state, one failed state with a retry and one empty state for the whole view, and gives the tree read-only loaders.

**Tech Stack:** Rust 2024, serde, serde_json, sqlx (SQLite), axum; SvelteKit 2 with Svelte 5 runes, vitest with jsdom and `@testing-library/svelte`, Playwright 1.66. No new dependency.

**Spec:** the stage 6 index `2026-12-21-ui-primitives-stage6.md` (part 6b-3; X11 how a view gets data, X12 actions, X13 the message shape, X14 streaming, X15 repair, X16 facts, X17 where views show, X18 limits; the seams table; the contracts rows for 6b-3); ADR 0047 (`docs/adr/0047-views.md`); the 6b-1 plan (Y7, Y11, Y12) and the 6b-2 plan (Z1 and its "What waits"); the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` (operations by id, a flat id-addressed projection, server-owned facts, a preview only of complete operations, validation errors as a repair loop, and the refusals); FD-27 (everything visible is a catalog entry).
**Status:** part of stage 6, approved by the founder on 2026-12-21 with the index's defaults ("All yes"). The decisions W1 to W22 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b3-answers` at `579ee069` (`origin/dev`, branch `feat/ui-answers`, clean); `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b2-screens` at `359d35fb` (branch `feat/ui-screens`, pull request #780 (the Bazdid overview and the Daftar table screen drawn from documents)); and, through git only, three open AI-lane branches that edit the same kernel file: `origin/feat/685-stage2b`, `origin/feat/628-read-projection`, `origin/feat/628-ai-gate`. Reading and `grep` only; nothing compiled, nothing run.

## The pull request

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 6b-3 The assistant answers with UI | `feat/ui-answers` | `dev` | The assistant's stricter check and its offered catalogue; `view_prefix`; the tools `read__views` and `view__show`; the repair bound; the stored view per reply (one column); the chat reply and the conversation carry the tree; the conversation draws it in a frame with one waiting, failed and empty state; a new catalog entry for the frame | New only in `/agent` replies that carry a view. A turn from the page editor, from Bale or from the hub is offered no view tool and answers as today | About +520 lines, a migration: needs the founder's `core-change` label |

One pull request into `dev`, body saying `Part of #670`, opened as a draft.

**One pull request or two slices.** Recommended: **one**. The founder's value (an answer with cards, a chart and a list) needs the tool, the check, the store and the drawing together; nothing smaller shows him anything. The one piece that can wait without hurting the rest is "change the last answer by id" (`on: "last"`, Task 6, about +45 kernel lines and three tests). It is its own task, last among the kernel tasks, so a builder who must stop early stops after Task 5 with a complete product, and Task 6 becomes a small second pull request with its own label. A split that leaves storage or rendering for later would cost a second label and a second CI round for a first half nobody can see.

## Global Constraints

- **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). If the base moves, report it; do not rebase a pushed branch. Never add the `core-change` label.
- **The repository is public.** Commits, the decision record and the pull request state what the product guarantees and which test proves it. They never list a weakness, a missing check or a way around one. Anything of that kind goes to the orchestrator in the private report.
- **Nothing visible changes outside an answer that carries a view.** At every commit, without `UPDATE_GOLDEN`, `UPDATE_FIXTURES` or `--update-snapshots`, every PNG under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/` and every golden under `crates/server/tests/fixtures/golden/` and `crates/core/tests/fixtures/` passes with its file untouched. The only files expected to move are named in "Proof for the founder".
- **A baseline is only ever written by the project `chromium`**, and a new baseline is made by deleting the file first. The screenshot comparison tolerates 0.2 percent of differing pixels (`maxDiffPixelRatio: 0.002` in `playwright.config.ts`), so a changed sentence may not show as a failure: a baseline that is meant to change is deleted and made again, and every new one is opened and looked at.
- **No regex over `innerHTML` or markup anywhere, tests included** (CodeQL flags it). A test that compares drawings uses `web/dashboard/src/lib/testing/drawing.ts` (added by #780 (screens from documents)) or removes nodes from a cloned tree and walks attributes. A test that proves text is drawn as text asks the DOM for elements; it never matches markup.
- **Facts only through a read; no new door to data.** The kernel and the server read no row value for a view. No data route is added. `GET /v1/views` is unchanged.
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` by `include_str!`, `include_bytes!`, `#[folder]` or `build.rs` needs its `COPY`. The one new embedded file is `crates/server/src/views/assistant.json`, inside `crates/`. The dashboard imports nothing outside `web/dashboard/`; the server test reads `web/dashboard/e2e/fixtures/answer.json` from disk at test time and embeds nothing.
- **Process-wide registries in tests.** The view registry is one. Every test file registers its own views under its own owner and type prefix through one helper (registering the same declaration again is a no-op) and never removes them; a test that needs a view to disappear registers and removes a view of an owner no other test uses. A test file that boots a site in the test process takes that file's one lock (`static ONE: tokio::sync::Mutex<()>`) only if the file also has tests that use stored pieces or that remove a view other tests use. The two new files that boot or share state are written so that neither applies; the plan says where.
- **Local runs.** `export CARGO_BUILD_JOBS=3`; one cargo target folder for this worktree alone (`export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stage6b3-target`; never a second worktree or feature set of another branch in it); `df -h /` before any command that compiles Rust, and **stop under 40 GB free** (take the dashboard-only steps, leave the Rust steps to CI and say so). Sums in `python3 -I -c`, never `bc` (an alias on this machine). `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree.
- **Docker e2e only under the standing lock**, as one shell command, with the real binaries (plain `mkdir` is an alias for `mkdir -pv` on this machine and never waits): `until /bin/mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap '/bin/rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; /bin/rmdir ~/.local/share/karbaft-ops/e2e.lock`. Below, "under the lock" means exactly that form. The Docker volume `karb-e2e-target` is shared by all worktrees: if the site-suite build fails on code that is not in this branch, run it from a fresh copy of the tree.
- Test passwords are built at run time from the process id and the clock (the helper `password()` in `crates/server/tests/views.rs` is the pattern). No constant password in a new test line.
- zsh is the shell: quote globs, use absolute paths. `pnpm`, never `npm`. Plain English in comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/agent.ts` with its English counterpart in `messages/en/agent.ts`. The kernel's Rust carries no industry word (`architecture.rs: f21_no_industry_terms_in_core`).

## Review Focus

1. **The model never holds a value** (Tasks 4, 7): the two tools read no row; a shown view answers the model with a count and an outline of ids and types; a refusal answers with pointers, codes and fixed sentences.
2. **Every figure is a path that fits** (Tasks 1, 3): for the assistant an `x-fact` prop holds `{{item.<field>}}` where the field is one the offer lists for that prop; no digit in any text; no `<` or `>` in any string.
3. **A view cannot act** (Tasks 1, 4, 8): `on` is refused as a key and as an operation; the two views that run a record's commands are not offered; the answer's loaders carry no command runner, value loader or reveal.
4. **The seam in `turn.rs` is small and nothing changes for a turn without views** (Task 4): `run_turn` and `run_bot_turn` keep their signatures and their tool lists; every existing test of `agent_turn.rs`, `agent_api.rs` and `bot_api.rs` passes unedited.
5. **What is stored** (Task 5): the kernel's own serialization of the checked tree, in the reply's row; an old tree is served only if it passes today's check.
6. **One state for the whole view** (Task 9): one skeleton, one error panel with a retry, one empty state; one request where several nodes share a read.
7. **No existing baseline moves** (Task 11): the `conversation` gallery entry gains no fixture and no version; the eight `agent-*` baselines of `content.spec.ts` pass unrefreshed.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `dev` at `579ee069` and on #780 (screens from documents).

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| W1 | The base, while #780 (screens from documents) waits to merge | **(a)** `dev`. This part uses five things #780 adds: the read fields `trend` and `ends`, `ends` as a fact, `label` on `view-grid`, the test helper `drawing.ts`, and the rule that only `chromium` writes a baseline. If #780 is on `origin/dev` when the build starts, take `origin/dev` in once before the first commit. If it is not, take `origin/feat/ui-screens` in once before the first commit and keep the pull request a draft until #780 has merged | (b) Build without #780: declare a chart field of this part's own and a local test helper | (b) declares the same read fields twice in two open pull requests and both would regenerate `views.json`; the lane's stacking rule already covers (a) |
| W2 | What `view.show` is | **(a)** A tool of the turn, named `view__show`, not a registered command | (b) A command `view.show` in the registry | It writes no business state, needs no permission of its own, and must never appear in `/v1/commands`, `/v1/agent/tools` or a changeset. "A view cannot run a command" stays literally true |
| W3 | Where the tool's code lives | **(a)** A new kernel file `crates/core/src/agent/answer.rs`, with four seams in `turn.rs` named by function | (b) Inside `turn.rs`. (c) A general "extra tool" seam in the kernel with the tool in the server | Three open AI-lane pull requests edit `turn.rs` (#763 (the assistant proposes record changes), #764 (read projection), #778 (the AI gate)), and the AI lane's package G moves the turn out of the kernel: one file goes with it. (c) is a new extension point with one consumer |
| W4 | Which turns are offered the tools | **(a)** Only a turn whose caller says it can draw a view: `ChatIn.views: true`, sent by the assistant screen alone; never together with a page context; never on the bot route | (b) Offer always and drop the view for Bale. (c) The index's "only in `variant="screen"`" | With (b) the model tells a Bale user to look at a chart that is not there (X17). `variant` is about layout (grow or scroll), and the page editor is told apart by its `context`, so an explicit flag says what is meant |
| W5 | Which operations | **(a)** Six of the twelve: `add`, `remove`, `move`, `set`, `variant`, `bind`. The other six are refused before anything is applied: `on` with `view.on`; `style`, `unwrap`, `wrap`, `pin`, `detach` with `view.op` | (b) X13 read loosely: let `unwrap` and `wrap` through (the view rules would apply them to a layout view) | A glance needs no wrapping; a small vocabulary gives fewer wrong calls; one code tells the model the operation is not offered. A test compares the six with `KINDS`, so a thirteenth kind forces a decision |
| W6 | Limits | **(a)** X18 as built (depth 8, 60 nodes, 24 children a node), plus at most 100 operations a call and 16 KiB for the stored tree | (b) X18 alone | A bound on what one call can make the server parse and store; a real answer is under 2 KiB |
| W7 | What the assistant may place | **(a)** Opt in, as data: one file `crates/server/src/views/assistant.json` names each view the assistant is offered and, for each fact prop, the fields of the view's read that fit it; installed through `view::offer`. On merge five of the ten: `stat-card`, `report-panel`, `data-table`, `view-stack`, `view-grid` | (b) Every view unless marked. (c) A block inside each view's JSON file. (d) A new vocabulary keyword on the prop | Safe by default: a view a module adds later is not placed by a model until someone says so. `list-detail` and `entity-form` run a record's commands as the person, so they wait for X12's later switch. The three bare charts wait because no declared read offers a field in their shape. The field lists turn "a path names a declared field" into "a path names a field that fits this prop", which the repair loop can then correct. (c) changes ten files and every `ViewDecl` literal; (d) grows the closed vocabulary and the served Definitions |
| W8 | "No literal figures" | **(a)** For the assistant, no digit (Latin, Persian or Arabic-Indic) in any text of any prop, at any depth, anywhere in the view. X16 had this only for text inside a repeat. A number is allowed only where the schema types a prop that is not a fact as a number (a table's page size, a height) | (b) X16 as written | The guarantee is "never written by the model". A label such as «فروش امروز ۱۲ میلیون» is a figure the model wrote. The cost is blunt and stated: a title cannot say «۳۰ روز گذشته»; the model writes «یک ماه گذشته» or says it in its text |
| W9 | "No markup" | **(a)** Two layers: the kernel refuses `<` and `>` in any string of an assistant's view (`view.markup`), and the dashboard draws every string as text (a test proves it) | (b) Rely on the drawing alone | The drawing already makes it safe; the refusal gives the model a clear answer and keeps stored trees clean |
| W10 | The values a filter may take | **(a)** The caller of the turn may hand it the values a filter accepts, as `"<read>.<filter>"` to a list of `{value, label}`. The server fills `daftar.browse.table` with the entity tables the person may read. A `where` outside the list is refused (`bind.choice`) | (b) The model guesses a table name. (c) A read tool in the kernel that lists tables | With (b) a wrong name passes the check and the person sees a failed view. (c) puts Daftar's catalogue behind the agent's dependencies. (a) keeps the kernel general and lets the repair loop fix a wrong table |
| W11 | How the model learns the catalogue | **(a)** A read tool `read__views`, called when it wants to draw: the offered views with their props, variants and fact fields, the reads with their filters and choices, the public sources, the limits and the six operations | (b) In `view__show`'s parameters on every request, as `x-blocks` rides on the page schema | Tokens are spent only in a turn that draws; no new vocabulary keyword. The generative-UI lesson "a slim catalogue in the prompt" |
| W12 | The repair bound, and what the person sees if a view never passes | **(a)** At most three refused `view__show` calls a turn (a first try and two repairs), inside the turn's `MAX_MODEL_CALLS` (6). A further call is answered `view.tries` without being checked. The reply goes out as text alone; the server adds no sentence, the tool's last answer tells the model to say that it could not draw the view. If the turn hits the cap of six calls with no view and nothing queued, the reply is a fixed sentence about the view, not `CAPPED_REPLY` (which speaks of a proposal) | (b) X15 as written: bounded only by the six calls. (c) The server appends a fixed sentence to the text | Three refusals leave a call for the text in every order the model can take. (c) makes the server write into the reply |
| W13 | A view with a blank text | **(a)** The text is required (X17): a reply that carries a view and is blank gets the fixed sentence «نما را زیر همین پیام گذاشتم.» | (b) Refuse the view | Bale, the hub and the event summary need text; the conversation hides an empty bubble today |
| W14 | Where the tree is stored | **(a)** A nullable column `view` on `agent_message`, set on the reply's row | (b) The index's table `agent_view (conversation_id, seq, tree)` | One row: the owner, the order and the 90-day retention (FD-11) hold by construction; no join, no second delete in the sweep, no reserved table name; Daftar masks an undeclared column of a listed table by default |
| W15 | A versioned document for the view | **(a)** No: each reply keeps its own whole tree; a follow-up stores a new tree with the new reply | (b) A `view` kind of the versioned Document (ADR 0043) | History is already there, by message. Documents have pins, revert and their own retention (pinned, newest 20, under 90 days), none of which a chat answer needs |
| W16 | An old view after the catalogue changes | **(a)** A stored tree is served and reused (`on: "last"`) only if it still passes today's check; otherwise the message comes back with its text alone | (b) Serve what was stored | A later release cannot make an old tree draw something that was never checked against it |
| W17 | When an old message's view reads | **(a)** The newest answer that has a view draws by itself; each older one shows a button «نمایش نما» and reads when it is pressed. Every drawn view carries one line saying that its figures were read now and that the assistant neither saw nor wrote them | (b) Every view reads when the conversation loads | A long conversation does not fire a read per old answer; and the button makes plain that an old answer shows today's data, since no value was ever stored |
| W18 | What an answer's loaders may do | **(a)** Read only: no command runner, no value loader, no reveal of a masked cell. To edit or reveal, the person opens Daftar | (b) What the Daftar screen passes | "A view cannot run a command" must hold on the dashboard too. Reveal is the person's own audited step and stays on the screen made for it |
| W19 | FD-27 for the new drawing | **(a)** A new catalog entry `answer-view` for the frame, with its own fixtures and four new baselines. The `conversation` entry gains a prop in its facts and no fixture, and its version stays | (b) The index's "a fixture with a view" in `Conversation.catalog.ts` | The gallery page of an entry is screenshotted whole and shows the version in its summary line: (b) moves the four `conversation-*` baselines |
| W20 | Where the new tests live | **(a)** New files: `crates/core/tests/agent_answer.rs`, `crates/server/tests/answers.rs`, `crates/server/tests/agent_answers.rs`, `web/dashboard/src/lib/view/answer.test.ts`, `web/dashboard/e2e/answers.spec.ts` | (b) The index's `agent_turn.rs`, `agent_api.rs`, `bot_api.rs`, `conversation.spec.ts` | The open AI-lane pull requests edit `agent_turn.rs` and `agent_api.rs`. The assistant screen's e2e lives in `content.spec.ts`; a new spec keeps that file untouched |
| W21 | What `view_prefix` shows (X14) | **(a)** The latest state that passes the whole check: of the operations that are whole and apply in order, the longest prefix whose tree passes `check_view` | (b) Every prefix that applies, checked or not | A preview must never draw a tree the check has not passed; a state between two operations (a card added before its `bind`) is skipped, not shown |
| W22 | The decision record | **(a)** `docs/adr/0670-answers-with-views.md`, two-way, with no row added to `docs/adr/README.md` | (b) Amend ADR 0047 | Records are numbered by issue since 2026-12-22 and the release pull request writes the rows; ADR 0047 lists this part under "What waits" |

## What an answer needs, and where the code stands

| What an answer needs | On `dev` at `579ee069` | This part |
|---|---|---|
| A check for a tree the assistant wrote | `view::check_view(root, Writer::Assistant)`: smaller limits, no `on`, a fact is a path, no digit in a repeat's text | Stricter (W7, W8, W9) and an empty view refused |
| The page's operations on a view tree | `view::apply`, `view::rules`, `TreeRules` | Used as built; six of twelve offered (W5) |
| Errors the model can act on | `view::apply` puts the code in the message's place | A fixed sentence per code, written for the model, in `answer.rs` |
| A tool in the turn | `toolbox`, `run_tool`, `read_tool` in `turn.rs`; read tools `read__pages`, `read__page`, `read__brain`; write tools only from `SIMULATED_COMMANDS` | `read__views` and `view__show` beside them, offered on request (W4) |
| A read that fits a chart | `bazdid.overview` offers numbers and arrays of numbers; nothing fits `report-panel.data` or a chart's series | #780 (screens from documents) adds `trend` and `ends`; this part lists which field fits which prop (W7) |
| A table the person may open | `GET /v1/daftar/tables` (signed in; an entity table also needs `<type>:read`) | The same list reaches the turn as the choices of `daftar.browse.table` (W10) |
| A place to keep the tree | `agent_message (conversation_id, owner, seq, role, content, at)`, swept at 90 days | One column (W14) |
| The reply and the history | `POST /v1/agent/chat` answers `{conversation_id, reply, changeset_id}`; `GET /v1/agent/conversations/{id}` answers `{messages: [{role, content}]}` | Both carry the tree |
| One waiting, one failed, one empty state; one request for a shared read | `ViewNode` draws a skeleton or an error panel per bound node, with no retry; `apiReads` asks once per node; `apiReads` is used by no screen | The frame `AnswerView` (Tasks 8, 9): the four things the 6b-2 record lists under "What waits" |
| Text only for Bale and the hub | `api/bot.rs` answers `{reply, conversation_id, changeset_id, review_url}`; the hub's `Chat` reads those four | Unchanged; a test proves no view tool is offered and no view is answered |

## The message shape (X13)

Two tools exist only in a turn that can draw views.

**`read__views`**, no input. It answers the assistant's catalogue as JSON: `views` (each offered view's `type`, `label`, `description`, `props` (its schema), `variants` (ids), `holds_views`, `reads`, and `facts`: for each fact prop the fields that fit), `reads` (each read an offered view names: `name`, `label`, `shape`, `filters`, and `choices` where the caller gave them), `sources` (each public source: `name`, `label`, `fields`, `filters`, `max_limit`), `limits` (`{depth: 8, nodes: 60, children: 24, ops: 100}`) and `ops` (the six). It holds descriptions only: no fixture, no row, no value.

**`view__show`**, input `{ops: [...], on?: "last"}`.

- `ops` are the page's operations (`ChangeOp`), parsed one by one. Without `on` they apply to an empty view (the root has the empty id, so `parent: ""` is the view itself). With `on: "last"` they apply to the latest view of this conversation: the one shown earlier in this turn if there is one, else the stored view of the latest reply that has one and still passes the check (Task 6).
- Allowed: `add`, `remove`, `move`, `set`, `variant`, `bind`. Refused: `on`, `style`, `unwrap`, `wrap`, `pin`, `detach` (W5).
- Limits: at most 100 operations; after applying, depth 8, 60 nodes, 24 children a node; the serialized tree at most 16 KiB; at least one node.
- The tree is checked once, at the end, by `view::apply(.., Writer::Assistant)`, then against the turn's choices.
- A second valid call in one turn replaces the first; a refused call leaves what was shown before as it was. One view per reply.

What the model reads back:

- Shown: `{"shown": true, "nodes": 8, "outline": [{"id": "", "type": "view", "children": ["totals", "trend", "posts"]}, {"id": "totals", "type": "view-grid", "children": ["visitors", "views", "bounce"]}, ...]}`. The outline is the flat, id-addressed projection of the tree (ids, types and child ids, no prop), so a follow-up can name a node without rebuilding the tree from its own earlier calls.
- Refused: `{"error": "the view was not shown", "errors": {"<pointer>": {"code": "<code>", "message": "<one sentence>"}}, "tries_left": 2}`, the same shape `page__change` answers today (`simulation_error`).

What the server answers the dashboard: `ChatReply.view` is the root node (or `null`), and a stored message carries `view` when its reply has one.

## The assistant's check: each refusal and what the model reads

Pointers are `/ops/<n>/...` for a problem in the call and `/view/children/<i>/...` for a problem in the tree. "New" marks what this part adds; the rest is on `dev`.

| What is refused | Code | Pointer | The sentence the model reads |
|---|---|---|---|
| `ops` is not a list, or an operation is not whole | `type` | `/ops`, `/ops/n` | the parser's own message for that operation |
| An operation that is not offered (new) | `view.op` | `/ops/n/op` | "a view takes add, remove, move, set, variant and bind only" |
| `on` as an operation or on a node | `view.on` | `/ops/n/op`, `.../on` | "a view cannot run anything: leave `on` out" |
| More than 100 operations, or a tree over 16 KiB (new) | `view.size` | `/ops`, `/view` | "a view is a glance: fewer operations, fewer nodes, shorter text" |
| `on: "last"` with no earlier view (new) | `view.last` | `/on` | "this conversation has no earlier view: build one without `on`" |
| A fourth try in one turn (new) | `view.tries` | (the call) | "no more attempts in this turn: answer in text and say that you could not draw the view" |
| A node named by an operation does not exist, the root is named, an id is taken or malformed | `node.not_found`, `node.root`, `node.taken`, `node.id` | `/ops/n/id`, `.../id` | the operation's own message ("no node with this id", ...) |
| Over the limits | `node.depth`, `node.count`, `node.children` | `/view` | "at most 60 nodes, 8 levels and 24 children in one node" |
| A type that is not a view | `block.unknown` | `.../type` | "no view of this type: use a type `read__views` lists" |
| A view the assistant is not offered (new) | `view.not_offered` | `.../type` | "this view is not offered to you: use a type `read__views` lists" |
| A view inside a view that holds none | `node.parent` | the node, or `/ops/n/parent` | "only a layout view holds other views" |
| `style` | `style.not_allowed` | `.../style` | "a view takes no style; a layout view's room is its `gap` prop" |
| A piece version | `composition.version` | `.../version` | "a view has no version" |
| A variant the view does not have | `view.variant` | `.../variant` | "not one of this view's variants" |
| A `bind` on a view that reads nothing | `node.bind` | the node | "this view reads nothing: leave `bind` out" |
| A malformed `bind`, a read the view does not name, a filter the read does not declare or a value that is not a literal, a limit out of range | `bind.shape`, `bind.source`, `bind.where`, `bind.limit` | `.../bind...` | "`bind` is {from, where, limit}: `from` is the read this view names, `where` holds the read's filters with plain values" |
| A filter value the turn was not offered (new) | `bind.choice` | `.../bind/where/<filter>` | "not one of the values `read__views` lists for this filter" |
| A repeat with other than one child, or a `bind` inside a repeat | `repeat.child`, `repeat.nested` | `.../children`, `.../bind` | "a layout view that binds a source holds exactly one child, and nothing inside it binds" |
| A literal on a fact prop | `view.fact` | `.../props/<prop>` | "a fact is never written: give a path {{item.<field>}} into the node's read" |
| A digit in any text (new outside a repeat) | `view.fact` | `.../props/<prop>` | "no digit in a text: the figures come from the read, and your reply may name the period in words" |
| A path where none may be, a path that is not `item.<one field>`, a field the read does not declare | `view.path`, `expr.path`, `expr.root`, `repeat.field` | `.../props/<prop>` | "a path is {{item.<field>}} on a fact of a node that binds a read, or on a text inside a repeat" |
| A declared field that does not fit this fact (new) | `view.field` | `.../props/<prop>` | "this fact takes one of the fields `read__views` lists for it" |
| `<` or `>` in a string (new) | `view.markup` | `.../props/<prop>` | "plain text only" |
| A prop the view does not have, a missing required prop, a wrong type, a value outside an enum or a range | the schema keyword (`additionalProperties`, `required`, `type`, `enum`, `minimum`, ...) | `.../props/<prop>` | one fixed sentence per keyword ("this view has no such prop", "a required prop is missing", ...) |
| A view with no node (new) | `view.empty` | `/view` | "an empty view is not shown: answer in text" |

A key the node format does not know (for example `html`) is not an error and is not kept: what is checked and stored is the kernel's own serialization of the tree, which holds only `id`, `type`, `variant`, `props`, `bind` and `children`.

## The repair loop (X15)

1. A refused `view__show` returns its field errors in the tool result, in the turn. The model corrects the operations and calls again. Nothing is repaired by the server: a model's output is never rewritten (the program's rule; the lesson's "lossless fixes" is not taken).
2. A turn counts refusals. After the third (`MAX_VIEW_TRIES`), the tool answers `view.tries` without checking, so the calls left go to the text. With the catalogue read first, the worst order is: `read__views`, three refused calls, the text: five model calls of six.
3. If no view passed, the reply is the model's text alone: `ChatReply.view` is `null`, nothing is stored beside the messages, and the conversation shows a plain answer. The server adds no sentence (W12). If the cap of six calls is reached with no view and nothing queued, the reply is the fixed sentence `NO_VIEW_REPLY` («نتوانستم نما را بسازم. پاسخ را به‌صورت متن بپرسید.»).
4. A view that passed stays with the reply even if the turn then reaches the cap.

## Storage

- **The migration:** `crates/core/migrations/<UTC time, YYYYMMDDHHMMSS>_agent_message_view.sql` (the builder takes the time from `date -u +%Y%m%d%H%M%S` when the file is made; `sqlx migrate add agent_message_view` writes the same form), with its checksum in its own file `crates/core/migrations/frozen/<the same name>.sql.sha256` (`shasum -a 256 <file>.sql > frozen/<file>.sql.sha256`, run in the migrations folder; the folder `frozen/` does not exist on `dev` yet unless #766 (subscriptions) has merged). `FROZEN.sha256` is closed and is not edited. No table is created, so `RESERVED_TABLES` in `crates/core/src/module.rs` does not change.

```sql
-- The view an assistant's reply carries (UI primitives stage 6b-3): a JSON
-- view tree as the kernel checked it. It holds types, words, binds and
-- paths, never a value read from the business's data. NULL: text alone.
-- Owner data like `content`: it goes with its message.
ALTER TABLE agent_message ADD COLUMN view TEXT;
```

- **What is stored:** `serde_json::to_string` of the checked `Node`, on the row of the reply (the last message of the turn). Types, ids, variants, literal props (words without digits or markup, enum values, layout numbers), `bind` (`from`, literal `where`, `limit`) and paths. Like the history, it is the owner's own restored text (ruling S2-R4): a search text the person asked for is kept as they wrote it. No value read from the business's data can be in it, because nothing reads one.
- **Who may read it:** the conversation's owner, as today (`agent::conversation` answers `None` for anyone else).
- **How an old view is drawn:** `GET /v1/agent/conversations/{id}` returns the tree with its message if it still passes today's check (W16). The dashboard draws it on request (W17) and reads then, as the person looking, with their permissions at that moment: a table they may no longer open answers 403 and the view shows its failed state; a masked column is masked.
- **Retention:** with its message, 90 days (FD-11), by the same `DELETE` in `crates/core/src/retention.rs`. No new line there.
- **Daftar:** `agent_message` is listed with five visible columns (`crates/core/src/daftar/catalogue.rs`); an undeclared column of a listed table is masked, so `view` is masked like `content`.
- **The event log:** the `agent.turn` event gains `"view": true` only when a view was stored. It never holds the tree.

## Rendering in the conversation

The 6b-2 record (`docs/adr/0670-screens-on-the-tree.md`, "What waits") names four things a view with no route around it needs. All four are built in the frame, not in `ViewTree`, `ViewNode`, `registry.ts` or `apiReads.ts`, which stay as they are.

1. **One request where several nodes share a read.** `loadAnswer(root, reads)` walks the tree, takes each node's `bind`, decides what it asks by the node's renderer (`VIEWS[type]`: a container asks for items, `takes: 'records'` for a records source, else one item), and asks each distinct `(kind, from, where, limit)` once. Four cards and a panel over `bazdid.overview` are one request.
2. **One waiting state for the whole view.** While any answer is pending the frame draws one skeleton with `aria-busy`. When all have answered it hands `ViewTree` a provider made of the answers (`loadedReads`), which answers at once, so no node draws its own skeleton.
3. **One failed state with a retry.** If any read fails the frame draws one `ErrorPanel` with `onretry` (the kit's «تلاش دوباره»), with the route's own Persian message for a `Problem` (403 included) and «این نما را نمی‌شود نشان داد.» otherwise. A drawing that throws is caught by a `<svelte:boundary>` and shows the same panel; the messages around it stay.
4. **A whole-view empty state.** When the tree has at least one bound node and every bound node's answer is empty (an item of `bazdid.overview` with no view and no visitor; a repeat with no item), the frame draws one `EmptyState`. A records source is never counted empty: the table draws its own rows, paging and empty state.

Also in the frame: the read-only loaders (W18), the older-answer button and the line under a drawn view (W17). In `Conversation.svelte` a message with a view gets the frame under its bubble only when the new prop `views` is on; the assistant screen passes it; the page editor does not. **Bale and the hub** are untouched: `crates/server/src/api/bot.rs` and `crates/hub` do not change, the bot turn is offered no view tool, and its answer has no `view`.

## Seams with the AI lane

**What the index assumed** (written against `origin/dev` at `ca98708a`): jobs and proposals with the inbox merged; `Proposals::submit`, subscription, read projection, runs, the AI gate and the assistant as a run not merged; migrations and decision records numbered by hand; the kernel limit as one constant.

**What is on `dev` now (`579ee069`):** run-once jobs with lanes and progress (#721); versioned documents for pages and the theme (#753: tables `document`, `document_version`, `document_pin`, five `document.*` commands); approving from the inbox card (#760); the redactor leaves a record id whole (#765); the AI lane as work packages A to J (#756, `docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`); migrations named by time with one checksum file each and decision records numbered by issue (#758, in the same batch); the kernel limit as one claim file per pull request (#737).

**Open and not on `dev`,** each of which may merge before this part is built:

| Pull request | What it changes that this part meets | What this part does about it |
|---|---|---|
| #763 (the assistant proposes record changes, package A) | `turn.rs`: `run_tool` takes `ctx` and a second list, `TurnOutcome` gains `proposal_ids`, a helper `field_errors` makes `{pointer: {code, message}}`; `agent_turn.rs`; `api/agent.rs` and `api/bot.rs` (one line each); `KERNEL.md` | The seams are named by function, so they hold either way. If `field_errors` exists, the tool result is built with it. X12's later switch (`on` in an assistant's view as a confirmed command call) becomes possible and is still not taken here |
| #764 (read projection, package C) | Stacked on #763; generated commands `<type>.read` and `<type>.find` that answer an agent the marked fields | A different door: those values go to an agent, redacted. A view's values go to the person. Making `<type>.find` a dashboard read still needs a route and a mapping in `apiReads`; it waits |
| #778 (the AI gate, package E) | `turn.rs`: the hold, the call and the telemetry move into `deps.gate.call`; `capability/ai.rs`; `agent_turn.rs`, `agent_api.rs`; `Conversation.catalog.ts` | The loop's shape around tools is the same. A site whose AI switch is off makes no model call, so no view |
| #766 (subscriptions, package B), #767 (runs with an owner, package D) | The first migration named by time and the folder `frozen/`; nothing in the turn | The folder may already exist |
| #777 (Bale replies as plain text) | `crates/hub` | Nothing |

**Later switches, unchanged from the index:** the tool moves with the assistant into the run (package G); streaming of whole operations uses `view_prefix` (X14); `on` in an assistant's view waits for a reviewed door (X12).

## Contracts and their tests

Written as what the product guarantees.

| The product guarantees | Proved by (file: test) | Task |
|---|---|---|
| An assistant's view is made only of views it is offered | `crates/core/tests/view.rs: a_view_is_offered_to_the_assistant_only_by_name`; `crates/server/tests/answers.rs: the_assistant_is_offered_five_views`, `a_view_that_runs_a_record_s_commands_is_not_offered` | 1, 3 |
| Every figure in an assistant's view is read, never written | `view.rs: an_assistant_fact_is_a_path` (unchanged), `an_assistant_fact_names_a_field_that_fits`, `the_assistant_writes_no_digit_anywhere`; `answers.rs: a_literal_is_refused_on_every_fact_of_every_offered_view` | 1, 3 |
| An assistant's view holds plain text only | `view.rs: the_assistant_writes_no_markup`; vitest `answer.test.ts: a text prop is drawn as text` | 1, 9 |
| Props are checked against each Definition's schema | `view.rs: props_are_checked_against_the_schema` (unchanged); `answers.rs: the_proof_answer_passes_the_assistant_s_check` | 3 |
| A view cannot run a command | `view.rs: an_assistant_view_has_no_on` (unchanged); `crates/core/tests/agent_answer.rs: a_view_cannot_run_a_command`; `crates/server/tests/agent_answers.rs: a_turn_with_a_view_writes_nothing_but_the_conversation`; vitest `answer.test.ts: an answer's loaders are read only` | 4, 7, 8 |
| Values never reach the model through a view | `agent_answer.rs: a_view_never_carries_values_to_the_model`, `the_catalogue_holds_descriptions_only`; `agent_answers.rs: a_view_s_values_reach_neither_the_model_nor_the_reply` | 4, 7 |
| A view shows a person no more than the reads' routes allow | `agent_answers.rs: a_view_shows_a_person_only_what_the_read_s_route_allows`, `the_table_choices_are_the_person_s_readable_entity_tables`; `agent_answer.rs: a_filter_takes_only_a_value_the_caller_offered` | 4, 7 |
| A refused view is corrected in the same turn, within a bound | `agent_answer.rs: a_refused_view_returns_field_errors_and_the_model_repairs_it`, `a_view_that_never_passes_leaves_the_text_reply_alone` | 4 |
| The text reply is always there | `agent_answer.rs: the_reply_text_is_required_with_a_view` | 4 |
| What is stored is the checked tree, in the owner's conversation, for as long as the message | `agent_answer.rs: the_view_is_stored_with_its_reply`, `a_stored_view_that_no_longer_passes_is_left_out`, `the_view_goes_with_its_message_at_retention`; `agent_answers.rs: the_chat_reply_and_the_conversation_carry_the_view` | 5, 7 |
| A follow-up changes the last view by id | `agent_answer.rs: a_follow_up_changes_the_last_view_by_id`, `on_last_without_an_earlier_view_is_refused` | 6 |
| Bale and the hub receive only the text | `agent_answer.rs: a_turn_that_cannot_draw_views_is_not_offered_the_tools`, `a_bot_turn_never_carries_a_view`; `agent_answers.rs: a_bale_reply_is_text_only` | 4, 7 |
| The streaming contract | `view.rs: a_prefix_is_shown_only_when_every_op_in_it_applies` | 2 |
| One operation list | `agent_answer.rs: the_view_tool_offers_six_of_the_twelve_operations`; `agent_turn.rs: the_assistant_and_the_editor_offer_the_same_ops` (unchanged) | 4 |
| One waiting, one failed and one empty state; one request for a shared read | vitest `answer.test.ts`: `one request where several nodes share a read`, `one waiting state for the whole view`, `one failed state with a retry that reads again`, `a whole view with nothing to show draws one empty state`; e2e `answers.spec.ts: the overview is read once` | 8, 9, 11 |
| A turn without views is as before | every test of `agent_turn.rs`, `agent_api.rs`, `bot_api.rs`, unedited; e2e `content.spec.ts` (the eight `agent-*` baselines), unrefreshed | 4, 7, 11 |
| Kernel size measured, SDK only | `architecture.rs: f20_core_stays_within_its_line_budget`, `f21_no_industry_terms_in_core`; `sdk_boundary.rs: modules_use_only_the_sdk`; `frozen_migrations.rs: core_migrations_are_frozen` | 5, 12 |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/core/src/view.rs` (modify) | `Offer`, `offer`, `offered`, `offers`; the assistant's rules in `check_with` and `props_check`; `view_prefix` | 1, 2 |
| `crates/core/tests/view.rs` (modify) | The new tests; `setup()` offers the three test views; one assertion of `digits_in_a_repeat_are_refused_for_the_assistant` changes | 1, 2 |
| `crates/core/line-budget/670-answers-with-views.txt` (create, then updated) | The kernel claim | 1, 4, 5, 6, 12 |
| `crates/server/src/views/assistant.json` (create); `crates/server/src/views.rs` (modify) | The offers as data; `install()` installs them | 3 |
| `web/dashboard/e2e/fixtures/answer.json` (create) | The proof answer: a whole chat reply with its view | 3 |
| `crates/server/tests/answers.rs` (create) | The offers and the proof answer against the real Definitions; boots no site | 3 |
| `crates/core/src/agent/answer.rs` (create); `crates/core/src/agent/mod.rs`, `turn.rs` (modify) | The two tools, the choices, the bound, the hints; `TurnOptions`, `run_turn_with`, `TurnOutcome.view` | 4 |
| `crates/core/tests/agent_answer.rs` (create) | The turn's tests for views | 4, 5, 6 |
| `crates/core/migrations/<time>_agent_message_view.sql`, `crates/core/migrations/frozen/<the same>.sql.sha256` (create) | The column | 5 |
| `crates/server/src/api/agent.rs`, `crates/server/src/api/daftar.rs` (modify) | `ChatIn.views`, the choices, the reply and the conversation; `readable_tables` | 7 |
| `crates/server/tests/agent_answers.rs` (create) | The routes' tests | 7 |
| `web/dashboard/src/lib/types.ts`, `src/lib/api/agent.ts` (modify) | `ChatMessage.view`, `ChatReply.view`; `chat(.., {views})` | 8 |
| `web/dashboard/src/lib/view/answer.ts`, `answer.test.ts` (create) | `bindsOf`, `loadAnswer`, `loadedReads`, `readOnly`, `isEmpty` | 8, 9 |
| `web/dashboard/src/lib/view/AnswerView.svelte`, `AnswerView.catalog.ts` (create); `src/lib/view/index.ts` (one new line); `src/lib/messages/agent.ts`, `messages/en/agent.ts` (modify) | The frame, its catalog entry, its words | 9 |
| `web/dashboard/src/lib/components/patterns/Conversation.svelte`, `Conversation.catalog.ts`, `Conversation.test.ts`; `src/routes/agent/+page.svelte`, `agent.test.ts` (modify) | The conversation draws a view; the screen asks for views | 10 |
| `web/dashboard/e2e/answers.spec.ts` (create); `e2e/catalog.spec.ts` (one entry in `ENTRIES`); eight new PNGs | The proof | 11 |
| `docs/adr/0670-answers-with-views.md` (create); `KERNEL.md` (modify) | Records | 12 |

Not touched: `crates/core/src/site/change.rs`, `definition.rs`, `module.rs`, `retention.rs`, `capability/`; `crates/server/src/api/bot.rs`, `api/views.rs`, the ten view Definitions; `crates/hub`; `crates/core/tests/agent_turn.rs`, `crates/server/tests/agent_api.rs`, `bot_api.rs`, `views.rs`; `ViewTree.svelte`, `ViewNode.svelte`, `registry.ts`, `adapters.ts`, `apiReads.ts`, `reads.ts`; `e2e/content.spec.ts`, `e2e/fixtures.ts`, `e2e/fixtures/views.json`, `playwright.config.ts`.

## Interfaces (fixed against `dev` at `579ee069`)

```rust
// crates/core/src/view.rs, added
/// What the assistant may do with a view. A view without an offer is never
/// placed by the assistant (stage 6b-3).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// For each `x-fact` prop, the fields of the view's read that fit it.
    #[serde(default)]
    pub facts: std::collections::BTreeMap<String, Vec<String>>,
}
/// Offers a registered view of `owner` to the assistant. Each key is an
/// `x-fact` prop of its schema; each field is one its read declares. The
/// same offer again is a no-op. `remove(owner)` takes the offers with the views.
pub fn offer(owner: &str, type_: &str, o: Offer) -> anyhow::Result<()>;
pub fn offered(type_: &str) -> Option<Arc<Offer>>;
/// Every offered view with its offer, by type.
pub fn offers() -> Vec<(Arc<ViewDecl>, Arc<Offer>)>;
/// The streaming contract (X14, W21): of `ops` as they have arrived, how many
/// leading operations are shown and the tree they give. An operation counts
/// only if it is whole (it reads as a `ChangeOp`, so a node without its id or
/// type is held back) and applies after the ones before it; the shown state is
/// the longest such prefix whose tree passes `check_view`. `(0, root)`: nothing yet.
pub fn view_prefix(root: &Node, ops: &[Value], by: Writer) -> (usize, Node);
// check_view(root, Writer::Assistant) also refuses: view.not_offered, view.field,
// view.markup, view.empty, and a digit in any text (view.fact).
```

```rust
// crates/core/src/agent/answer.rs, created; re-exported from agent/mod.rs
pub const SHOW: &str = "view__show";
pub const CATALOGUE: &str = "read__views";
pub const OPS: [&str; 6] = ["add", "remove", "move", "set", "variant", "bind"];
pub const MAX_VIEW_TRIES: usize = 3;
pub const MAX_OPS: usize = 100;
pub const MAX_VIEW_BYTES: usize = 16 * 1024;
pub const VIEW_REPLY: &str = "نما را زیر همین پیام گذاشتم.";
pub const NO_VIEW_REPLY: &str = "نتوانستم نما را بسازم. پاسخ را به‌صورت متن بپرسید.";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice { pub value: String, pub label: String }
/// `"<read>.<filter>"` to the values that filter may take in this turn.
pub type Choices = std::collections::BTreeMap<String, Vec<Choice>>;
/// `views: Some(..)`: the caller can draw a view, so the two tools are offered.
#[derive(Debug, Clone, Default)]
pub struct TurnOptions { pub views: Option<Choices> }
/// One turn's view: what the caller offered, the conversation's last view,
/// what was shown in this turn, and how many calls were refused.
pub(super) struct Answer { /* choices, last, shown, refused */ }
impl Answer {
    pub(super) fn new(choices: Choices, last: Option<Node>) -> Answer;
    pub(super) fn specs() -> [ToolSpec; 2];
    /// `Some(result)` when `call` names one of the two tools. Reads nothing.
    pub(super) fn run(&mut self, call: &ToolCall) -> Option<String>;
    pub(super) fn attempted(&self) -> bool;
    /// The tree to store with the reply.
    pub(super) fn take(self) -> Option<Value>;
}
/// The sentences added to the system prompt of a turn that can draw views.
pub(super) const INSTRUCTIONS: &str = "...";
/// A stored tree, if it still passes today's check (W16).
pub(super) fn still_valid(raw: &str) -> Option<Value>;
```

```rust
// crates/core/src/agent/turn.rs
pub struct TurnOutcome { /* as today, and */ pub view: Option<Value> }   // the root node
pub async fn run_turn_with(deps: &AgentDeps, ctx: &Ctx, conversation_id: Option<&str>,
                           text: &str, options: TurnOptions) -> Result<TurnOutcome, AgentError>;
// run_turn(deps, ctx, id, text) keeps its signature: run_turn_with(.., TurnOptions::default()).
// run_bot_turn keeps its signature and never offers the tools; a replay answers view: None.
/// The stored messages, oldest first, each with the view its reply carries.
pub async fn conversation_with_views(pool: &SqlitePool, owner: &str, id: &str)
    -> anyhow::Result<Option<Vec<(Message, Option<Value>)>>>;
// conversation(..) keeps its signature and drops the views.
```

```rust
// crates/server/src/api/agent.rs
struct ChatIn { conversation_id: Option<String>, text: String, context: Option<ChatContext>,
                #[serde(default)] views: bool }
// POST /v1/agent/chat answers {conversation_id, reply, changeset_id, view} (view: the root or null).
// GET /v1/agent/conversations/{id} answers {messages: [{role, content, view?}]}: `view` only on
// a reply that has one and still passes the check.
// crates/server/src/api/daftar.rs
/// The tables `user` may open, as `GET /v1/daftar/tables` lists them.
pub(crate) async fn readable_tables(state: &AppState, user: &Actor) -> Result<Vec<Table>, Problem>;
```

```json
// crates/server/src/views/assistant.json
{
  "stat-card": { "facts": {
    "value": ["visitors", "views", "avg_seconds", "bounce_rate"],
    "previous": ["previous_visitors", "previous_views", "previous_avg_seconds", "previous_bounce_rate"],
    "series": ["visitors_by_day", "views_by_day"],
    "ends": ["ends"] } },
  "report-panel": { "facts": { "data": ["trend"] } },
  "data-table": {},
  "view-stack": {},
  "view-grid": {}
}
```

```ts
// web/dashboard/src/lib/types.ts
export interface ChatMessage { role: string; content: string; view?: ViewNode | null }
export interface ChatReply { conversation_id: string; reply: string; changeset_id: string | null; view?: ViewNode | null }
// web/dashboard/src/lib/api/agent.ts
export const chat: (text: string, conversationId?: string | null, context?: ChatContext | null,
                    options?: { views?: boolean }) => Promise<ChatReply>;   // sends views: true only when asked
// web/dashboard/src/lib/view/answer.ts
export type Ask = { kind: 'item' | 'records' | 'items'; bind: ViewBind; key: string };
/** Each distinct read of the tree, once. */
export function bindsOf(root: ViewNode): Ask[];
export type Loaded = { state: 'ready'; reads: ReadProvider; empty: boolean } | { state: 'failed'; message: string };
/** Asks every distinct read once and waits for all of them. */
export function loadAnswer(root: ViewNode, reads: ReadProvider): Promise<Loaded>;
/** A provider that answers at once from what `loadAnswer` got. */
export function loadedReads(answers: Map<string, unknown>): ReadProvider;
/** The same reads without a command runner, a value loader or a reveal (W18). */
export function readOnly(reads: ReadProvider): ReadProvider;
// web/dashboard/src/lib/view/AnswerView.svelte
// props: { root: ViewNode; reads?: ReadProvider /* default apiReads() */; open?: boolean /* default true */ }
// web/dashboard/src/lib/components/patterns/Conversation.svelte: new prop views?: boolean (default false)
```

The proof answer, `web/dashboard/e2e/fixtures/answer.json` (a whole chat reply; its `view` passes `check_view(.., Writer::Assistant)` once Task 3 has installed the offers):

```json
{
  "conversation_id": "c2",
  "reply": "نمای بازدید یک ماه گذشته و فهرست نوشته‌ها را زیر همین پیام گذاشتم. عددها را خود داشبورد از داده‌های شما می‌خواند.",
  "changeset_id": null,
  "view": {
    "id": "", "type": "view", "props": {},
    "children": [
      { "id": "totals", "type": "view-grid", "props": { "gap": "m", "min": "card", "label": "خلاصهٔ بازدید" },
        "children": [
          { "id": "visitors", "type": "stat-card",
            "props": { "label": "بازدیدکنندگان", "value": "{{item.visitors}}", "previous": "{{item.previous_visitors}}",
                       "series": "{{item.visitors_by_day}}", "ends": "{{item.ends}}" },
            "bind": { "from": "bazdid.overview", "where": { "days": 30, "compare": true } } },
          { "id": "views", "type": "stat-card",
            "props": { "label": "بازدید", "value": "{{item.views}}", "previous": "{{item.previous_views}}",
                       "series": "{{item.views_by_day}}", "ends": "{{item.ends}}" },
            "bind": { "from": "bazdid.overview", "where": { "days": 30, "compare": true } } },
          { "id": "bounce", "type": "stat-card",
            "props": { "label": "نرخ پرش", "value": "{{item.bounce_rate}}", "previous": "{{item.previous_bounce_rate}}",
                       "format": "percent", "better": "down" },
            "bind": { "from": "bazdid.overview", "where": { "days": 30, "compare": true } } }
        ] },
      { "id": "trend", "type": "report-panel", "props": { "title": "روند روزانه", "data": "{{item.trend}}" },
        "bind": { "from": "bazdid.overview", "where": { "days": 30, "compare": true } } },
      { "id": "posts", "type": "data-table", "props": { "label": "نوشته‌ها", "pageSize": 5, "tools": false },
        "bind": { "from": "daftar.browse", "where": { "table": "site_post" } } }
    ]
  }
}
```

---

## Part 6b-3 (branch `feat/ui-answers`)

### Task 0: The worktree, a green base, what differs

No code changes.

- [ ] **Step 1: The worktree and the base (W1).** The worktree `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b3-answers` and the branch `feat/ui-answers` exist at `579ee069`, with no commit and no pull request. `git fetch origin dev`. `gh pr view 780 --json state,mergedAt`. If #780 (screens from documents) has merged: `git merge --ff-only origin/dev`. If it has not: `git merge --ff-only origin/dev` if `dev` moved, then `git merge origin/feat/ui-screens` once (a plain merge), and say in the pull request that its diff shows #780's commits until that merges. Confirm `.sid-identity`, `.envrc` (`direnv allow .`) and the line `ui-stage6b3-answers<TAB>feat/ui-answers` in `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage6b3-answers.md` as the first commit (`docs(plan): UI primitives part 6b-3, the assistant answers with catalogue UI (#670)`).
- [ ] **Step 2: Confirm the base.** `df -h /` first (under 40 GB free: dashboard-only, say so). `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build`, then `cargo test -p karb-core --locked --test view --test agent_turn --test architecture --test frozen_migrations && cargo test -p karb-server --locked --test agent_api --test bot_api --test views --test screens --test docker_embeds`, then `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: all pass. A failure is the base's: stop and report.
- [ ] **Step 3: What merged since this plan was written.** For each of #763 (the assistant proposes record changes), #764 (read projection), #766 (subscriptions), #767 (runs with an owner), #778 (the AI gate), #777 (Bale replies as plain text): `gh pr view <n> --json state`. Read `crates/core/src/agent/turn.rs` as it stands and note, for the pull request, where each seam of Task 4 now sits: `toolbox` (where the specs are collected), `run_tool` (its parameters, and its first refusal "unknown tool"), `run_turn_inner` (the loop, the place after it where the reply is settled, the call of `store`), `store` (its insert), `TurnOutcome`, `Claim::Replay`, and `simulation_error` or `field_errors`. Read also `crates/core/src/view.rs` (`check_with`, `props_check`, `Loaded`, `register`, `remove`, `apply`), `crates/server/src/api/agent.rs`, `crates/server/src/api/daftar.rs: tables`, `web/dashboard/src/lib/view/` and `Conversation.svelte`, and note any difference from this plan's names.
- [ ] **Step 4: The names.** The decision record is `docs/adr/0670-answers-with-views.md` (`docs/adr/README.md`: a record's number is its issue's; the pull request adds no row to the table). The migration is named at the moment it is made (Task 5). Count the kernel: `find crates/core/src -name '*.rs' | xargs cat | wc -l` (37,298 at `579ee069`, against a limit of 37,303) and keep the number for the claim file.

### Task 1: The assistant's stricter rules and the offer

**Files:** Modify `crates/core/src/view.rs`, `crates/core/tests/view.rs`; create `crates/core/line-budget/670-answers-with-views.txt`.

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/view.rs`. `setup()` gains three offers after its registrations: `view::offer("t", "test-card", Offer { facts: {"value": ["count"]} })`, `view::offer("t", "test-pile", Offer::default())`, `view::offer("t", "test-plain", Offer::default())`. One more view for the tests, `test-closed` (a card under owner `t` that is registered and not offered).
  - `a_view_is_offered_to_the_assistant_only_by_name`: a `test-closed` node passes for a person and gives `view.not_offered` at `/view/children/0/type` for the assistant; `view::offered("test-card")` is `Some`, `view::offered("test-closed")` is `None`; `view::offers()` lists exactly the offered views of the registry, sorted by type.
  - `an_offer_names_fact_props_and_declared_fields`: `view::offer` refuses a type that is not registered, a type of another owner, a key that is not a prop, a key that is a prop without `x-fact`, a field the view's read does not declare, and any fact on a view with no read; the same offer again is a no-op; a different offer for the same type is refused.
  - `removing_an_owner_takes_its_offers`: owner `rm2` registers a read and a card, offers it, `view::remove("rm2")`: `offered` is `None`; after registering again it is still not offered.
  - `an_assistant_fact_names_a_field_that_fits`: bound to `test.totals`, `value: "{{item.count}}"` passes; `value: "{{item.count_previous}}"` (declared by the read, not listed for `value`) is `view.field` at `/view/children/0/props/value` for the assistant and passes for a person; inside a repeat over `site.posts` a fact takes any field the source declares, as before.
  - `the_assistant_writes_no_digit_anywhere`: outside a repeat, a label «۱۲ سفارش», `12 orders` and «٣ مورد» each give `view.fact` at the prop for the assistant and pass for a person; «سفارش‌ها» passes; a digit inside a string of an array prop is refused too (use a small test view `test-list` with a prop `items: array of string`, offered).
  - `the_assistant_writes_no_markup`: a label `<b>x</b>` and a label `a > b` each give `view.markup`; a person's passes.
  - `an_empty_view_is_refused_for_the_assistant`: the root alone gives `view.empty` at `/view` for the assistant and nothing for a person.
  - In `digits_in_a_repeat_are_refused_for_the_assistant`, the last assertion (a card outside a repeat with the label «۱۲») now expects `view.fact` at `/view/children/0/props/label`. This is the one existing assertion this part changes; say so in the commit.
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-core --locked --test view`. Expected: the new tests do not compile (`Offer`, `offer`, `offered`, `offers`).
- [ ] **Step 3: Implement** in `view.rs`: `Offer`; an `offer: Option<Arc<Offer>>` on `Loaded`, set by `offer()` under the write lock after its checks (the type is registered and `owner`'s; every key is a property of the schema with `"x-fact": true`; the view has `reads` whenever a fact is listed and every field is in `read(..).fields`); `offered`, `offers`. In `check_with`, for `Writer::Assistant`: before the root's children are walked, `view.empty` at `/view` when there is none; after the lookup of a node's view, `view.not_offered` at `<node>/type` when it has no offer (a structural error, so the node's props are not reported too). In `props_check`, for `Writer::Assistant`: a prop that is not a whole path is walked to every string at any depth, giving `view.markup` for `<` or `>` and `view.fact` for a digit, whether or not a repeat is around it (one error a prop, markup first); a whole path on a fact prop outside a repeat must name a field in `offer.facts[prop]`, else `view.field` (a field the read does not declare stays `repeat.field`). `Writer::Person` is untouched: no existing test of `view.rs`, `page_change.rs` or the server's `views.rs` and `screens.rs` changes its result.
- [ ] **Step 4: The claim file.** Count the kernel again and write `crates/core/line-budget/670-answers-with-views.txt`: two `#` lines (`# The assistant answers with a view (UI primitives stage 6b-3, core-change, #670).`, `# <before> lines before, <after> after.`) and the signed count on its own line. Each later kernel task updates the two numbers and the count.
- [ ] **Step 5: Run** `cargo test -p karb-core --locked --test view --test page_change --test architecture`. Expected: pass.
- [ ] **Step 6: Commit.** `feat(core): what the assistant may place in a view is an offer per view; no digit, no markup and no unfitting field in an assistant's view (#670)`.

### Task 2: The streaming contract as a pure function (X14)

**Files:** Modify `crates/core/src/view.rs`, `crates/core/tests/view.rs`, the claim file.

- [ ] **Step 1: Write the failing test** `a_prefix_is_shown_only_when_every_op_in_it_applies`, over the test views, with `ops` as raw JSON values and the empty root:
  - three whole operations that give a valid tree: `(3, that tree)`;
  - the same three and a fourth that names a node that does not exist: `(3, the tree of the first three)`;
  - a last operation that is not whole (`{"op": "add", "parent": ""}` with no node; a node with `props` and no `id`; a node with an `id` and no `type`): it is held back, the count is what came before;
  - a card added in operation 1 whose `bind` arrives in operation 2 (its fact is a path, so alone it is `view.path`): after one operation `(0, the root)`, after two `(2, the bound card)`: the state between is skipped, never shown;
  - no operation: `(0, the root)`;
  - an operation after one that failed is never applied: a fourth valid operation after a failing third still gives 2;
  - an operation that is not offered to the assistant (`style`) stops the prefix there.
- [ ] **Step 2: Run and see it fail.** `cargo test -p karb-core --locked --test view a_prefix`.
- [ ] **Step 3: Implement** `view_prefix`: walk `ops` in order; stop at the first that does not read as a `ChangeOp` or that `apply_tree_with(.., &rules(by))` refuses; after each applied operation, if `check_view` of the tree is empty, remember `(count, tree)`; return the last remembered pair, or `(0, root.clone())`. The turn does not call it in this part (no streamed chat exists); it is the contract the streamed turn takes later, and the test pins it.
- [ ] **Step 4: Run** `cargo test -p karb-core --locked --test view --test architecture`; update the claim file. Expected: pass.
- [ ] **Step 5: Commit.** `feat(core): view_prefix, which operations of a view may be shown while more arrive (#670)`.

### Task 3: The assistant's catalogue as data, and the proof answer

**Files:** Create `crates/server/src/views/assistant.json`, `web/dashboard/e2e/fixtures/answer.json`, `crates/server/tests/answers.rs`; modify `crates/server/src/views.rs`.

- [ ] **Step 1: Write the two data files** as in "Interfaces", and **the failing tests** in `crates/server/tests/answers.rs` (no feature gate at the top; no site boot; `setup()` calls `karb_server::views::install().unwrap()`; so it takes no lock and runs in every CI leg):

```rust
#[test] fn the_assistant_is_offered_five_views() {
    // setup(); view::offers() types == [data-table, report-panel, stat-card, view-grid, view-stack];
    // every fact key of every offer is an x-fact prop of that view's schema and every field
    // is declared by its read (the kernel checked it at install; assert it from the outside too).
}
#[test] fn a_view_that_runs_a_record_s_commands_is_not_offered() {
    // list-detail and entity-form are registered and not offered; a tree holding either is
    // view.not_offered for the assistant and passes for a person.
}
#[test] fn a_chart_with_no_read_that_fits_is_not_offered() {
    // line-chart, bar-chart, donut-chart: registered, not offered.
}
#[test] fn the_proof_answer_passes_the_assistant_s_check() {
    // reads web/dashboard/e2e/fixtures/answer.json from disk; its keys are exactly
    // conversation_id, reply, changeset_id, view; view reads as a Node and equals its own
    // re-serialization; check_view(&view, Writer::Assistant) == []; the reply holds no digit.
}
#[test] fn a_literal_is_refused_on_every_fact_of_every_offered_view() {
    // for each offered view and each x-fact prop of its schema: a node of that view, bound to
    // its read, with a literal of the prop's type there, gives view.fact at that prop.
}
#[test] fn the_proof_answer_is_refused_once_a_figure_is_written() {
    // the proof view with visitors.value = 2086: view.fact; with trend.title «روند ۳۰ روز»:
    // view.fact; with posts.label "<b>نوشته‌ها</b>": view.markup; with an "on" on a card: view.on;
    // with trend.data = "{{item.visitors}}": view.field.
}
```

- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-server --locked --test answers`. Expected: every test fails with `view.not_offered` or an empty list of offers (nothing is offered yet). If `the_proof_answer_passes` reports anything other than `view.not_offered`, the document is wrong: fix the document. (If `trend`, `ends` or `label` are reported, #780 is not in the tree: go back to Task 0 Step 1.)
- [ ] **Step 3: Implement** in `crates/server/src/views.rs`: `pub const ASSISTANT: &str = include_str!("views/assistant.json");` and, at the end of `install()`, parse it as a map of type to `view::Offer` and call `view::offer("server", type, offer)` for each, the error naming the file. The header comment of the file gains one sentence. Nothing else in the file moves.
- [ ] **Step 4: Run** `cargo test -p karb-server --locked --test answers --test views --test screens --test docker_embeds --test vocabulary`. Expected: pass; `git status` shows `web/dashboard/e2e/fixtures/views.json` unchanged (an offer is not part of a served Definition).
- [ ] **Step 5: Commit.** `feat(server): the views the assistant is offered and the fields that fit each fact, as data; the proof answer checked by the kernel (#670)`.

### Task 4: The two tools, the repair bound and the turn's seams

**Files:** Create `crates/core/src/agent/answer.rs`, `crates/core/tests/agent_answer.rs`; modify `crates/core/src/agent/mod.rs`, `crates/core/src/agent/turn.rs`, the claim file.

`agent_answer.rs` has its own `setup` (the same construction as `agent_turn.rs: setup`, with the owner's password built at run time from the process id and the clock), boots no site, and registers its views through one helper `views()`: owner `aa`, the reads `aa.totals` (scalar; fields `count`, `count_previous`, `trend`; filter `days`) and `aa.rows` (records; filters `table`, `q`), the views `aa-card` (a fact `value`, offered with `value: ["count"]`), `aa-panel` (a fact `data`, offered with `data: ["trend"]`), `aa-table` (reads `aa.rows`, offered), `aa-pile` (a layout view, offered), `aa-form` (registered, not offered), and a public source `aa.items` whose read function counts its calls. No test removes them. It takes no lock: it uses no stored piece and never calls `library::load`.

- [ ] **Step 1: Write the failing tests** (each drives the turn with `FakeAi`'s script, as `agent_turn.rs` does):
  - `a_turn_that_cannot_draw_views_is_not_offered_the_tools`: through `run_turn`, no tool named `view__show` or `read__views` is in any request, the system prompt has no sentence about views, and a scripted call of `view__show` is answered `{"error": "unknown tool"}`; `outcome.view` is `None`.
  - `the_catalogue_holds_descriptions_only`: with `run_turn_with(.., TurnOptions { views: Some(choices) })` and a scripted `read__views`: the tool message lists exactly the offered views (not `aa-form`), each with `props`, `variants`, `facts`; the reads with their filters, and the choices under `aa.rows.table`; the source `aa.items` with its fields; `limits` and `ops`; it holds no `fixtures` key; the source's call counter is still zero.
  - `the_view_tool_offers_six_of_the_twelve_operations`: the `op` enum in the tool's parameters equals `answer::OPS`; `OPS` and the six refused names together equal `karb_core::site::change::KINDS`; each refused kind in a call gives `view.op` at `/ops/0/op` (`view.on` for `on`) and nothing is shown.
  - `the_assistant_can_answer_with_a_view`: a call that adds a pile holding two bound cards and a bound table, then a text: `outcome.view` is the tree as the kernel serializes it; the tool message is `{"shown": true, "nodes": 4, "outline": [...]}` with ids and types and no prop; `outcome.reply` is the model's text; no changeset.
  - `a_refused_view_returns_field_errors_and_the_model_repairs_it`: the first call writes `value: 12`; the tool message has `error`, `errors["/view/children/0/props/value"] == {"code": "view.fact", "message": <the sentence>}` and `tries_left: 2`; the second call gives the path; the view is shown; the turn made three model calls.
  - `a_view_that_never_passes_leaves_the_text_reply_alone`: three refused calls; a fourth, valid, call is answered `view.tries` and nothing is shown; the text after it is the reply; `outcome.view` is `None`. A second case: six calls that are all refused: the reply is `NO_VIEW_REPLY`.
  - `a_filter_takes_only_a_value_the_caller_offered`: with choices `{"aa.rows.table": [{value: "note", label: "یادداشت‌ها"}]}`, a table bound with `where: {table: "other"}` gives `bind.choice` at `.../bind/where/table`; `note` passes; a filter with no choices given (`q`) takes any literal.
  - `a_view_never_carries_values_to_the_model`: a row with a planted word is written to the database before the turn and the view repeats `aa.items`; after the turn the source's counter is zero, no request the fake provider saw holds the planted word, every tool message of `view__show` is either the fixed shown shape or a refusal, and the stored reply's arguments hold paths only.
  - `a_view_cannot_run_a_command`: a node with `on` gives `view.on`; an `on` operation gives `view.on`; an `aa-form` node gives `view.not_offered`; and after a turn that shows a view the event log holds one `agent.turn` and no other new event, there is no changeset, and `outcome.changeset_id` is `None`.
  - `the_reply_text_is_required_with_a_view`: a view, then a blank text: the reply is `VIEW_REPLY`; with a text, the text.
  - `a_second_call_in_one_turn_replaces_the_first`, and `a_refused_call_keeps_what_was_shown`.
  - `a_bot_turn_never_carries_a_view`: `run_bot_turn` offers neither tool; a replay of the same `turn_ref` answers `view: None`.
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-core --locked --test agent_answer`. Expected: does not compile (`run_turn_with`, `TurnOptions`).
- [ ] **Step 3: Implement `answer.rs`.** The specs: `read__views` with an empty object schema; `view__show` with a hand-written schema (`ops`: an array of objects with `op` an enum of `OPS` and the fields `parent`, `after`, `id`, `node`, `props`, `variant`, `bind`; `on`: the enum `["last"]`) and a short description (the view is built by id on an empty view whose id is the empty string; every figure is a path; the model never sees what the view shows). `Answer::run`: for `read__views`, the catalogue from `view::offers()`, `view::read`, `site::source::sources_json()` with each source's fields, and the choices; for `view__show`: the tries bound; the arguments as an object; `ops` as a list of at most `MAX_OPS`; each operation read as a `ChangeOp` (an error at `/ops/n` with code `type` and the parser's message); the six-of-twelve gate; the base (the empty root, or the last view for `on: "last"`, Task 6: until then `on` is refused with `view.last`); `view::apply(&base, &ops, Writer::Assistant)`; the size of the serialized tree; the choices (walk the tree; for each `bind` and each `where` key, if `"<from>.<key>"` has choices the value must be one of them, else `bind.choice` at the node's pointer); then either the refusal (each error as `{code, message}`, the message being the error's own when it differs from its code, else `hint(code)`; if #763 (the assistant proposes record changes) has merged, build the map with its `field_errors`) or the shown shape, with the tree kept in `shown`. `hint` is one `match` over the codes of the table in "The assistant's check". `INSTRUCTIONS` says: call `read__views` first, once in a conversation; use only what it lists; a view is a glance of a few cards, one panel, one table; a figure, a date or a name from the business's data is never written: it is a path from the fields the catalogue lists for that prop, on a node bound to its read; no digit in a label or a title; do not state figures in the reply, say what the view shows; after a refusal correct the operations it names and call again; after the third refusal answer in text and say the view could not be drawn; a view changes nothing: to change the site use the page tools.
- [ ] **Step 4: Implement the four seams in `turn.rs`,** each a few lines, at the places Task 0 Step 3 found. (1) `run_turn_with`, with `run_turn` calling it with the default; `run_turn_inner` takes the options (the bot path passes the default). (2) In `toolbox` (or beside its call): when `options.views` is `Some`, `specs.extend(Answer::specs())`, and the system prompt gains `answer::INSTRUCTIONS`; the constant `INSTRUCTIONS` and `system_prompt`'s output for a turn without views do not change by a byte. (3) In `run_tool`, before the "unknown tool" refusal: `if let Some(a) = answer.as_mut() && let Some(result) = a.run(call) { return Ok(result); }`. (4) After the loop: `VIEW_REPLY` for a blank reply with a view, `NO_VIEW_REPLY` when the cap was reached, a view was attempted, none is shown and the draft is empty; `TurnOutcome.view`. The `agent.turn` event gains `"view": true` only when a view is shown, so `agent_turn.rs: turn_event_has_no_text` holds unedited. `agent/mod.rs` exports `pub mod answer;`, `Choice`, `Choices`, `TurnOptions`, `run_turn_with`.
- [ ] **Step 5: Run** `cargo test -p karb-core --locked --test agent_answer --test agent_turn --test view --test architecture --test sdk_boundary`; update the claim file. Expected: pass, with `agent_turn.rs` unedited.
- [ ] **Step 6: Commit.** `feat(core): the assistant can put a view under its reply: read__views, view__show, field errors as a repair loop with a bound (#670)`.

### Task 5: The view is stored with its reply

**Files:** Create the migration and its checksum file; modify `crates/core/src/agent/turn.rs`, `crates/core/src/agent/answer.rs`, `crates/core/tests/agent_answer.rs`, the claim file.

- [ ] **Step 1: Write the failing tests:**
  - `the_view_is_stored_with_its_reply`: after a turn with a view, the row of the reply (the highest `seq` of the turn) holds the tree in `view` and every other row of the conversation holds `NULL`; the stored text equals `serde_json::to_string` of `outcome.view`; `conversation_with_views` answers the messages in order with the view on the reply alone; `conversation` answers the same messages as before; another user's `conversation_with_views` is `None`; a turn without a view stores `NULL`.
  - `a_stored_view_that_no_longer_passes_is_left_out`: the test registers a read `gone.totals` and a card `gone-card` under owner `gone`, offers it, runs a turn that shows it, then `view::remove("gone")` and `view::remove_reads("gone")`: `conversation_with_views` answers the reply with no view, and the row still holds the stored text. Only this test uses the owner `gone`, so it disturbs no other test and takes no lock.
  - `the_view_goes_with_its_message_at_retention`: with the clock 91 days later, `retention::sweep` removes the conversation's rows and no view is left anywhere (`SELECT COUNT(*) FROM agent_message WHERE view IS NOT NULL` is 0).
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-core --locked --test agent_answer the_view` (no column, no function).
- [ ] **Step 3: Implement.** The migration as in "Storage", named with `date -u +%Y%m%d%H%M%S` at this moment; then in `crates/core/migrations/`: `/bin/mkdir -p frozen && shasum -a 256 <file>.sql > frozen/<file>.sql.sha256`. `store` takes the view and binds it on the last message's insert (`NULL` on the others). `conversation_with_views` selects `owner, content, view` and passes each stored text through `answer::still_valid` (reads as a `Node`, `check_view(.., Writer::Assistant)` is empty); `conversation` maps it. `Claim::Replay` answers `view: None`.
- [ ] **Step 4: Run** `cargo test -p karb-core --locked --test agent_answer --test agent_turn --test frozen_migrations --test retention --test upgrade_fixture --test architecture` and `cargo test -p karb-server --locked --test daftar --test kernel_invariants`; update the claim file. Expected: pass. If a Daftar or upgrade test lists the columns of `agent_message`, add `view` to its expected list as a masked column and name the file in the pull request.
- [ ] **Step 5: Commit.** `feat(core): a reply's view is stored with it, as the checked tree, and served only while it still passes (#670)`.

### Task 6: A follow-up changes the last answer by id (`on: "last"`)

The separable task (see "One pull request or two slices").

**Files:** Modify `crates/core/src/agent/answer.rs`, `crates/core/src/agent/turn.rs` (one line: the last stored view is handed to `Answer::new`), `crates/core/tests/agent_answer.rs`, the claim file.

- [ ] **Step 1: Write the failing tests:**
  - `a_follow_up_changes_the_last_view_by_id`: a first turn shows two cards; a second turn on the same conversation calls `view__show` with `on: "last"` and one `set` on one card's label and one `remove` of the other: the second reply's view is the changed tree, and the first reply's stored view is unchanged.
  - `on_last_without_an_earlier_view_is_refused`: `view.last` at `/on`, counted as a refusal.
  - `on_last_in_one_turn_names_what_was_just_shown`: a first call shows a view, a second call in the same turn with `on: "last"` changes it.
  - `an_earlier_view_that_no_longer_passes_is_not_a_base`: after the `gone` view was removed, `on: "last"` is `view.last`.
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-core --locked --test agent_answer last`.
- [ ] **Step 3: Implement.** `run_turn_inner` reads the prior messages through `conversation_with_views` and gives `Answer::new` the latest view among them; `Answer::run` takes `self.shown`, else `self.last`, as the base when `on` is `"last"`; any other value of `on` is `type` at `/on`.
- [ ] **Step 4: Run** `cargo test -p karb-core --locked --test agent_answer --test agent_turn --test architecture`; update the claim file. Expected: pass.
- [ ] **Step 5: Commit.** `feat(core): a follow-up changes the view of the last answer by id (#670)`.

### Task 7: The routes

**Files:** Modify `crates/server/src/api/agent.rs`, `crates/server/src/api/daftar.rs`; create `crates/server/tests/agent_answers.rs`.

`agent_answers.rs` has no feature gate (the site module alone gives the entity tables `site_page` and `site_post`). Every test boots its own site with `build_app_with`; that calls `views::install()` (a no-op after the first) and loads an empty piece library. The file has no test that uses a stored piece and none that removes a view, so it takes no lock; if a later test here does either, every test of the file that boots a site takes one `static ONE: tokio::sync::Mutex<()>`. Passwords are built at run time.

- [ ] **Step 1: Write the failing tests** (the model is `FakeAi` with a script; the view is the proof answer's):
  - `the_chat_reply_and_the_conversation_carry_the_view`: `POST /v1/agent/chat` with `views: true` answers `view` equal to the tree; `GET /v1/agent/conversations/{id}` answers the reply with the same `view` and the user message without the key; a turn without `views` answers `"view": null` and its messages have no `view` key.
  - `views_are_offered_only_when_the_caller_asks_and_never_with_a_page_context`: without `views`, with `views: false`, and with `views: true` together with a page `context`, no request to the model lists `view__show`; with `views: true` alone it does.
  - `the_table_choices_are_the_person_s_readable_entity_tables`: a scripted `read__views` answers, under `daftar.browse`'s `table`, exactly the names `GET /v1/daftar/tables` gives that person for entity tables, with their labels.
  - `a_view_shows_a_person_only_what_the_read_s_route_allows`: a role with `agent:chat` alone (inserted into `roles` as `agent_api.rs: chat_without_agent_chat_permission_is_forbidden` does); that person's turn is offered no table, so a table bound to `site_post` is refused with `bind.choice`; and that person's own `GET /v1/daftar/tables/site_post/rows` is 403. The owner's conversation is 404 for that person.
  - `a_view_s_values_reach_neither_the_model_nor_the_reply`: a published post with a planted title; a view that repeats `site.posts` and lists `site_post`; no request the model saw, no tool message, the reply's JSON and the conversation's JSON hold the planted title.
  - `a_turn_with_a_view_writes_nothing_but_the_conversation`: the counts of `changeset`, `proposal`, `site_page`, `site_post` rows and of events other than `agent.turn` are the same before and after.
  - `a_bale_reply_is_text_only`: through the bot route (link a chat as `bot_api.rs: bot_flow_link_chat_and_review` does, with `mod bot_common;`), the model is offered no view tool, a scripted `view__show` is answered "unknown tool", and the answer's keys are exactly `reply`, `conversation_id`, `changeset_id`, `review_url`.
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-server --locked --test agent_answers`.
- [ ] **Step 3: Implement.** `daftar.rs`: move the body of `tables` into `pub(crate) async fn readable_tables`, which the handler calls (the route's answer does not change by a byte). `agent.rs`: `ChatIn.views`; when it is true and there is no `context`, build `Choices` with one key, `daftar.browse.table`, from `readable_tables(&state, &user)` (the person, not the agent actor), keeping the tables that have an `entity_type`, value the name, label the label or the name; call `agent::run_turn_with`; answer `"view": out.view`. `conversation`: use `agent::conversation_with_views`; a message's JSON gains `"view"` only when it has one.
- [ ] **Step 4: Run** `cargo test -p karb-server --locked --test agent_answers --test agent_api --test bot_api --test daftar --test h0_safety --test kernel_invariants`. Expected: pass, with `agent_api.rs` and `bot_api.rs` unedited.
- [ ] **Step 5: Commit.** `feat(server): the chat reply and the conversation carry the view; a view is offered only to a caller that can draw it (#670)`.

### Task 8: The dashboard's types, the client, and reading an answer once

**Files:** Modify `web/dashboard/src/lib/types.ts`, `src/lib/api/agent.ts`; create `src/lib/view/answer.ts`, `src/lib/view/answer.test.ts`.

- [ ] **Step 1: Write the failing tests** in `answer.test.ts` (the tree is the `view` of `e2e/fixtures/answer.json`, imported):
  - `each distinct read is listed once`: `bindsOf` of the proof view gives two asks: one item of `bazdid.overview` (four nodes share it) and one records source of `daftar.browse`; two binds that differ only in the order of their `where` keys are one; two that differ in a `where` value are two; a layout view with a `bind` asks for items.
  - `one request where several nodes share a read`: `loadAnswer` with a provider made of `vi.fn()`s calls `item` once and `records` once.
  - `an answer's loaders are read only`: `readOnly(provider).records(bind)` resolves to a source with `entity` and `load` and without `run`, `loadValue`, `reveal`, `revealSlot`, `loadRow`, `loadHistory`, `actions`, `row`.
  - `a failed read fails the whole answer`: one rejected ask gives `{state: 'failed', message}`: the Persian message of a `Problem` (403), and `AGENT.viewFailed` for any other error.
  - `the loaded provider answers at once`: `loadedReads(..).item(bind)` is the item and not a promise.
  - `a whole view with nothing to show is empty`: an item of `bazdid.overview` with zero views and zero visitors and no records ask: `empty` is true; with a records ask it is false; a repeat with no item is empty.
  - `the client asks for views only when told`: `chat('x', null, null, { views: true })` posts `views: true`; `chat('x', null, null)` posts no `views` key (mock `request`).
- [ ] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- answer`.
- [ ] **Step 3: Implement** as in "Interfaces". `bindKey` is the kind, `from`, the `where` entries sorted by key, and `limit`. `loadAnswer` uses `Promise.allSettled`. `isEmpty` knows one read by name (`bazdid.overview`: no view and no visitor); a read it does not know is never empty. The `view` field of the two types imports `ViewNode` as a type from `$lib/api/views`.
- [ ] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: pass.
- [ ] **Step 5: Commit.** `feat(dashboard): an answer's view is read once per read, read only (#670)`.

### Task 9: The frame, its words and its catalog entry

**Files:** Create `web/dashboard/src/lib/view/AnswerView.svelte`, `AnswerView.catalog.ts`; modify `src/lib/view/index.ts` (one new line; the existing export lines are not edited), `src/lib/view/answer.test.ts`, `src/lib/messages/agent.ts`, `src/lib/messages/en/agent.ts`.

The words (Persian, then English): `viewLabel` «نمای پاسخ» / `The answer's view`; `viewShow` «نمایش نما» / `Show the view`; `viewOlder` «این نما هر بار که باز شود، با دادهٔ همان لحظه کشیده می‌شود.» / `This view is drawn from your data each time it is opened.`; `viewNow` «عددها همین حالا از داده‌های شما خوانده شده‌اند؛ دستیار آن‌ها را ندیده و ننوشته است.» / `These figures were read from your data just now; the assistant neither saw nor wrote them.`; `viewFailed` «این نما را نمی‌شود نشان داد.» / `This view cannot be shown.`; `viewEmptyTitle` «هنوز داده‌ای برای این نما نیست» / `There is no data for this view yet`; `viewEmptyText` «وقتی داده‌ای ثبت شود، همین‌جا دیده می‌شود.» / `It will show here once there is some.`

- [ ] **Step 1: Write the failing tests** in `answer.test.ts` (component tests; providers are fakes given through the `reads` prop; `settle()` from `$lib/testing/drawing`):
  - `one waiting state for the whole view`: while the item is pending the frame holds exactly one `[aria-busy="true"]` and no card; when it resolves the three cards, the panel and the table are there and nothing is busy but the table's own rows.
  - `one failed state with a retry that reads again`: a rejected read draws one `alert` with the retry button and no card; pressing it calls the provider again; a second, successful answer draws the view.
  - `a whole view with nothing to show draws one empty state`: `AGENT.viewEmptyTitle` once, no card, no panel.
  - `a drawing that throws shows the failed state`: a test renderer that throws is put into `VIEWS` under a test type for this test and taken out after it; the frame shows `AGENT.viewFailed`, and a sibling element rendered beside the frame is still in the document.
  - `a text prop is drawn as text`: a card whose label is `<img src=x>` (a tree a person could store): the label's characters are in the document as text (`getByText`) and the frame holds no `img` element.
  - `an older view reads only on request`: with `open: false` the frame shows the button `AGENT.viewShow` and the provider is not called; after a press it is called once and the view draws; the line `AGENT.viewNow` is under a drawn view only.
  - `the frame is a named region`: a `region` named `AGENT.viewLabel`.
- [ ] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- answer`.
- [ ] **Step 3: Implement** `AnswerView.svelte`: a `<section class="answer-view" aria-label={AGENT.viewLabel}>`; closed: the button and the line `viewOlder`; open: `loadAnswer(root, readOnly(reads))` on mount and on retry; the skeleton (`Skeleton`, `aria-busy`, `role="status"` with the kit's hidden «در حال بارگذاری»), the `ErrorPanel` with `onretry`, the `EmptyState`, or `<svelte:boundary>` around `<ViewTree {root} reads={loaded.reads} />` with a `failed` snippet that draws the same panel; then the line `viewNow`. Tokens only (`pnpm lint:styles`). `AnswerView.catalog.ts`: `id: 'answer-view'`, `kind: 'pattern'`, `surface: 'dashboard'`, `version: '1.0.0'`, its props, `data` and `operations` in words (it calls no command; it reads `GET /v1/bazdid/overview`, `GET /v1/daftar/tables`, `GET /v1/daftar/tables/{table}/rows`, `GET /v1/modules`, `GET /v1/sources/{name}`), `permissions` (what each read's route asks), `keyboard`, `phone`, `motion`, and five fixtures drawn with providers that answer from memory (`galleryReads` and small fakes): `loaded` (cards, a panel and a table), `waiting`, `failed`, `empty`, `older` (closed).
- [ ] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`. Expected: pass (`catalog.test.ts` picks the new entry up by itself).
- [ ] **Step 5: Commit.** `feat(dashboard): the frame of an answer's view: one waiting, one failed and one empty state, read only, a catalog entry (#670)`.

### Task 10: The conversation draws a view; the assistant screen asks for views

**Files:** Modify `web/dashboard/src/lib/components/patterns/Conversation.svelte`, `Conversation.catalog.ts`, `Conversation.test.ts`, `src/routes/agent/+page.svelte`, `src/routes/agent/agent.test.ts`.

- [ ] **Step 1: Write the failing tests.**
  - `Conversation.test.ts: with views on, a turn asks for a view and draws it under the answer`: `chat` resolves with a `view`; it was called with `('…', null, null, { views: true })`; under the assistant's bubble there is a region `AGENT.viewLabel` (mock `$lib/view/apiReads` so nothing is fetched).
  - `without views a turn asks for none and draws none`: the existing first test keeps its three-argument expectation unedited; a reply that carries a `view` draws no region.
  - `a restored conversation draws its newest view and offers the older ones`: three assistant messages with views: one drawn view, two buttons `AGENT.viewShow`.
  - `agent.test.ts: the assistant screen asks for views`: the page calls `chat` with `{ views: true }`. The existing expectation `toHaveBeenCalledWith('سلام', null, null)` in `sends on Enter, not on Shift+Enter` becomes `('سلام', null, null, { views: true })`: the one existing dashboard assertion this part changes; say so in the commit.
- [ ] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- Conversation agent`.
- [ ] **Step 3: Implement.** `Conversation.svelte`: the prop `views = false`; `send` calls `views ? chat(t, conversationId, context, { views: true }) : chat(t, conversationId, context)` and keeps `r.view` on the assistant message; `visible` keeps a message that has a view; in the list, `{#if views && m.view}<AnswerView root={m.view} open={i === newest || opened.has(i)} />{/if}` under the bubble, where `newest` is the index of the last visible message with a view and a press adds the index to `opened`; an `li` that holds a view gets the class `wide` (`max-inline-size: 100%`); no other rule and no markup of a message without a view changes. `+page.svelte`: `<Conversation views ... />`. `Conversation.catalog.ts`: one more line in `props` (`views`) and the two commands' `input` and `output` in words; `summary`, `fixtures` and `version` do not change (W19).
- [ ] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`. Expected: pass.
- [ ] **Step 5: Commit.** `feat(dashboard): the assistant screen asks for views and the conversation draws a reply's view under it (#670)`.

### Task 11: The proof in the browser

**Files:** Create `web/dashboard/e2e/answers.spec.ts` and eight PNGs; modify `web/dashboard/e2e/catalog.spec.ts` (`'answer-view'` as the first entry of `ENTRIES`).

The spec mocks, on top of `e2e/fixtures.ts` (a later `page.route` wins): `GET /v1/changesets` (none); `GET /v1/agent/conversations/c2` (a user message «بازدید این ماه چطور بود؟ نوشته‌ها را هم نشان بده.» and the assistant's message with the `reply` and the `view` of `e2e/fixtures/answer.json`); `POST /v1/agent/chat` (that file); `GET /v1/bazdid/overview` (thirty days with totals above zero and a previous period, as `bazdid.spec.ts` has); `GET /v1/daftar/tables` (one entity table `site_post`, label «نوشته‌ها», with a key column, a title column and a date column); `GET /v1/daftar/tables/site_post/rows` (five rows, `next: null`); `GET /v1/modules` (the fixture's). `settle(page)` waits for no `[aria-busy="true"]`, for the grid «نوشته‌ها» to hold six rows and for the fonts.

- [ ] **Step 1: Write the tests:**

```ts
// web/dashboard/e2e/answers.spec.ts
for (const size of SIZES) for (const mode of MODES)
  test(`answer ${size.width} ${mode}`, async ({ page, external }) => {
    // mock; sessionStorage 'agent.conversation' = 'c2' before load; setViewportSize(size);
    // open(page, '/agent', mode); settle;
    // toHaveScreenshot(`answer-${size.width}-${mode}.png`, { fullPage: true })
  });
for (const mode of MODES)
  test(`axe: answer ${mode}`, async ({ page, external }) => { /* open, settle, no violation */ });
test('answer: the overview is read once and the table once', async ({ page, external }) => {
  // count the requests to /v1/bazdid/overview and /v1/daftar/tables/site_post/rows: one each.
});
test('answer: a turn asks for a view and the reply draws it', async ({ page, external }) => {
  // type a question, Enter: the request body has views: true; the region «نمای پاسخ» shows
  // three cards, the panel «روند روزانه» and the grid «نوشته‌ها»; Tab reaches the table's
  // first header; nothing in the region is a button that edits, creates or reveals.
});
test('answer: a failed read shows one panel and a retry', async ({ page, external }) => {
  // /v1/bazdid/overview answers 500 once, then the fixture: one alert, «تلاش دوباره», then the view.
});
```

- [ ] **Step 2: Run under the lock and see the four screenshot tests fail** (no baseline yet): `bash web/dashboard/scripts/e2e-docker.sh answers.spec.ts --project=chromium`. The other tests pass. Playwright writes a missing baseline while it fails the test, so the four files may already be there.
- [ ] **Step 3: Make exactly those four baselines** on purpose: delete any `answer-*.png` this run wrote, then under the lock `bash web/dashboard/scripts/e2e-docker.sh answers.spec.ts --update-snapshots --project=chromium`. Open all four and look: the question on the start side; the answer's text; under it three cards with Persian digits, a change against the previous period and a trend strip with its two day labels; the panel «روند روزانه» with two lines; the table «نوشته‌ها» with five rows (cards at 360); the line about the figures; RTL; nothing clipped or overflowing at 360; both modes.
- [ ] **Step 4: The gallery entry.** Under the lock: `bash web/dashboard/scripts/e2e-docker.sh catalog.spec.ts --project=chromium -g "answer-view"` (fails on four missing baselines), then the same with `--update-snapshots`; open `answer-view-{360,1280}-{light,dark}.png` and look at the five fixtures.
- [ ] **Step 5: The whole dashboard suite, under the lock, without `--update-snapshots`:** `bash web/dashboard/scripts/e2e-docker.sh`. Expected: all pass, in both projects where #780 added the second. `git status` shows eight new PNGs and no changed one; `git diff --stat origin/dev -- web/dashboard/e2e/content.spec.ts web/dashboard/e2e/fixtures.ts web/dashboard/playwright.config.ts` is empty. A screenshot that differs is a bug to fix; it is never refreshed.
- [ ] **Step 6: Commit.** `test(dashboard): an answer with stat cards, a chart and a list in the conversation, at two widths and two modes; the frame's gallery entry (#670)`.

### Task 12: Records, the whole set, the draft pull request

- [ ] **Step 1: The decision record** `docs/adr/0670-answers-with-views.md`, titled `# 0670: The assistant answers with a view: a tree of offered catalogue entries built by operations, checked more strictly than a person's, stored with the reply, its figures read when it is drawn · two-way`, its next paragraph starting `**Status.**`. Context (ADR 0047's "What waits"; the index's X11 to X18; the four things the 6b-2 record left). Decision: the tools and the message shape (W2 to W6, W11); the offer and the stricter check (W7 to W10); the repair bound (W12, W13); storage and old views (W14 to W17); the frame (W18, W19); the streaming contract (W21). What is checked (the contracts table, as guarantees). Back-out. What waits. Add no row to `docs/adr/README.md`.
- [ ] **Step 2: `KERNEL.md`.** In the Proposed row `View`: the description gains "; what the assistant may place, and which read fields fit each fact, is an offer per view (ADR 0670)"; the consumers cell names "the assistant's answers in the dashboard conversation (stage 6b-3)" in place of "next: the assistant's answers (6b-3)". No other line.
- [ ] **Step 3: The claim, the migration and the Dockerfile rule.** Count the kernel a last time; the claim file's count equals after minus before, and `cargo test -p karb-core --locked --test architecture --test frozen_migrations --test sdk_boundary` passes. `git diff origin/dev...HEAD -- crates themes packs | grep -E 'include_str!|include_bytes!|#\[folder'` shows one new line, `views/assistant.json`, inside `crates/`. `git diff --name-only origin/dev...HEAD -- '*build.rs' deploy/`: nothing. `cargo test -p karb-server --locked --test docker_embeds`.
- [ ] **Step 4: The whole set, before any push, to the end.** `df -h /` first; under 40 GB free, stop and report which of these were left to CI. In this order:
  1. `cargo fmt --all --check`.
  2. The three clippy runs of `ci.yml`: `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo clippy --workspace --all-targets --locked --features cad -- -D warnings`.
  3. `cargo test --workspace --locked --no-fail-fast` (to the end: CI stops at the first failing file, this run must not).
  4. The legs that leave modules out: `cargo test -p karb-server --locked --no-default-features`; `cargo test -p karb-server --locked --no-default-features --features leads`; `cargo test -p karb-modules --locked --no-default-features`. `answers.rs` and `agent_answers.rs` have no feature gate and must pass in each.
  5. `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`.
  6. `grep -rnE "innerHTML[^;]*\.replace\(|\.replace\(/<" web/dashboard/src web/dashboard/e2e`: no new hit.
  7. Under the lock, no `--update-snapshots`: the whole dashboard e2e, then the site e2e (`pnpm -C web/dashboard e2e:site:docker`; nothing it draws is touched; if its build fails on code that is not in this branch, run it from a fresh copy of the tree; if disk or time does not allow, leave it to CI and say so).
  Clear the cargo target folder when the branch is done.
- [ ] **Step 5: The founder's look** (not committed, not a gate). Copy the four `answer-*.png` baselines to `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/answers/`, open each, and say what was seen; name the paths in the pull request and the report. Say plainly that the pictures show a mocked reply: the tree in them is the one the server's test checks, and the model's own choice of a view is proved by the kernel and server tests with a scripted model, not by a picture.
- [ ] **Step 6: Push and open the draft.** `git push -u origin feat/ui-answers`; `gh pr create --draft --base dev --head feat/ui-answers --title "feat(core): the assistant answers with a view of catalogue entries, its figures read when it is drawn (UI primitives stage 6b-3) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (X11 to X18; W1 to W22); `Part of #670`; the box (engine: the check, the two tools, the stored view; customer space: one column on `agent_message`; dashboard: the frame and the conversation; control room: none); why it is kernel (the assistant's turn and the view check live there; `KERNEL.md`); the kernel count before and after and the claim file; the migration's name; how it was checked (each run and its result; that no existing PNG, golden or fixture moved; the eight new baselines and what was seen; the two existing assertions that changed and why; Task 0's differences); the guarantees and their tests; that it needs the founder's `core-change` label. Report the number with a description in parentheses, and stop: no merge.

---

## Proof for the founder

**New, each opened and looked at:**

| File | What it shows |
|---|---|
| `web/dashboard/e2e/__screenshots__/answers.spec.ts/answer-{360,1280}-{light,dark}.png` (4) | The assistant screen with a question and an answer whose view has three stat cards, the daily trend as a chart in a panel, and a list of five records |
| `web/dashboard/e2e/__screenshots__/catalog.spec.ts/answer-view-{360,1280}-{light,dark}.png` (4) | The frame's gallery page: loaded, waiting, failed, empty, older |

**Unchanged, proved by the whole dashboard suite without a refresh:** every existing PNG, among them the eight `agent-empty-*` and `agent-conversation-*` of `content.spec.ts`, the four `conversation-*` and the other 220 of `catalog.spec.ts`, the 14 of `bazdid.spec.ts`, the 16 of `patterns.spec.ts` and, once #780 (screens from documents) is in, the four of `daftar-table.spec.ts`. `web/dashboard/e2e/fixtures/views.json` does not change. No golden under `crates/` changes.

**Expected to move, each named:** the eight new PNGs; `KERNEL.md` (one cell and one clause); two existing assertions (`crates/core/tests/view.rs: digits_in_a_repeat_are_refused_for_the_assistant`, last assertion, W8; `web/dashboard/src/routes/agent/agent.test.ts: sends on Enter`, one expectation, W4).

## Back-out

Revert the code. Keep the migration file and its checksum: a released migration is never removed, and `crates/core/src/db.rs` runs the migrator without `ignore_missing`, so a binary that lacks a migration a site has already run would refuse that site. The column `agent_message.view` stays and is ignored (every read of the table names its columns); stored trees go with their messages within 90 days. Conversations keep their text. Nothing else is stored: no setting, no table. To turn the feature off without a revert, stop sending `views` from `src/routes/agent/+page.svelte` (one attribute): no turn is then offered the tools.

## The kernel line estimate

| Where | Lines (estimate) | What |
|---|---|---|
| `crates/core/src/view.rs` | about +145 | `Offer` and its registry calls (35), the assistant's rules (50), `view_prefix` (30), `offers` (30) |
| `crates/core/src/agent/answer.rs` (new) | about +300 | the types and constants (35), the two specs (50), `Answer::run` with the gate, the base and the choices (130), the hints (45), the catalogue (25), `still_valid` and the prompt sentences (15) |
| `crates/core/src/agent/turn.rs` | about +70 | `run_turn_with`, the four seams, `store`'s column, `conversation_with_views` |
| `crates/core/src/agent/mod.rs` | about +5 | exports |
| **6b-3** | **about +520** (expect +400 to +700) | the index guessed +350, before the offer, the choices and the catalogue tool existed; Task 6 alone is about +45 |

Kernel on `dev` at `579ee069`: 37,298 lines against a limit of 37,303. The migration is not counted. The claim file is `crates/core/line-budget/670-answers-with-views.txt`.

## What is not hidden

- **What the assistant can show is narrow on merge.** Three declared reads exist. An answer can show the visit figures of the Bazdid overview (cards and the daily trend), any entity table the person may open as a list, and a repeat over a public source. It cannot show a sales total, a count of leads or a ranking: each needs a declared read, a route and a line in `apiReads`. The three bare charts are not offered until a read offers a field in their shape.
- **The text is still the model's.** The check covers the view. A model can still state a figure in its text; the prompt tells it not to, and no test can promise it. The line under every view says where the view's figures come from.
- **An old answer shows today's data.** No value is stored, so a view from last week draws this week's figures. The button on older answers and the line under a drawn view say so.
- **A fact's fit is by list, not by type.** The offer lists which fields fit which prop; inside a repeat over a public source the rule is still the field's name alone, so a wrong pairing there draws badly. The frame catches a drawing that throws; it cannot judge one that merely looks wrong.
- **A filter takes a choice where the caller gives a list.** `daftar.browse.table` is filled from the tables the person may open; a search text (`q`) and a number of days (`days`) are plain values, and the read answers with the person's own permissions whatever they are.
- **The digit rule is blunt.** A title cannot hold a number at all, a year included.
- **The catalogue costs a call.** A turn that draws spends one model call on `read__views` unless the conversation's history already holds it.
- **`view_prefix` has no caller yet.** It is the contract for a streamed turn that does not exist; only its test runs it.
- **An offer is not part of the served Definition.** The gallery does not show which views the assistant is offered; the server's test and `assistant.json` do.
- **The pictures show a mocked reply.** The tree in them is checked by the server's test; no picture proves what a real model will choose.
- **What waits:** `on` in an assistant's view as a confirmed command call (X12, after a reviewed door exists); `<type>.find` and report rows as dashboard reads; the three bare charts; streaming (X14); the compact line form of the operations (measure first: the turn's telemetry already holds the tokens of each call); the offer shown in the gallery; a read's fields with declared types; views in the page editor's conversation (X17).

## Where the index, the earlier plans and the code disagreed (the code wins)

Nothing below is reachable on `dev`: until this part no tool lets the assistant write a view, and `check_view(.., Writer::Assistant)` has no caller outside tests. The list says what this part settles before the first caller exists.

1. **Index: the base of 6b-3 is `feat/ui-screens`; the brief: `dev`.** #780 (screens from documents) is open; this part uses five things it adds. W1.
2. **Index: "`agent_view (conversation_id, seq, tree)`, the next free migration number".** A migration is named by UTC time and has its own checksum file under `frozen/` (`crates/core/migrations/README.md`); the folder does not exist on `dev`. W14 stores a column.
3. **Index: "each part takes the next decision record number free".** A record's number is its issue's (`docs/adr/README.md`), and a pull request adds no row.
4. **Index: move `CORE_LINE_BUDGET` per commit.** The limit is the constant plus one claim file per pull request (`crates/core/line-budget/README.md`).
5. **Index X13: five operations refused.** `KINDS` has twelve; `unwrap` is in neither list. Under the view rules `wrap` and `unwrap` would apply to a layout view, and an `on` operation is `node.on`, not `view.on`. W5.
6. **Index: raw HTML in a prop is refused as `type`.** To the schema a string that holds markup is a string. The dashboard never draws a prop as markup (no `{@html}` under `src/lib/components` or `src/lib/view`), and W9 adds the kernel's own refusal (`view.markup`) with its test.
7. **Index X16 and the 6b-1 plan against the brief's "no literal figures".** On `dev` the digit rule holds only for text inside a repeat (`view.rs: props_check`), and `digits_in_a_repeat_are_refused_for_the_assistant` pins a digit outside a repeat as allowed. W8.
8. **Index: "a few stat cards, a chart, a list of records".** On `dev` no declared read offers a field that fits `line-chart.series`, `bar-chart.data`, `donut-chart.data` or `report-panel.data`; #780 adds `trend` for the panel. ADR 0047 says a path is checked for its field's name, not its type. W7.
9. **Index: `entity-form` and `list-detail` among the composable views, and "a view cannot run a command".** Both run a record's commands through loaders the read gives (`apiReads.ts`: `run`, `loadValue`). W7 and W18.
10. **Index: `Conversation.catalog.ts` gains a fixture with a view.** The entry's gallery page is screenshotted whole (`catalog.spec.ts`), so a fixture moves four baselines. W19.
11. **Index: "only in `variant="screen"`".** `variant` chooses between growing and scrolling; the page editor's conversation differs by its `context`. W4.
12. **Index: a new `e2e/conversation.spec.ts`; tests in `agent_turn.rs`, `agent_api.rs`, `bot_api.rs`.** The assistant screen's e2e is in `content.spec.ts` (eight baselines); three open pull requests edit the first two Rust files. W20.
13. **Index X15: "after the last call the reply goes out without a view and says so".** A capped turn answers `CAPPED_REPLY`, which speaks of a proposal. W12.
14. **Index: "`ChatReply.view` (`{root}`)".** The reply carries the root node itself, as a screen document's `root` does.
15. **Index and X13: "the tool `view.show`".** `command_name("view__show")` is `view.show`, which is not in the registry, so `run_tool` would answer "unknown tool": the tool is taken before that refusal. W2.
16. **The 6b-1 plan: errors as code, path and message.** `view::apply` stores the code in the message's place; the sentences are added in `answer.rs`.
17. **The 6b-2 plan and record: the four things a view without a route needs.** Confirmed in the code: `ViewNode` draws a skeleton or an error panel per bound node with no retry; `apiReads` asks once per node; no screen uses `apiReads`.
18. **The brief: "what the context line is" under `crates/core/src/agent/`.** The context line is the server's (`crates/server/src/api/agent.rs`: `CONTEXT_MARK`, `context_line`, `shown_content`); the kernel's turn receives it as part of the text.
19. **Index, seams: "the turn's actor is `Actor::agent_for` the person".** True for the turn. A view's reads run in the browser as the signed-in person, with that person's permissions at the time of looking.
20. **`crates/server/src/views.rs`'s header on `dev` names ADR 0044;** the record is 0047 (#780 corrects the comment).
21. **`STATE.md` and the earlier plans write the e2e lock with plain `mkdir`,** an alias on this machine. The form here uses `/bin/mkdir` and `/bin/rmdir`.

## How this plan was checked

Read in `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b3-answers` at `579ee069`, reading and `grep` only, nothing compiled or run: `crates/core/src/view.rs` (all); `site/change.rs` (all: `ChangeOp`, `KINDS`, `TreeRules`, `check_new`, `apply_one`, `apply_tree_with`); `site/node.rs` (`Node`, the limits); `site/source.rs` (`sources_json`, `Bind`); `site/action.rs` (`ROOTS`); `agent/turn.rs`, `tools.rs`, `brain.rs`, `mod.rs` (all); `capability/ai.rs` (all), `redact.rs` (the head), `mod.rs`; `retention.rs` (all); `auth.rs: agent_for, can`; `module.rs: RESERVED_TABLES`; `daftar/catalogue.rs` (the rules for `agent_message`, `changeset`, `bot_turn`; `TableSpec`, `catalogue`, `table`); `definition.rs` (`Definition`, `VOCABULARY`); `db.rs` (the migrator); `migrations/README.md`, `0008_agent.sql`, `0019` (`bot_turn`), the folder listing; `line-budget/README.md` and every claim; `tests/view.rs`, `agent_turn.rs` (setup, helpers, test names, `turn_includes_brain_and_tools`, `turn_redacts_owner_phone`, `turn_event_has_no_text`), `page_change.rs: pc_views, the_operations_apply_to_a_view_tree_too`, `frozen_migrations.rs`, `architecture.rs` (F20, F21). Server: `src/views.rs`, `src/api/views.rs`, `api/agent.rs`, `api/bot.rs: chat`, `api/daftar.rs` (routes, `spec_for`, `tables`), `api/bazdid.rs` (routes), `api/mod.rs`, `app.rs` (the agent's dependencies, `views::install`), the ten view Definitions (props, facts, reads, variants, fixtures); `tests/agent_api.rs` (setup and names), `views.rs`, `bot_api.rs` (names), `bot_common/mod.rs`; `crates/hub/src/site.rs: Chat`. Dashboard: `src/lib/view/` (every file), `routes/agent/` (all), `components/patterns/Conversation.svelte`, `.catalog.ts`, `.test.ts`, `components/catalog.ts`, `catalog.test.ts`, `ErrorPanel.svelte`, `EmptyState.svelte`, `data/DataTable.svelte` (props), `api/agent.ts`, `api/views.ts`, `api/daftar.ts` (`Table`), `types.ts` (the chat types), `messages/agent.ts`, `routes/bazdid/load.svelte.ts`; `e2e/fixtures.ts`, `content.spec.ts` (the assistant's mocks and screens), `catalog.spec.ts`, `bazdid.spec.ts` (mocks), the baseline folders and counts; `playwright.config.ts`, `package.json`. Records: `docs/adr/README.md`, `0047-views.md`, `KERNEL.md` (the View row), `.github/workflows/ci.yml` (the legs and the three clippy runs), `core-change.yml`, `scripts/adr-index`, the AI program and its work packages. In `.worktrees/ui-stage6b2-screens` at `359d35fb`: the diff against `dev` (file list), `reads.ts`, `adapters.ts`, `index.ts`, `drawing.ts`, `playwright.config.ts`, `e2e/fixtures.ts`, `scripts/e2e-docker.sh`, `views.rs`, `docs/adr/0670-screens-on-the-tree.md`. On GitHub, read only: the open pull requests and the files of #763, #764, #766, #767, #777, #778; `git fetch` of three of their branches (remote-tracking refs only; no branch made) to read their `turn.rs`.

**Not determined, because nothing was run:** where exactly the seams sit in `turn.rs` on the day of the build (Task 0 Step 3); whether a Daftar, upgrade or invariants test lists the columns of `agent_message` (Task 5 Step 4 gives the answer either way); whether `<svelte:boundary>` behaves under jsdom as in a browser (if not, the throwing-drawing test moves to the e2e spec); whether the frame at 360 px needs the table's toolbar off to fit (the proof answer sets `tools: false`); whether axe accepts the panel's heading level inside the conversation (the panel's `level` prop is there if not); how many tokens the catalogue costs (the turn's telemetry will say); whether #780 and the three AI-lane pull requests merge before the build (Task 0 covers each case); the exact kernel count (the claim file holds the measured one).
