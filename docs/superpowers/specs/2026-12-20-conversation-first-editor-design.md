# Conversation-first page editing

**Date:** 2026-12-20 · **Status:** draft for the founder; slice 1 is built in the same pull request. **Issue:** #653.
**Code state verified:** Karbaft `dev` at `da684210`.
**Builds on:** FD-18 (`2026-12-07-rangnameh-composer-design.md`, "no free canvas"), FD-27 (`2026-12-08-ui-catalog-design.md`), the page model RFC (`2026-12-20-page-model-layout-as-data-rfc.md`, #651), the C0 plan (`docs/superpowers/plans/2026-12-20-c0-first-real-run.md`, draft PR #650, read on its branch).
**Box:** engine (`karb`): the dashboard and one server route.

## 1. Intent

The owner changes a page by saying what they want. The assistant proposes a change, the real renderer shows it, the owner approves or rejects. The form stays as the second way in. This is the editor Karbaft competes with, instead of a canvas page builder: WordPress page builders win on direct manipulation; Karbaft can win on "say it, see it, approve it", in Persian, on a phone.

## 2. Today (verified)

| Part | Where | What it does |
|---|---|---|
| Chat turn | `crates/server/src/api/agent.rs` (`POST /v1/agent/chat`), turn in `crates/core/src/agent/turn.rs` (`run_turn`) | `{conversation_id?, text}` in, `{conversation_id, reply, changeset_id}` out. Write tools are queued into one changeset per turn, simulated, never applied |
| History | `GET /v1/agent/conversations/{id}` | The caller's own conversation, tool messages removed |
| Changesets | `crates/server/src/api/changesets.rs` | List, read, approve, reject (through `Commands::run`), and `GET /v1/changesets/{id}/preview/{page_id}`: the page as approval would leave it, drawn by the public renderer |
| Assistant screen | `web/dashboard/src/routes/agent/+page.svelte`, `lib/ChangesetCard.svelte` | The conversation and the pending changesets as cards with a diff, approve and reject; the preview opens as a separate tab |
| Page editor | `web/dashboard/src/routes/e/[type]/[id]/+page.svelte`, `PagePreview.svelte` | The schema form; beside it on a wide screen (in a sheet on a phone) the page as typed, drawn by the server from the draft (`POST /v1/theme/preview` with `draft_page`) |

The gap: the conversation lives on its own screen, knows nothing about the page being edited and has no preview beside it; the page editor has no conversation. "Change this page's title" on the assistant screen makes the model guess which page.

## 3. Approaches

| | How | Trade-off |
|---|---|---|
| **A (chosen)** | **The conversation inside the page editor**, as the first of two ways in; the proposal shows in the editor's own preview frame with approve and reject there | The owner never leaves the page; the turn knows the page; the preview is the existing faithful one. Needs the conversation as one reusable pattern |
| B | The assistant screen with a page picker | One screen, but the owner edits a page from somewhere else and still flips to the editor to see it |
| C | A canvas (drag blocks on the page) | Rejected: FD-18's "no free canvas"; breaks phones, RTL and agent editing; and it competes with page builders on their own ground |

## 4. Design

1. **One conversation pattern.** `lib/components/patterns/Conversation.svelte` is a catalog entry (`conversation`, FD-27) with its data and operation contract. The assistant screen and the page editor both use it. It owns the messages, the examples, the "thinking" line, the error panel and the message box. It never approves anything: a turn that proposes a change hands the changeset id to the screen (`onproposal`).
2. **The turn knows the page.** `ChatIn` gains an optional `context: {type: "page", id}`. The server checks it (`page:read`, the page exists) and puts one context line before the person's text: `[context] The owner is editing the page with id "…" (address /…, title "…"). Unless they name another page, "this page" means this one.` The model sees it; `GET /v1/agent/conversations/{id}` strips it, so the person's history shows only what they wrote. Unknown context kinds are refused at parse time. A change in `crates/server` only.
3. **Two ways in.** In the editor of a saved page: «گفت‌وگو» first (default) and «فرم» second, as a pressed-button group. Both panels stay mounted, so typing in the form survives a switch. A new page has the form only (there is nothing to talk about yet). The page's conversation is kept per browser session under `page.conversation.<id>`.
4. **The proposal in the preview frame.** When a turn returns a changeset, the editor reads it and shows `ProposalPreview` where the draft preview was: the summary, the page drawn by `GET /v1/changesets/{id}/preview/{page_id}`, and «تأیید و انتشار» and «رد», which are the existing changeset approve and reject. A proposal that changes only another page says so and links to the assistant screen. On a phone the button under the form becomes «دیدن پیشنهاد» and opens the same panel in the sheet.
5. **After a decision.** Approve: the proposal closes, a toast says so, and the form and the draft preview reload from the saved page (without hiding the screen). Reject: the proposal closes and the draft preview comes back. A stale proposal (`changeset.stale`) says so in Persian and stays until rejected.
6. **No second approval concept.** Approve and reject are `POST /v1/changesets/{id}/approve|reject`, the same as the assistant screen's cards.

## 5. Where approvals go next (C0)

The C0 plan (#650) names one **approval inbox** (`GET /v1/inbox` over page changesets, engine approvals and CRM drafts) and one **proposer gate**. The founder has since asked for approval to become one primitive rather than a view over three stores (2026-12-20). The conversation pattern is built so that move needs no rewrite: it only assumes

- a turn may return a proposal id,
- a proposal can be previewed,
- a proposal can be approved or rejected.

Today those are `changeset_id`, the changeset preview route and the changeset decide routes. When the approval primitive lands, `onproposal` receives its id, `ProposalPreview` calls its preview and decide endpoints, and the inbox lists the same item; the conversation component does not change. If the chat assistant moves onto the engine (the rest of C0), the HTTP contract of the turn is what this slice depends on, and the plan does not change it.

## 6. Slices

| Slice | What | Status |
|---|---|---|
| 1 | The conversation pattern (assistant screen unchanged in behaviour), two ways in, the page context checked on the server, the proposal in the preview frame with approve and reject, the phone sheet | **Built in this PR** |
| 2 | An outline view of the page (sections and blocks as an indented list: move, duplicate, remove), beside the conversation | Next |
| 3 | Proposals that span several pages (a site-wide change): the proposal panel lists each page with its own preview | Later |
| 4 | The tree page model of the RFC (#651): proposals carry tree ops (`insert`, `move`, `wrap`, `set_style`) and the outline view becomes the tree view | After the RFC is decided |
| 5 | Voice: speak the request; the transcript goes into the same box | Later; needs an Iranian speech-to-text provider |

## 7. Not decided here

- Whether a proposal should apply to the form as an unsaved draft instead of publishing on approval (today approval publishes, as on the assistant screen).
- Whether the context should carry the unsaved form draft (today the model sees the saved page through its read tools).
- Assistant quality: prompts, the Persian case set (#626 question 4) and model choice. Untouched by this slice.
- Where approvals live (§5): the C0 decisions D4 to D11 and the founder's call on one approval primitive.

## 8. Consequences if wrong

- **If owners prefer the form:** «فرم» is one tap away and keeps the draft; making it the default is a one-line change.
- **If the context line misleads the model:** it is one line from the server, visible in the model input only; removing `context` from the dashboard call returns to today's behaviour with no data change.
- **If C0 changes the approval endpoints:** only `ProposalPreview` and the two API helpers change (§5).

## 9. Verification (slice 1)

- `cargo test -p karb-server --test agent_api`: 9 tests, 2 new (the context reaches the model and stays out of history; an unknown page, an unknown context kind and a person without `page:read` are refused).
- `pnpm -C web/dashboard check`, `test`, `lint:styles`, `tokens:check`.
- Docker e2e under the lock: the `conversation` catalog entry (360 and 1280 px, light and dark, axe), a new test of the editor's conversation and proposal, and the existing suite.
