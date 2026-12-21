# UI Primitives Stage 4: Binding and Action Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** What a public page reads from the business and what it runs become data on a node, checked by the kernel, instead of special cases written by hand. A block says what it reads (`bind`: a named public source, equality filters, a limit) and what it runs (`on.submit`: a named intake command, its input as paths into the submitted form). The blog list and the shop's product grid read through declared sources; the contact form and a module page's request form run through one visitor path with one table of error messages. A person in the page editor and the assistant through `page.change` set both with the same operations. Nothing a visitor can read or run grows by a single field or command, and every existing page renders and behaves exactly as before.

**Architecture:** A new kernel file, `crates/core/src/site/source.rs`, holds the source registry (a module declares a source with `ModuleBuilder::source`; the server declares the one built-in source, `site.posts`), the `Bind` shape and its check, and the one read function, which clamps the limit and keeps only the fields the source declared. A block's Definition says which source it reads and how its props make the default binding (`BlockDef.data.reads`), so a stored page without `bind` reads exactly what it read before. The server's renderer asks the kernel for each block's binding, reads it on the read-only snapshot with the existing two-second limit, and hands the result to the template; `render_block` names no block type except `booking`, which stays a leaf (see decision B6). Part 4b adds `crates/core/src/site/action.rs`: the `On` shape, the path grammar, the registry of intake commands and the check; the form block's Definition says how its `target` prop makes the default action (`BlockDef.data.acts`). A new server file, `crates/server/src/action.rs`, is the one visitor path (closed check, honeypot, rate limit, consent, input from paths, run as the anonymous visitor, error mapping) used by the form block and by module pages, and the one table of field messages, from which the dashboard's copy is generated.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja, sqlx (SQLite); SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** `docs/superpowers/plans/2026-12-20-ui-primitives.md` (the map: primitives 5 Binding and 6 Action, "Rules the program carries", the stage table), on the branch `docs/ui-primitives-plan`; the inventory `docs/research/2026-12-20-ui-primitives-inventory.md` §6 and §7 (draft PR #659, UI primitives inventory); the stage 2 plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md` (Node, `ChangeOp`, the shared case file); the stage 3 plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage3-scale.md` (3b: `Block.style`, `style_allowed`, `x-style`, the `group` widget); the AI program `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (primitive 3 Proposal and `Commands::submit`, primitive 6 Read projection); `docs/superpowers/specs/2026-12-17-module-sections-design.md`; ADR 0026 (module public pages); `KERNEL.md`.
**Status:** approved to build as part of the program (the founder, 2026-12-20: "go till the end"). The choices this plan makes inside the stage are listed under "Decisions this plan takes" with their defaults; they wait for his eye on his return. **Issue:** #670 (UI primitives program).

## Two pull requests, stacked

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 4a Binding | `feat/ui-binding` | the last branch of stage 3 (`feat/ui-scale-style`) | Sources and their registry, `bind` on a block, the posts list and the shop grid read through sources, `BlockLoader` gone, the security list of public sources, the editor's data form | None changes. Proved by snapshots taken before any code moves |
| 4b Action | `feat/ui-binding-action` | `feat/ui-binding` | `on` on a block, the path grammar, the intake command registry, one visitor path for the form block and module pages, one table of field messages (the dashboard's copy generated from it), the editor's action form | None changes for a page that sets no `on`. A page may now narrow what its form sends |

The brief names one branch, `feat/ui-binding-action`; this plan keeps that name for the branch that ends the stage (4b) and adds `feat/ui-binding` below it.

Why two: Binding opens a read path from business data to an anonymous visitor; Action is the write path from an anonymous visitor into the business. They are two different security reviews, with different attackers and different tests, and each moves code that runs on every public page (the renderer; the form handler). Together they are about 2,600 changed lines (estimate) across the kernel, the server, the shop module, templates' callers and the dashboard; in one diff a reviewer cannot keep the read rules and the write rules apart. Apart, 4a is judged by its snapshots and its read-safety tests, 4b by its snapshots and its write-safety tests, and 4a can merge while 4b is in review. The cost is a second `core-change` label and two edits of the shared operation list (`KINDS` grows by one in each part). This is the reasoning of stage 2's N5 and stage 3's S5.

## Global Constraints

- **The base.** Stage 4 starts on `feat/ui-scale-style` as stage 3 left it. This plan was written against `feat/ui-change` (part 2b, `f284dc53`) and the stage 3 plan; Task 0 reads what 3a and 3b actually merged and lists every difference from what this plan names (in particular `Block.style`, `node::style_allowed`, `node::style_schema`, `x-style`, the `group` widget of `SchemaForm.svelte`, and the line numbers of `crates/server/src/public.rs`). Where this plan and the merged code differ, follow the code and list each difference in the pull request.
- Both parts are kernel changes, each with the founder's `core-change` label. Never add the label yourself. Under decision U12's default both are opened as drafts and marked ready only when the order of kernel pull requests reaches UI stage 4 (after UI stage 3 under U12 (a)), or when the founder says so; 4b is marked ready only after 4a has merged.
- **Never merge into `dev`, never update a branch from `dev`, never run `gh pr update-branch`.** Only the session `release-agent` merges pull requests. If `feat/ui-scale-style` moves, rebase `feat/ui-binding` onto it, then 4b onto 4a.
- Issue and pull request comments and edits go only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). The raw `gh pr edit|comment` and `gh issue comment|edit|close` commands are denied on purpose.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`) rises by exactly what each part adds, measured against that part's base. Task 0 and Task 9 raise it by working room first (600 and 500); Tasks 8 and 15 set the measured numbers. Estimates: 4a about +340, 4b about +280, together about +620 (all estimates; see "The kernel line limit").
- **Behaviour does not change for existing pages.** At every commit after Task 1, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`: the golden files (`crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html`), the stage 2 snapshots (`every_block.html`, `packs.txt`, `pack_fields.txt`), stage 3's snapshots (`looks.txt`, `type_pairs.txt`, `choices.txt`, `derived_css.txt`), the new snapshots of Task 1 (`bound_blocks.txt`, `form_outcomes.txt`) and the dashboard fixtures (`web/dashboard/e2e/fixtures/settings.json`, `preview.json`) all pass. The exceptions are named where they happen, each in its own step with its diff read: stage 3's `crates/core/tests/fixtures/schemas.json` (the page half gains the `bind` and `on` fields of a block, the `reads` and `acts` of three catalogue entries and the `x-sources` and `x-actions` keywords: Tasks 3 and 10); and in 4b the generated message file `web/dashboard/src/lib/messages/field-codes.json` (new, Task 12). Never refresh any other golden file in this stage; a diff is a bug to fix.
- **Stored data stays valid.** No stored row is rewritten and no migration runs. `bind` and `on` are new optional keys of a stored block, written only when an owner, a pack or the assistant sets them. A block's `bind` and `on` are stored as JSON values and parsed when checked and when used, so a malformed one never makes a stored block unreadable (`Page::lenient` keeps the block; the renderer skips only what it cannot use).
- **No value from the visitor reaches a source.** In this stage a binding's `where` and `limit` are literals the owner saved. The query string, the form and the address never feed a binding. (Booking's free-time read does take the visitor's choices; it is not a binding in this stage, decision B6.)
- **Expressions stay paths.** The only place a string is read as an expression is an action's `input`, and there it must be exactly one path. Props, `where` values and every other string stay text; templates escape output as today.
- **Layout primitives, a recursive renderer and repeated children are not added.** A bound block's own template still draws its items. They are map stage 5.
- Modules use `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`). This stage changes the SDK: `SourceDecl`, `SourceQuery`, `SourceRead` and `BlockData`, `BlockRead` are exported; `BlockLoader` and `ModuleBlock.load` go (their one user, the shop, moves in Task 4).
- Local runs: only the named test binaries, with `export CARGO_BUILD_JOBS=3` and `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (shared by the stage builds, one after another; leave it in place); check `df -h /` first and do not cold-build Rust under 60 GB free. Building any `karb-server` test in a new worktree needs `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` first (`crates/server/build.rs` embeds the dashboard). CI is the gate for the workspace and for Playwright (`dashboard-e2e`, `site-e2e`); run Docker e2e locally only under the lock in the brief's rules, and only where a step says so.
- Plain English in code comments and documents, no em dashes. Dashboard wording goes in `web/dashboard/src/lib/messages/*.ts` with its English counterpart in `web/dashboard/src/lib/messages/en/*.ts`.

## Review Focus

1. **A visitor reads nothing new** (4a). A binding can name only a source that is registered; a source is registered only by code (a module or the server), over a record that has no retention rule and is not an intake record, and is listed with its fields in the reviewed list of `crates/server/tests/h0_safety.rs`. The kernel keeps only the declared fields of every item and never more than the declared limit. The editor's own permissions play no part: a bound read runs with no actor at all. Tests in Tasks 2, 4 and 6.
2. **A visitor runs nothing new** (4b). An action can name only `<type>.intake` of a registered intake record whose `target` agrees with the block's own; at run time it still needs the enabled module's intake permission, runs as the anonymous visitor through `Commands::run`, and passes the same honeypot, per-address limit, body limit and consent as today. `page` and `consent` are always set by the server. Tests in Tasks 10, 11 and 13.
3. **Nothing renders or behaves differently.** Task 1's snapshots (posts with data in Persian and English, the shop grid and strip with and without a category, an unknown category, the module switched off; every form outcome in two languages; the module page's request form) are taken on the unchanged base and never refreshed. Tests in every task.
4. **One mechanism, not two.** After 4a, `BlockLoader` and the `posts` special case are gone; after 4b, `forms.rs` names no block type and both visitor forms go through `crates/server/src/action.rs`. Guard tests in Tasks 5 and 11.
5. **The owner sees what the assistant proposes.** A changeset that changes a block's `bind` or `on` shows it on the card before approval (Tasks 7 and 14).

## Decisions this plan takes (defaults, for the founder's eye)

| # | Question | Default taken | Other option | Why the default |
|---|---|---|---|---|
| B1 | What a source is | **(a)** A named, code-declared read: `SourceDecl { name, record, label, key, fields, filters, max_limit, read }`, registered by a module through `ModuleBuilder::source` (owner = the module) or by the server for the kernel's own records (owner `site`). Every source is public by declaration; there is no private source | (b) Generated `<type>.find` reads per record, as the map sketched | (b) is the AI program's Read projection, which is for the owner's agent and is refused for a visitor (AI primitive 6: "refused for a visitor"). A record's agent-readable fields are not the fields an anonymous visitor may see. A visitor-facing read must be written and reviewed on purpose, so it is declared code with a reviewed entry, as module public pages are (ADR 0026, `REVIEWED_PUBLIC_PAGES`) |
| B2 | How a block that reads today keeps reading the same | **(a)** Its Definition declares the default binding made from its props (`BlockRead { source, limit_prop, default_limit, where_props }`); a node's own `bind`, when set, replaces it | (b) A migration that moves `count`, `category` and `limit` out of props into `bind` (the block's Definition reaches version 2) | (a) changes no stored page, no template and no theme package. (b) breaks every theme override that reads `block.props.count` (the storefront package's `posts.html` does) and needs the version-2 migration hook, which no stage has built |
| B3 | Where a bound block's data reaches the template | **(a)** As `block.data` = `{ <key>: [items] }` (the shop's `block.data.products` exactly as before), and also as the top-level name `<key>` (so `posts.html` and the storefront's copy keep reading `posts`) | (b) Only `block.data`, and every template that reads `posts` is edited | Built theme packages (`themes/active` on storefront sites) keep their old copies of the templates until rebuilt; (b) would empty their post lists. The key is checked at registration against the names a block's context already uses |
| B4 | Which nodes may carry `bind` and `on` | **(a)** A page block whose Definition declares `reads` (today `posts` and `shop_products`) may carry `bind`; one that declares `acts` (today `form`) may carry `on`. A section, the root and every other block may not (`node.bind`, `node.on`) | (b) Any block | A leaf template draws only the items it was written for. Without repeated children (map stage 5) a `bind` on a hero or a text block would read data nobody shows, which is a read with no purpose |
| B5 | The second consumer of Action | **(a)** Module pages: a module page's `intake` (ADR 0026) becomes the same `On`, passes the same check at boot and runs through the same visitor path as the form block | (b) The dashboard's `EntityForm` declares its commands in the `on` shape. (c) Booking's hold | (a) is the other place an anonymous visitor runs a command, and its handler (`module_pages.rs::submit`) duplicates the form's honeypot, limit, input and error steps; moving it removes a real second copy and is checked by real visitor tests. (b) runs as the signed-in person through `/v1/commands` and would use none of the kernel's new code, only its shape: a rename with no check behind it; it belongs with the dashboard's screens on Node (map stage 6). (c) reserves SMS code quota on three limiters, sends a code, binds the service to a slot token and maps answers to `q_<i>`; a generic path that could do that would be wider than today's, which this stage must not be |
| B6 | Booking | **(a)** Stays a leaf with its own routes and its own free-time read; the one type-name check left in the renderer is `booking`, pinned by a test. Its error mapper takes its messages from the one table | (b) Make its free-time read a source and its hold an action | Booking's read takes the visitor's choices (service, provider, day) from the address. A source that takes visitor input, and an action that sends SMS codes, are both wider than anything else this stage opens. The inventory reached the same verdict ("Booking stays a leaf for now") |
| B7 | `where` | **(a)** Equality on filters the source names, with literal values: a string of at most 100 characters with no `{{`, a number or a boolean. A filter that is absent, null or `""` does not filter | (b) Ranges, lists, conditions | The map's rule ("equality on named fields only"). The shop's category is the one filter with a consumer |
| B8 | Limits | **(a)** At most 8 reading blocks per page (`bind.count`, default bindings included); a source's `max_limit` at most 48 (checked at registration; posts 12, shop 24); a bind's `limit` 1 to the source's `max_limit`; each read 2 seconds (today's module-block limit) on one read-only snapshot per page; identical bindings on a page read once | (b) A total time budget per page | Today a page has no limit on reading blocks, posts have no time limit, and the shop's reads have two seconds each. (a) bounds the worst page at 8 reads and 8 × 2 seconds and keeps every stored page rendering; no pack page holds a reading block today. A total budget could skip blocks that render today when the disk is slow |
| B9 | `input` of an action | **(a)** A map from the command's intake field to exactly one path `{{form.<field>}}`, where `<field>` is a field the block's template posts; `page` and `consent` cannot be mapped (the server sets them); absent `input` means today's behaviour (every intake field present in the post) | (b) No `input` until form fields are nodes | (a) gives the owner one real power (narrow what is sent, rename a field) with the grammar the map asks for, and the narrowing can only remove what a visitor's post reaches. It is also the only consumer of the path grammar in this stage |
| B10 | `on.submit.command` and the form's `target` | **(a)** Both stay; when a form carries `on`, its command must be `<target>.intake` (`on.target`). The form's `target` prop stays the editor's choice of record | (b) `on` replaces `target` | (a) keeps a reverted 4a binary safe: it ignores `on`, reads `target`, and runs the same command. (b) needs the form's Definition at version 2. The redundancy goes when the form becomes a composition (map stage 5) |
| B11 | The one table of field messages | **(a)** The server's visitor table (Persian, Arabic, English, `crates/server/src/wording.rs` keys `err_*`, mapped by `action::FIELD_CODES`) is the one table; the dashboard's rows for the same codes are generated from it into `web/dashboard/src/lib/messages/field-codes.json` by a test, as `settings.json` is. Codes only an owner sees (`slug`, `contrast`, `block.*` and the rest) stay dashboard-only | (b) A table in the kernel, as the map sketched (`field_messages` beside `command.rs`). (c) Two tables and a parity test | The wording already lives in the server with three languages, and the kernel needs none of it: (b) adds kernel lines for text. (c) is two tables. With (a) the Persian dashboard text does not change (the five shared Persian strings are already equal); the English dashboard text changes for `maxLength`, `phone` and the fallback, to the visitor wording |
| B12 | The dashboard's own data and commands | **(a)** Not touched: `DataContract`, `OperationContract`, `EntityForm`, `ReportPanel` and the table loaders stay. The page editor gains the data and action forms; the changeset card shows `bind` and `on`; the field messages come from the one table | (b) Feed a `ReportPanel` from a source by name now | A dashboard report reads as the signed-in person, not as a visitor; it needs Read projection (AI stage 3) and the dashboard's screens on Node (map stage 6). Doing it now would define a second read permission |

## The five security points, answered

| # | Rule | Where it is enforced | Proved by |
|---|---|---|---|
| 1 | **A binding reads only a source a module declared public, and only that source's declared fields.** A source is declared in code with its record, its fields, its filters and its maximum. Boot refuses a source whose record has a retention rule (`Entity::RETENTION_DAYS`, the kernel's mark of personal data) or is an intake record (`INTAKE_FIELDS`), or whose record does not exist. Every registered source is in the reviewed list `REVIEWED_PUBLIC_SOURCES`. A binding naming anything else is refused at save. The kernel's read keeps only the declared fields of each item and truncates to the limit, whatever the source's code returns. A bound read runs with no actor: the editor's permissions do not make anything public | `source::register` (name, key, limits); `ModuleRegistry::build` → `source::check_records` (records); `Page::check` → `source::bind_errors` (save, every save path: entity create and update, `page.change` and its aliases, pack apply, changeset simulation); `source::read` (projection, clamp); the renderer reads only through `source::binding_of`, which ignores a `bind` on a block whose Definition does not read that source | `crates/core/tests/source.rs`: `a_source_over_personal_records_does_not_boot`, `a_source_over_an_intake_record_does_not_boot`, `the_read_keeps_only_declared_fields`, `the_read_never_returns_more_than_the_limit`. `crates/server/tests/h0_safety.rs`: `public_sources_are_reviewed`. `crates/server/tests/binding_action.rs`: `a_page_cannot_bind_to_personal_data` (as the owner with every permission: `lead.find`, `lead`, `crm_contact.find`, `appointment.find`, `shop_request.find`, `end_user.find`, `leads.list` each refused with `bind.source`, through the entity API and through `page.change`), `no_public_source_reads_personal_records`, `a_bind_written_around_the_check_reads_nothing` |
| 2 | **An action runs only what a visitor runs today, through the same checks.** Save: the command must be `<type>.intake` of a registered intake record and agree with the block's `target`; `input` keys must be intake field names other than `page` and `consent`; values are paths into the form. Run: the block's Definition must declare `acts`; `<type>:intake` must be among the enabled modules' intake permissions (`ModuleRegistry::intake_perms`), else the visitor sees "closed"; the command runs as `Actor::visitor(intake_perms)` through `Commands::run`, whose visitor gate allows only `VISITOR` commands and `Auto` commands within those permissions; the honeypot (`website`), the per-address limit (`RateLimiter::intake`, 5 per 10 minutes), the 16 KiB body limit (`forms::BODY_LIMIT`), consent for a variant that asks for it, and module pages' same-origin check (`origin::same_origin`) all stay, in today's order. `page` and `consent` come from the server. An owner's command can never be named: no command but `*.intake` passes the save check or the run | `Page::check` → `action::on_errors`; `ModuleRegistry::build` → `action::check_page_intake` for module pages; `crates/server/src/action.rs::run` | `crates/core/tests/action.rs`: `an_action_names_only_an_intake_command`, `an_action_must_agree_with_the_forms_target`, `page_and_consent_cannot_be_mapped`. `crates/server/tests/binding_action.rs`: `an_action_cannot_name_an_owner_command` (`lead.delete`, `lead.create`, `page.change`, `settings.update`, `appointment.hold`, `shop.catalogue` each refused with `on.command`), `a_stored_action_that_is_not_intake_is_never_run` (a row edited in the database: 404 "closed", nothing written), `an_action_on_a_block_that_cannot_act_is_never_run`, `the_visitor_checks_still_apply_to_a_declared_action` (honeypot, sixth submission 429, consent, 413), `a_disabled_module_closes_a_declared_action`. `crates/server/tests/h0_safety.rs`: `f1_visitor_runs_only_the_reviewed_list` and `module_public_pages_are_reviewed`, unchanged |
| 3 | **Expressions are paths.** Grammar: the whole string is `{{`, a root, then one to four segments each `.` followed by `[a-z][a-z0-9_]{0,39}`, then `}}`; nothing before or after, no spaces, no second `{{`. Roots: `form` (a field the block posts) and `item` (an item of the nearest bound ancestor). In this stage `item` is refused everywhere (`expr.root`: no node repeats children until map stage 5) and paths are read only in `on.submit.input`. No function, filter, index, arithmetic or condition exists. Output is escaped by minijinja's autoescape as today; bound text is data, never a template | `action::ExprPath::parse`; `action::on_errors` | `crates/core/tests/action.rs`: `an_expression_that_is_not_a_path_is_refused` (each of `{{form.name\|upper}}`, `{{form.name()}}`, `{{form.a + 1}}`, `{{ form.name }}`, `{{form.name}}{{form.phone}}`, `x{{form.name}}`, `{{form}}`, `{{form.}}`, `{{form..a}}`, `{{form.a[0]}}`, `{{form.a.b.c.d.e}}`, `{{site.name}}`, `{{form.Name}}` refused, each with its code), `an_item_path_waits_for_repeated_children`. `crates/server/tests/binding_action.rs`: `bound_text_is_escaped`, `a_prop_that_looks_like_a_path_is_shown_as_text`. The map's `a_condition_is_one_comparison` waits for the first condition (none in this stage) |
| 4 | **The assistant proposes, through `page.change` only, and reads nothing new.** `bind` and `on` are set by the `bind` and `on` operations of `page.change` (or inside an `add`), which is `Autonomy::Ask` and reaches the owner as a changeset. The same `Page::check` refuses what a person could not save. The assistant sees the page document (which names a source), never a source's result: no tool renders a page for it, and a changeset's simulation returns the page, not its bound data | `change::apply` → `Page::check`; the changeset path is unchanged | `crates/server/tests/binding_action.rs`: `the_assistant_can_bind_a_block_and_never_sees_the_data` (a scripted model binds `shop_products`; the changeset is proposed, not applied; no request the model received contains a product name), `the_assistant_is_refused_a_personal_source` (`bind.source` in the tool result), `the_assistant_can_set_an_action` (4b). `crates/core/tests/agent_turn.rs`: unchanged tests pass |
| 5 | **Limits.** At most 8 reading blocks per page (`bind.count`, default bindings counted, at save). A bind's `limit` 1 to the source's `max_limit` (`bind.limit`); `max_limit` at most `MAX_ITEMS` = 48 (registration); the kernel truncates to the limit after the read. Each read 2 seconds (`SOURCE_READ_LIMIT`, today's `MODULE_BLOCK_LOAD`); a read that fails or is late skips its block, never a 500. One read-only snapshot per page; identical bindings read once. Template fuel stays 50,000 per render (`crates/server/src/render.rs::FUEL`), and each block is rendered on its own, so 48 items of a shipped template stay far under it | `source::register`, `source::bind_errors`, `source::read`; `public.rs::bound_data` | `crates/core/tests/source.rs`: `a_source_may_not_promise_more_than_48_items`, `limits_are_checked_at_save`. `crates/server/tests/binding_action.rs`: `a_ninth_reading_block_is_refused`, `a_slow_source_is_skipped` (a test source that sleeps 3 s; the page answers 200 without the block), `a_failing_source_skips_only_its_block`, `identical_bindings_read_once` |

What the code lacks for a wider stage, said plainly: a read permission for an anonymous visitor at field level does not exist anywhere in the kernel (Read projection, when built, is for agents and refuses visitors), and a visitor-input channel into a read does not exist. This plan therefore does not generate sources from records, does not let a visitor's input reach a source, and does not make booking a source or an action. Each would need a design of its own.

## The seven points of the brief, settled

1. **What a source is and where it is declared:** a code-declared public read (B1), declared with `ModuleBuilder::source(SourceDecl)` beside `ModuleBuilder::block`, or by the server for the kernel's own `post` records (`site.posts`). `BlockLoader` and `ModuleBlock.load` are deleted: the shop's loader becomes the source `shop.products` and its block declares `reads` (Task 4). The `posts` special case becomes the source `site.posts` and the posts block declares `reads` (Task 5). No second mechanism remains.
2. **Which node types carry `bind` and `on`:** a page block whose Definition declares `reads` (posts, `shop_products`) or `acts` (form) (B4). No section, root, chrome slot or other block. Layout primitives and a recursive renderer are not invented.
3. **The seams with the AI program:** see the next section. Nothing is defined twice, and nothing in this stage waits for AI stages 2 or 3.
4. **The dashboard side:** the page editor gains a data form and an action form built from the schema (`x-sources`, `x-actions`, each catalogue entry's `reads` and `acts`); `diffDoc` emits the two new operations; the changeset card shows them; the dashboard's field messages for the visitor codes come from the one table. `DataContract`, `EntityForm` and the rest of the dashboard's own data and commands are not touched (B12).
5. **One pull request or two:** two, stacked (above).
6. **The one error table:** made one (B11): `crates/server/src/action.rs::FIELD_CODES` over `wording.rs`, used by the form, module pages and booking, and generated into the dashboard. The two server mappers become one function, `action::field_errors`, with booking passing its rename of `answers/<key>` to `q_<i>`.
7. **What waits:** compositions, layout primitives and repeated children (map stage 5), including `item` paths and a bound child; motion and the dashboard's screens on Node (map stage 6), including `ReportPanel` fed by a source and `EntityForm` declaring `on`; the assistant's reads of business data (Read projection, AI stage 3); a press by a non-human (`Commands::submit`, AI stage 2); booking as a source and an action (B6); the automatic menu and module public pages as sources (when chrome and module pages are node documents).

## The seams with the AI program

| Seam | Built today, against what exists | The later switch, and what it changes |
|---|---|---|
| A visitor's press | `Commands::run` with `Actor::visitor(intake_perms)`, as `forms::run_intake` does today. A visitor is a person (anonymous), not a non-human | None. `Commands::submit` (AI stage 2) is the door for non-humans; a visitor's press never goes through it |
| A non-human's press | Not possible in this stage: nothing but a visitor's HTTP post runs an action | When an agent or a run presses an action (a later stage), it calls `Commands::submit`, which turns an `Ask` command into a proposal. The `On` shape does not change |
| The assistant setting `bind` and `on` | Two more operations of `page.change` (`Ask`), simulated in a changeset (AI decision P3, map U4) | When Proposal lands, changesets are listed in the same inbox (P3). Nothing in this stage moves |
| A record's readable fields | Not used. A public source declares the fields a visitor may see, on the source, because they are computed (a product's first photo, its category's slug) and because a visitor is not an agent | Read projection (AI stage 3) adds the agent-readable list (`x-agent` under U14). It is a different permission (an agent of the owner, `<type>:read`, refused for a visitor). If the founder later wants a visitor-readable list on the record too, it is one more keyword (`x-public`) beside `x-agent`, never a second list on the same record |
| A dashboard report fed by a source | Not built (B12) | With Read projection and the dashboard on Node (map stage 6), a `ReportPanel` names a `<type>.find` read as the signed-in person. Public sources are not reused for it |

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` (never refreshed) | every task |
| Stage 2 snapshots | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged`, `every_pack_page_renders_unchanged`, `every_pack_page_translates_to_the_same_paths` | every task |
| Stage 3 snapshots | `crates/server/tests/scale_snapshots.rs` (all), `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice` | every task |
| Bound blocks render the same | `crates/server/tests/binding_snapshots.rs: bound_blocks_render_unchanged` | 1, 4, 5 |
| Forms behave the same | `crates/server/tests/binding_snapshots.rs: form_outcomes_are_unchanged` | 1, 11, 12 |
| Schemas | `crates/core/tests/theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (stage 3's; refreshed on purpose in Tasks 3 and 10, page half only) | 3, 10 |
| Shared operation cases | `crates/core/tests/page_change.rs: every_shared_case_applies`, `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`; `web/dashboard/src/lib/pageOps.test.ts` | 3, 7, 10, 14 |
| Existing form, module page and booking behaviour | `crates/server/tests/forms.rs`, `module_pages.rs`, `booking_flow.rs`, `booking_language.rs`, `pack_targets.rs` (all, unchanged) | 11, 12 |
| Visitor command list | `crates/server/tests/h0_safety.rs: f1_visitor_runs_only_the_reviewed_list`, `module_public_pages_are_reviewed` (unchanged) | every task |
| Public sources | `crates/server/tests/h0_safety.rs: public_sources_are_reviewed` (new) | 6 |
| Chat to changeset | `crates/server/tests/agent_api.rs: chat_roundtrip_returns_reply_and_changeset` (unchanged) | 7, 14 |

## File Structure

| File | Part | Responsibility |
|---|---|---|
| `crates/server/tests/binding_snapshots.rs` (create) | 4a | Snapshots of bound blocks and form outcomes, taken first |
| `crates/server/tests/fixtures/golden/bound_blocks.txt`, `form_outcomes.txt` (create) | 4a | Their goldens |
| `crates/core/src/site/source.rs` (create) | 4a | `SourceDecl`, `SourceQuery`, `SourceRead`, the registry, `check_records`, `Bind`, `BlockRead`, `bind_errors`, `binding_of`, `read`, `sources_schema` |
| `crates/core/src/site/blocks.rs` (modify) | 4a, 4b | `BlockData` on `BlockDef` (`reads` 4a, `acts` 4b); `BlockLoader` and `ModuleBlock.load` removed; the posts and form Definitions declare theirs; `check_module_block` checks a module block reads its own module's source |
| `crates/core/src/site/node.rs`, `page.rs`, `change.rs` (modify) | 4a, 4b | `bind` and `on` allowed on blocks that declare them; `Block.bind`, `Block.on`; `Page::check` calls the checks; `ChangeOp::Bind`, `ChangeOp::On` |
| `crates/core/src/definition.rs` (modify) | 4a, 4b | `Definition.reads`, `Definition.acts`; the keywords `x-sources`, `x-actions` |
| `crates/core/src/module.rs`, `sdk.rs`, `site/mod.rs` (modify) | 4a, 4b | `ModuleBuilder::source`; boot checks; intake registration; exports |
| `crates/core/src/site/action.rs` (create) | 4b | `On`, `Act`, `ExprPath`, `BlockAct`, the intake registry, `on_errors`, `action_of`, `check_page_intake`, `actions_schema` |
| `crates/core/src/agent/turn.rs` (modify) | 4a, 4b | One sentence each |
| `crates/core/tests/source.rs`, `action.rs` (create) | 4a, 4b | The kernel's rules |
| `crates/modules/shop/src/block.rs`, `lib.rs`, `tests/block.rs` (modify) | 4a | The source `shop.products`; the block reads it |
| `crates/server/src/posts_source.rs` (create) | 4a | The source `site.posts` and its registration |
| `crates/server/src/public.rs`, `language.rs`, `app.rs`, `lib.rs` (modify) | 4a | Reading through sources; posts on a connection; registration at boot |
| `crates/server/src/action.rs` (create) | 4b | The visitor path, `FIELD_CODES`, `field_message`, `field_errors` |
| `crates/server/src/forms.rs`, `module_pages.rs`, `booking.rs`, `pack.rs` (modify) | 4b | Onto the one path and the one table |
| `crates/server/tests/binding_action.rs` (create) | 4a, 4b | Security and behaviour tests of both parts |
| `crates/server/tests/field_messages.rs` (create) | 4b | Generates and guards the dashboard's copy |
| `crates/server/tests/h0_safety.rs`, `module_blocks.rs` (modify) | 4a | Reviewed sources; the test module's loader becomes a source |
| `web/dashboard/src/lib/types.ts`, `pageOps.ts`, `widgets/Blocks.svelte`, `ChangesetCard.svelte`, `messages/*` (modify) | 4a, 4b | The data and action forms, the operations, the card, the messages |
| `web/dashboard/src/lib/messages/field-codes.json` (create, generated) | 4b | The dashboard's copy of the one table |
| `KERNEL.md`, `docs/adr/00NN-binding-and-action.md`, `docs/adr/README.md`, `crates/core/tests/architecture.rs` (modify, create) | 4a, 4b | The records and the limits |

---

## Part 4a: Binding (branch `feat/ui-binding`)

### Task 0: Build the base and confirm it is green

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; create `.worktrees/ui-stage4-binding` on a new branch `feat/ui-binding` from `origin/feat/ui-scale-style`; copy `.sid-identity` and `.envrc` from the repo root, run `direnv allow .`, append `ui-stage4-binding<TAB>feat/ui-binding` to `~/.local/share/karbaft-ops/lanes.tsv`.
- [x] **Step 2: Confirm the base.** Run `cargo test -p karb-core --test architecture --test node --test page_change --test definition --test theme_scale && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test language_public --test forms --test module_blocks --test module_pages --test h0_safety`. Expected: all pass without `UPDATE_GOLDEN`. If any does not, stop and report to the founder's session: it is a fault of the base.
- [x] **Step 3: Read what stage 3 merged** and write down, for the pull request, every difference from what this plan names: `Block`'s fields (3b adds `style`), `node::refuse_common`, `node::style_allowed`, `change::check_new` and `apply_tree`'s parameters, `node::style_schema`, the `x-style` keyword, `SchemaForm.svelte`'s `group` widget, the section and block style `<details>` in `widgets/Blocks.svelte`, and the current line numbers of `render_block`, `render_page_in` and `module_block_data` in `crates/server/src/public.rs`.
- [x] **Step 4: Check the AI program's state.** Note whether `Commands::submit`, `Proposals` or Read projection exist on the base (`grep -rn "fn submit\|AGENT_FIELDS\|x-agent" crates/core/src`). Nothing in this plan depends on them; if they exist, say so in the pull request and confirm nothing here defines them again.
- [x] **Step 5: Record the numbers and make room.** (Skipped by the brief: no working room; the limit rises with each commit that adds kernel lines. Base: 29,200 lines, limit 29,205.) Write down `find crates/core/src -name '*.rs' | xargs cat | wc -l` and the limit. Raise `CORE_LINE_BUDGET` by 600 as working room with the comment "Working room for UI primitives stage 4a; Task 8 sets the measured number." Commit: `git commit -am "test(kernel): working room for UI primitives stage 4a (#670)"`.

### Task 1: Freeze what bound blocks and forms do today

No code changes. Snapshots on the unchanged base, so every later task of both parts is judged against them.

**Files:**
- Create: `crates/server/tests/binding_snapshots.rs`, `crates/server/tests/fixtures/golden/bound_blocks.txt`, `crates/server/tests/fixtures/golden/form_outcomes.txt`

**Interfaces:**
- Consumes (copy, do not share): `demo_site`, `get`, `golden`, `sha256_hex` and `admin_cookie` of `crates/server/tests/page_snapshots.rs`; `enable_english` and `translate` of `crates/server/tests/language_public.rs` (they make English ready and publish a page's and a post's translation); the product seeding of `crates/server/tests/module_pages.rs::setup_in` (`shop_category.create`, `shop_product.create` as the owner); `form` and `submit_from` of `crates/server/tests/forms.rs` (form encoding and a POST with a client address).

The file starts with `#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]`.

- [x] **Step 1: Write `bound_blocks_render_unchanged`.**

```rust
/// One site with: six posts (five published with distinct `published_at`, one of them titled
/// `<b>&"</b>`, one published with no date, one unpublished), two of them translated to English;
/// shop categories `phones` (published) and `hidden` (unpublished); eight products: five in
/// phones (one unpublished, one out of stock, one priced 0, one named `<i>x</i>`), two in
/// hidden, one more in phones created last. English enabled.
/// Page `data-blocks` (published), one block per section:
///   posts list (no count), posts cards count 1, posts list count 12, posts list count 3 again
///   (a duplicate of the first), shop_products grid (no props), shop_products strip
///   {category: "phones", limit: 2}, shop_products grid {category: ""}, shop_products grid
///   {category: "nope"}, and a text block last.
/// Its English translation published (titles only).
/// Lines "<address> <status> <sha256 of body>" for: /data-blocks, /en/data-blocks;
/// then shop switched off (modules.set_enabled) and /data-blocks again.
/// golden("bound_blocks.txt", ..)
#[tokio::test]
async fn bound_blocks_render_unchanged();
```

- [x] **Step 2: Write `form_outcomes_are_unchanged`.** The intake limiter allows 5 posts per address per 10 minutes, so each group runs on a fresh site (`demo_site` again) and posts at most four times.

```rust
/// Page `contact` with a default form (target lead) and a compact form (target lead);
/// its English translation published. Groups, each on a fresh site, each line
/// "<group> <step> <status> <location or -> <sha256 of body>":
///  a. GET /contact; POST default valid; POST default with phone "12"; POST default with empty name.
///  b. POST compact without consent; POST compact with consent; POST default with website="x" (honeypot);
///     POST to /f/contact/nope (unknown block).
///  c. The same three error posts as a and b, with lang=en (from /en/contact).
///  d. Six valid posts; only the sixth is recorded (429).
///  e. Product page: GET /products/<slug>; POST valid request; POST with phone "12"
///     (as module_pages.rs `a_request_from_the_product_page_creates_a_shop_request` does).
///  f. POST default with target "shop_request" on a form block (closed when the form
///     names a record the block cannot send to: record what it does today).
/// golden("form_outcomes.txt", ..)
#[tokio::test]
async fn form_outcomes_are_unchanged();
```

- [x] **Step 3: Generate on the unchanged base, twice.** `UPDATE_GOLDEN=1 cargo test -p karb-server --test binding_snapshots`, then the same without `UPDATE_GOLDEN`. Expected: the second run passes. A body that differs between runs (a date or a row id) is listed in an `UNSTABLE` constant with its reason, as `page_snapshots.rs` does, and named in the pull request. Open `bound_blocks.txt`: the three addresses must have three different hashes (two equal hashes mean the setup did not reach the page).
- [x] **Step 4: Commit (the snapshots alone)**

```bash
git add crates/server/tests && git commit -m "test(site): snapshots of bound blocks and of every form outcome, taken before Binding and Action (#670)"
```

### Task 2: Sources in the kernel

**Files:**
- Create: `crates/core/src/site/source.rs`, `crates/core/tests/source.rs`
- Modify: `crates/core/src/site/mod.rs` (`pub mod source;`)

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/source.rs
//! Sources: the named public reads a page block may show (map primitive 5).
//! Every source is public by declaration and declared in code; a binding names
//! one. The kernel keeps only the declared fields and never returns more than
//! the limit, whatever the source's read returns.

/// What a read gets: the filters of the binding (only declared names; literals),
/// the limit (already clamped to 1..=max_limit) and the page's language.
#[derive(Debug, Clone)]
pub struct SourceQuery { pub filters: BTreeMap<String, Value>, pub limit: u32, pub lang: Lang }
/// Returns a JSON array of objects (records).
pub type SourceRead = for<'a> fn(&'a mut Read, &'a SourceQuery) -> PageFuture<'a>;

pub struct SourceDecl {
    /// `<owner>.<name>`, `[a-z0-9_.]`, e.g. `shop.products`, `site.posts`.
    pub name: &'static str,
    /// The entity type it reads; must exist, have no retention rule and not be an intake record.
    pub record: &'static str,
    /// Persian label for the editor.
    pub label: &'static str,
    /// The name the items take: `block.data.<key>` and the template name `<key>`.
    pub key: &'static str,
    /// The only fields an item keeps.
    pub fields: &'static [&'static str],
    /// The names `where` may use (equality).
    pub filters: &'static [&'static str],
    /// 1..=MAX_ITEMS.
    pub max_limit: u32,
    pub read: SourceRead,
}

pub const MAX_ITEMS: u32 = 48;
pub const MAX_BOUND: usize = 8;
/// Names a block's template context already uses; a key may not be one.
pub const TAKEN_KEYS: [&str; 7] = ["block", "page", "site", "booking", "sent", "errors", "values"];

/// Adds a checked source for `owner` (a module id, or "site" for the kernel's records).
/// The same declaration again is a no-op; the same name declared differently is refused.
/// Refused: a name not starting `<owner>.`, a key in TAKEN_KEYS or not an identifier,
/// no fields, max_limit 0 or over MAX_ITEMS.
pub fn register(owner: &str, d: SourceDecl) -> anyhow::Result<()>;
/// Takes every source of `owner` out (the registry offers install and remove).
pub fn remove(owner: &str);
/// The source, with its owner.
pub fn source(name: &str) -> Option<(String, &'static SourceDecl)>;
/// `{name, label, filters, max_limit}` of every source, by name: the editor's `x-sources`.
pub fn sources_json() -> Vec<Value>;
/// Boot: every source owned by one of `owners` names a record in `defs` that has no
/// retention rule and is not an intake record. The error names the source and the record.
pub(crate) fn check_records(owners: &[&str], defs: &[&EntityDef]) -> anyhow::Result<()>;

/// A binding: what a block reads. Stored as JSON on the block, parsed here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    pub from: String,
    #[serde(default, rename = "where", skip_serializing_if = "BTreeMap::is_empty")]
    pub where_: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// How a block's props make its binding when the node has none (decision B2).
#[derive(Debug, Clone, Copy)]
pub struct BlockRead {
    pub source: &'static str,
    /// The prop that holds the limit, if any; else `default_limit`.
    pub limit_prop: Option<&'static str>,
    pub default_limit: u32,
    /// (filter, prop): the filter takes the prop's value; absent, null or "" adds no filter.
    pub where_props: &'static [(&'static str, &'static str)],
}

/// Errors of a stored block's `bind` (pointers under the block, e.g. "/bind/where/colour"):
/// `bind.shape`, `bind.source` (unknown, or not the source the block's Definition reads),
/// `bind.where` (a name the source does not filter on, or a value that is not a string of at
/// most 100 characters without "{{", a number or a boolean), `bind.limit` (0 or over max_limit).
pub fn bind_errors(block: &Value, reads: &BlockRead) -> Vec<(String, String)>;
/// The binding a block reads with: its own `bind` when it parses and passes `bind_errors`,
/// else the Definition's default from props; `None` when the Definition reads nothing or an
/// own `bind` is invalid (the renderer then skips the block).
pub fn binding_of(block: &Block, reads: Option<&BlockRead>) -> Option<Bind>;
/// Runs the binding: the source's read with the clamped limit and the declared filters,
/// then every item reduced to the declared fields (a non-object item is dropped) and the
/// list cut to the limit. Returns `{ <key>: [items] }`. An unknown source is `NotFound`.
pub async fn read(r: &mut Read, bind: &Bind, lang: Lang) -> Result<Value, PageError>;
```

The registry is a process-wide `RwLock<Vec<..>>` beside `MODULE_BLOCKS` and follows its rules (append on boot, idempotent by signature, leaked `&'static` declarations), with `remove` added.

- [x] **Step 1: Write the failing tests** in `crates/core/tests/source.rs`. Test sources are declared in the file (a read that returns fixed JSON, ignoring the connection); the tests that boot copy the `boot` and `module` helpers of `crates/core/tests/module_blocks.rs` (`ModuleRegistry::build` on `db::open` of a temporary directory) and declare their test entities and modules in the file; a read runs on `karb_core::sdk::Read::begin(&pool)` of that database. Core tests do not use `testkit`.

```rust
#[test] fn a_source_is_registered_once_and_refused_when_declared_differently() {}
#[test] fn a_source_name_must_start_with_its_owner() { /* "other.x" by owner "t1" refused */ }
#[test] fn a_source_may_not_promise_more_than_48_items() { /* max_limit 49 refused; 0 refused */ }
#[test] fn a_key_the_block_context_uses_is_refused() { /* key "page", "site" refused; "posts" ok */ }
#[tokio::test] async fn a_source_over_personal_records_does_not_boot() {
    // a module with an entity that has RETENTION_DAYS and a source over it: boot error names both
}
#[tokio::test] async fn a_source_over_an_intake_record_does_not_boot() {}
#[tokio::test] async fn a_source_over_an_unknown_record_does_not_boot() {}
#[tokio::test] async fn the_read_keeps_only_declared_fields() {
    // the read returns [{"a":1,"secret":"x"}, 3]; fields ["a"] -> {"k": [{"a":1}]}
}
#[tokio::test] async fn the_read_never_returns_more_than_the_limit() {
    // the read ignores the limit and returns 10 items; bind limit 2 -> 2 items; limit 99 -> max_limit items
}
#[tokio::test] async fn only_declared_filters_reach_the_read() {
    // a read that echoes its query: bind where {"category": "a"} reaches it; an undeclared name never does
}
#[test] fn binding_of_uses_the_props_when_the_node_has_none() {
    // BlockRead {limit_prop: "count", default_limit: 3, where_props: [("category","category")]}:
    // props {"count": 5, "category": ""} -> Bind {limit: 5, where: {}}; props {} -> limit 3
}
#[test] fn an_invalid_own_bind_reads_nothing() { /* bind {"from": "x"} on a block that reads y -> None */ }
#[test] fn bind_errors_name_the_field() {
    // {"from": 3} -> bind.shape; {"from": "nope"} -> bind.source; where {"colour": "x"} -> bind.where;
    // where {"category": "{{form.x}}"} -> bind.where; where {"category": [1]} -> bind.where; limit 0 and 25 -> bind.limit
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test source`. Expected: does not compile, `karb_core::site::source` not found.
- [x] **Step 3: Implement** `source.rs` (no caller yet besides the tests; `check_records` is called from `ModuleRegistry::build` in Task 4, so the boot tests stay failing until then: mark them `#[ignore = "boots from Task 4"]` and remove the mark in Task 4).
- [x] **Step 4: Run them and see them pass.** `cargo test -p karb-core --test source`. Expected: all pass except the three ignored.
- [x] **Step 5: Commit**

```bash
git add crates/core && git commit -m "feat(site): sources, the named public reads a block may show, with projection and limits (#670)"
```

### Task 3: `bind` on a block, checked; the operation; the Definition says what it reads

**Files:**
- Modify: `crates/core/src/site/blocks.rs` (`BlockData`, `BlockDef.data`; the 19 built-in literals take `data: BlockData::NONE`, posts takes `reads`), `crates/core/src/site/page.rs` (`Block.bind`; `Page::check` calls `source::bind_errors` and counts reading blocks; the catalogue gains `x-sources`), `crates/core/src/site/node.rs` (`Node.bind` stays `Option<Value>`; `refuse_common` allows it on a block whose Definition reads; `to_node`/`from_node` carry it), `crates/core/src/site/change.rs` (`ChangeOp::Bind`, `KINDS`, `check_new`), `crates/core/src/definition.rs` (`Definition.reads`; keyword `x-sources`), `crates/core/tests/fixtures/page_ops.json` (kinds and three cases), the `BlockDef {` literals in `crates/core/tests/definition.rs`, `crates/core/tests/module_blocks.rs`, `crates/server/tests/module_blocks.rs`, `crates/modules/shop/src/block.rs` (`data: BlockData::NONE` for now; Task 4 sets the shop's), `crates/core/tests/fixtures/schemas.json` (refreshed in Step 4)
- Test: `crates/core/tests/node.rs`, `page_change.rs`, `definition.rs`, `source.rs`

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/blocks.rs
/// What a block reads and (4b) runs, beside its props.
#[derive(Debug, Clone, Copy)]
pub struct BlockData { pub reads: Option<BlockRead> }   // 4b adds `acts: Option<BlockAct>`
impl BlockData { pub const NONE: BlockData = BlockData { reads: None }; }
// BlockDef gains: pub data: BlockData,
// posts: data: BlockData { reads: Some(BlockRead { source: "site.posts", limit_prop: Some("count"), default_limit: 3, where_props: &[] }) }

// crates/core/src/site/page.rs, Block gains:
/// What the block reads instead of its Definition's default (map stage 4). Stored as
/// given; checked by `Page::check`; absent on every page saved before this stage.
#[serde(default, skip_serializing_if = "Option::is_none")]
pub bind: Option<Value>,

// crates/core/src/site/change.rs
ChangeOp::Bind { id: String, #[serde(default)] bind: Option<Value> }   // replaces; null clears
pub const KINDS: [&str; 7] = ["add", "remove", "move", "set", "style", "variant", "bind"];

// crates/core/src/definition.rs, Definition gains:
/// `{source, limit_prop, default_limit, where_props}` of a block that reads; skipped when None.
#[serde(skip_serializing_if = "Option::is_none")]
pub reads: Option<Value>,
```

`Page::check` adds, per block whose Definition has `reads`: `bind_errors` under `/doc/sections/{i}/blocks/{j}`; and once per page `("/doc", "bind.count")` when more than `MAX_BOUND` blocks read (a block reads when its Definition has `reads`, whether or not it carries `bind`). A block whose Definition does not read and that carries `bind` gets `("{at}/bind", "node.bind")`. `refuse_common` and `check_new` refuse `bind` with `node.bind` on a section, the root, and a block whose Definition has no `reads`; they no longer refuse it on a block that reads (its content is `Page::check`'s). `ChangeOp::Bind` on a node that may not bind is `node.bind` at `/ops/{n}/bind`. `x-sources` enters `VOCABULARY` as `"x-sources", Field, Array, "the public sources a block may read (added by the kernel)"`, and `catalogue()` in `page.rs` adds `("x-sources", Value::Array(source::sources_json()))`, so `refresh_catalogue` carries it too.

Edits of earlier tests, each because this stage changes the rule it pinned:
- `crates/core/tests/node.rs: from_node_refuses_what_todays_shape_cannot_hold`: the `bind` on a section (children[1]) stays `node.bind`; add a `bind` on a posts block, which `from_node` now accepts.
- `crates/core/tests/page_change.rs: the_errors_name_the_op`: the `add` of a text node with `bind` stays `node.bind` (a text block does not read).
- `crates/core/tests/page_change.rs: every_shared_case_applies`: at its start, register a stand-in `site.posts` (owner `site`, record `post`, the fields and limits of Task 5's declaration, a read that returns `[]`) with `source::register`, so the end check knows the source; the server registers the real one.

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/node.rs
#[test] fn a_bind_round_trips_through_the_tree() {
    // a posts block with bind {"from": "site.posts", "limit": 5}: to_node puts it on the node; from_node gives the same PageDoc
}
#[test] fn a_block_without_bind_is_stored_as_before() {
    // every pack page: serde_json::to_value(PageDoc::from_node(&doc.to_node())) has no "bind" key anywhere
}
// crates/core/tests/source.rs
#[test] fn limits_are_checked_at_save() {
    // Page::check: a posts block with bind limit 13 -> ("/doc/sections/0/blocks/0/bind/limit", "bind.limit");
    // nine posts blocks (no bind) -> ("/doc", "bind.count"); eight -> none
}
#[test] fn a_block_that_does_not_read_cannot_bind() { /* text block with bind -> node.bind */ }
// crates/core/tests/page_change.rs
#[test] fn bind_ops_set_and_clear() {
    // Bind {id: posts block, bind: {"from": "site.posts", "limit": 2}} then {bind: null}: stored block has bind, then none
}
// crates/core/tests/definition.rs
#[test] fn the_catalogue_says_what_a_block_reads() {
    // the page schema's x-blocks entry for posts has reads.source "site.posts"; hero has no "reads" key;
    // the doc field has "x-sources"; check_schema(page schema) == []
}
```

Add to `crates/core/tests/fixtures/page_ops.json`: `"bind"` at the end of `kinds`, and three cases: "bind a posts block" (`[{op: "bind", id: "news", bind: {from: "site.posts", limit: 2}}]`), "clear a binding" (`bind: null`), "add a bound block" (an `add` whose node carries `bind`).

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test node --test page_change --test definition --test source`. Expected: does not compile (`BlockData` not found).
- [x] **Step 3: Implement.** Add `data: BlockData::NONE` to every `BlockDef {` literal the compiler names.
- [x] **Step 4: Refresh `schemas.json` on purpose.** `cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged` fails; regenerate with `UPDATE_GOLDEN=1` for that test only and read the diff: only the `Block` definition's `bind`, `ChangeOp`'s `bind` variant if it is in the page schema, the posts entry's `reads` and the `x-sources` keyword, all in the `page` half; the `theme` half must not move. Commit it in this task.
- [x] **Step 5: Run them and see them pass.** `cargo test -p karb-core --test node --test page_change --test definition --test source --test site --test site_edit --test changeset --test translatable --test theme_scale --test module_blocks && cargo test -p karb-server --test page_snapshots --test language_public --test binding_snapshots --test demo_packs --test kernel_invariants`. Expected: all pass; every golden unchanged.
- [x] **Step 6: Commit**

```bash
git add crates && git commit -m "feat(site): a block that reads may carry a binding, checked at save; the catalogue says what each block reads (#670)"
```

### Task 4: Modules declare sources; `BlockLoader` goes; the shop moves

**Files:**
- Modify: `crates/core/src/module.rs` (`ModuleBuilder.sources`, `ModuleBuilder::source`; in `build`: register each module's sources after its blocks, then call `source::check_records` with this build's module ids once every entity is collected), `crates/core/src/site/blocks.rs` (`BlockLoader`, `ModuleBlock.load`, `ModuleEntry.load` deleted; `module_block` returns `(&'static BlockDef, String)`; `check_module_block` refuses a module block whose `data.reads.source` is not declared by the same module), `crates/core/src/sdk.rs` (export `SourceDecl`, `SourceQuery`, `SourceRead`, `BlockData`, `BlockRead`; drop `BlockLoader`), `crates/core/src/site/mod.rs` (exports), `crates/modules/shop/src/block.rs` (`products_source`, the block declares `reads`), `crates/modules/shop/src/lib.rs` (`m.source(products_source())`; export `products_source`), `crates/modules/shop/tests/block.rs`, `crates/core/tests/module_blocks.rs`, `crates/core/tests/definition.rs` (the `load: None` lines go), `crates/core/tests/source.rs` (remove the `#[ignore]`s)
- Test: `crates/core/tests/source.rs`, `crates/core/tests/module_blocks.rs`, `crates/modules/shop/tests/block.rs`

**Interfaces:**
- Produces:

```rust
// crates/core/src/module.rs
impl ModuleBuilder {
    /// A public read a page block may show; checked at boot (name `<module id>.`, record not personal).
    pub fn source(&mut self, s: crate::site::source::SourceDecl);
}

// crates/modules/shop/src/block.rs
/// `shop.products`: published products of published categories, newest first, optionally of
/// one category (filter `category`, a slug); an unknown category is `NotFound` (the block is skipped,
/// as before). The read is `load_catalogue`'s; its products are the items.
pub fn products_source() -> SourceDecl;   // record "shop_product", key "products", label "کالاهای فروشگاه",
    // fields ["slug","name","code","price_rial","in_stock","photo","category"], filters ["category"], max_limit 24
// products_section(): def.data = BlockData { reads: Some(BlockRead { source: "shop.products",
//     limit_prop: Some("limit"), default_limit: 6, where_props: &[("category", "category")] }) }
```

The `limit` prop is clamped by the kernel to 1..=24 as the loader clamped it; a `category` of `""` adds no filter as the loader's `filter(|c| !c.is_empty())` did. The read returns `data["products"]` of `load_catalogue` as the array.

Edits of the shop's tests, each because the loader they called is gone (keep every assertion's meaning):
- `lists_the_published_products_of_the_chosen_category`: call `karb_core::site::source::read` with `Bind { from: "shop.products", where: {"category": "cases"}, .. }`, `{}` and `limit: 1`; `slugs` reads `["products"]` as before.
- `an_unknown_category_or_bad_props_show_nothing`: the unknown category stays `NotFound`; "bad props" becomes `bind_errors` on `{"limit": "many"}` giving `bind.shape` (props are no longer read by the source).
- `the_section_is_declared_and_checked_at_boot`: the extra-props case becomes "an undeclared filter never reaches the read" (`where {"colour": "red"}` is `bind.where` at save and is dropped by `read`).

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/module_blocks.rs
#[tokio::test] async fn a_module_block_must_read_its_own_modules_source() {
    // module "mb1" block reads "mb2.x" -> boot error naming mb1, the block and the source
}
#[tokio::test] async fn a_source_is_removed_with_its_owner() { /* source::remove("t1"); source("t1.x") is None */ }
// crates/modules/shop/tests/block.rs
#[tokio::test] async fn the_source_is_declared_and_public_fields_only() {
    // after boot: source("shop.products") has record "shop_product" and the seven fields;
    // a read's items have exactly those keys
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test module_blocks --test source && cargo test -p karb-module-shop --test block`. Expected: does not compile (`ModuleBuilder::source` not found).
- [x] **Step 3: Implement.** The server's `module_block_data` still calls the removed loader: in this task change it only enough to compile, by reading module blocks through `source::binding_of` and `source::read` (Task 5 finishes the renderer); its output must stay the same.
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-core --test module_blocks --test source --test definition --test sdk_boundary && cargo test -p karb-module-shop && cargo test -p karb-server --test binding_snapshots --test module_pages --test page_snapshots --test page_catalogue`. Expected: all pass; `bound_blocks.txt` unchanged. (`crates/server/tests/module_blocks.rs` still uses the loader: it is moved in Task 5 and may fail to compile until then; run it in Task 5.)
- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(module): modules declare public sources; the shop's product grid reads one; BlockLoader goes (#670)"
```

### Task 5: The renderer reads through sources; the posts special case goes

**Files:**
- Create: `crates/server/src/posts_source.rs`
- Modify: `crates/server/src/lib.rs` (`mod posts_source;`), `crates/server/src/app.rs` (`build_app_with`: `karb_core::site::source::register("site", posts_source::decl())?` before `ModuleRegistry::build`), `crates/server/src/public.rs` (`published_posts_on`, `bound_data` replaces `module_block_data` and the posts load; `render_block` loses its `posts` parameter and the `if block.type_ == "posts"`; `render_page_in` loses `wants_posts`), `crates/server/src/language.rs` (`translated_posts_on(conn, lang)`; `translated_posts` calls it), `crates/server/tests/module_blocks.rs` (its test module declares a source instead of a loader)
- Test: `crates/server/tests/binding_action.rs` (create), `crates/server/tests/module_blocks.rs`

**Interfaces:**
- Produces:

```rust
// crates/server/src/posts_source.rs
/// `site.posts`: published posts, newest first; in a second language, only posts with a
/// published translation, translated (as `/en/blog` lists them). Owner "site", record "post",
/// key "posts", fields ["slug","title","body","published_at"], no filters, max_limit 12.
pub(crate) fn decl() -> SourceDecl;

// crates/server/src/public.rs
/// Each module page is still served by module_pages.rs. For a page: every block whose
/// Definition reads, with its binding (`source::binding_of`), read on one read-only snapshot,
/// identical bindings once, each within SOURCE_READ_LIMIT (2 s), a block whose source's owner
/// module is off left out. By block id: the `{key: items}` value, or `none` for a module
/// block that reads nothing (as today). A block absent from the map is skipped by render_block
/// when its Definition reads or it is a module block, as module blocks were.
async fn bound_data(state: &AppState, page: &Page, lang: Lang) -> BTreeMap<String, serde_json::Value>;
const SOURCE_READ_LIMIT: std::time::Duration;   // renamed from MODULE_BLOCK_LOAD, same value
```

`render_block`'s context: `block.data` is the bound value (as today for module blocks); for a block whose Definition reads, the source's key is also set as a top-level name (`posts` for `site.posts`), as decision B3 says; `booking` is unchanged. `posts.html` and the storefront's copy are not edited.

The posts read moves from the main pool to the read-only snapshot (`state.read_pool`, the same database file, read-only), and from "load every post, the template takes `count`" to "load `count` posts, the template takes `count`": the bytes are the same, and `bound_blocks.txt` proves it.

What changes on an error path only, said in the pull request: today a posts read that fails (a database error) renders "no posts yet"; now the block is skipped, as a module block always was.

- [x] **Step 1: Write the failing tests** in `crates/server/tests/binding_action.rs` (setup as `binding_snapshots.rs`; gate the file like it)

```rust
#[tokio::test] async fn render_names_no_block_type_but_booking() {
    // the text of crates/server/src/public.rs (include_str! from CARGO_MANIFEST_DIR) contains no
    // "\"posts\"" and no "\"shop_products\""; "\"booking\"" appears in render_page_in only
}
#[tokio::test] async fn identical_bindings_read_once() {
    // a test module's source counts its reads (a static AtomicUsize); two blocks with the same
    // binding on one page -> one read per GET
}
#[tokio::test] async fn a_failing_source_skips_only_its_block() {}
#[tokio::test] async fn a_slow_source_is_skipped() {
    // a source that sleeps 3 s: the page answers 200 within 3 s and lacks the block
}
#[tokio::test] async fn a_disabled_module_reads_nothing() { /* shop off: no product, no read */ }
#[tokio::test] async fn an_own_bind_replaces_the_props() {
    // shop_products with props {limit: 6} and bind {from: "shop.products", limit: 2}: two products
}
#[tokio::test] async fn bound_text_is_escaped() { /* a product named <i>x</i> renders &lt;i&gt; */ }
#[tokio::test] async fn a_prop_that_looks_like_a_path_is_shown_as_text() {
    // a text block whose markdown is "{{item.name}}" renders the braces as text
}
```

Move `crates/server/tests/module_blocks.rs`'s module onto a source: `answer` becomes a `SourceRead` returning `[{"n": 42}]` (source `mbs.answer`, record: a small entity the test module declares, key `items`, fields `["n"]`, max_limit 1), `broken` returns `Err(PageError::Failed(..))`; the block declares `reads` with `default_limit: 1`; the template reads `{{ block.data.items[0].n }}`. Every assertion stays.

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test binding_action --test module_blocks`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-server --test binding_action --test module_blocks --test binding_snapshots --test page_snapshots --test scale_snapshots --test language_public --test public_site --test public --test auto_menu --test module_pages --test booking_flow`. Expected: all pass; every golden unchanged.
- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(site): blocks read through sources; the posts list is the source site.posts (#670)"
```

### Task 6: The read-safety tests and the reviewed list

**Files:**
- Modify: `crates/server/tests/h0_safety.rs` (`REVIEWED_PUBLIC_SOURCES`, `public_sources_are_reviewed`), `crates/server/tests/binding_action.rs`

**Interfaces:**
- Consumes: `karb_core::site::source::{source, sources_json}`, `state.modules.entity(type)` (`EntityDef.retention_days`, `is_intake()`).

```rust
// crates/server/tests/h0_safety.rs
/// Public sources a page block may read, as `(owner, name, record, fields)`. Each entry was
/// reviewed: its read returns only published rows of a record that holds no personal data, and
/// only these fields reach a visitor. A new source fails `public_sources_are_reviewed` until it
/// is added here with a reason.
const REVIEWED_PUBLIC_SOURCES: &[(&str, &str, &str, &[&str], bool)] = &[
    // Published posts; the same text /blog shows.
    ("site", "site.posts", "post", &["slug", "title", "body", "published_at"], true),
    // Published products of published categories; the same fields /products shows.
    ("shop", "shop.products", "shop_product",
     &["slug", "name", "code", "price_rial", "in_stock", "photo", "category"], cfg!(feature = "shop")),
];
#[tokio::test] async fn public_sources_are_reviewed() { /* sources_json() names and fields == the list */ }
```

```rust
// crates/server/tests/binding_action.rs
#[tokio::test] async fn a_page_cannot_bind_to_personal_data() {
    // as the owner (every permission), a posts block with bind.from each of "lead.find", "lead",
    // "crm_contact.find", "appointment.find", "shop_request.find", "end_user.find", "leads.list":
    // POST /v1/entities/page -> 422 with bind.source; the same through page.change -> bind.source
}
#[tokio::test] async fn no_public_source_reads_personal_records() {
    // for every registered source: its record exists, retention_days is None, is_intake() is false
}
#[tokio::test] async fn a_bind_written_around_the_check_reads_nothing() {
    // a page row edited in the database: a text block with bind {"from": "shop.products"} and a posts
    // block with bind {"from": "lead.find"}: GET renders no product and no lead, and the posts block is skipped
}
#[tokio::test] async fn a_ninth_reading_block_is_refused() {}
```

- [x] **Step 1: Write them; run them.** `cargo test -p karb-server --test h0_safety --test binding_action`. Expected: all pass (the rules exist since Tasks 2 to 5; a failure is a hole to close in the kernel, not in the test).
- [x] **Step 2: Commit**

```bash
git add crates/server/tests && git commit -m "test(site): a page can bind only to reviewed public sources, never to personal data (#670)"
```

### Task 7: The assistant and the dashboard set a binding

**Files:**
- Modify: `crates/core/src/agent/turn.rs` (`INSTRUCTIONS`: one sentence), `web/dashboard/src/lib/types.ts` (`BlockDef.reads?`, `FieldSchema['x-sources']?`, `PageBlock.bind?`), `web/dashboard/src/lib/pageOps.ts` (`PageBlock.bind?`, `PageNode.bind?`, `PageOp` `bind`, `KINDS`, `diffDoc`), `web/dashboard/src/lib/widgets/Blocks.svelte` (the data form), `web/dashboard/src/lib/ChangesetCard.svelte` (a binding change shows), `web/dashboard/src/lib/messages/ui.ts` and `messages/en/ui.ts` (labels), `web/dashboard/src/lib/messages/index.ts` and `messages/en/index.ts` (`FIELDS`: `bind.shape`, `bind.source`, `bind.where`, `bind.limit`, `bind.count`, `node.bind`), `web/dashboard/e2e/content.spec.ts`
- Test: `crates/server/tests/binding_action.rs`, `web/dashboard/src/lib/pageOps.test.ts`, `widgets/Blocks.test.ts`, `ChangesetCard.test.ts`

The sentence: "A block that reads data (the latest posts, the shop's products) may carry bind {from, where, limit}: from is the source its catalogue entry names, where filters on the names the source lists, limit is at most the source's maximum; you never see what a binding reads."

What each dashboard part does:
- **Data form.** Under a block whose catalogue entry has `reads`, a closed `<details>` «داده‌ها» holding a bare `SchemaForm` over a schema built from `x-sources` for that source: `where` as a group of text fields, one per filter; `limit` as a number from 1 to `max_limit`. `from` is not shown (it is the entry's source). It binds to a local copy and writes `block.bind` only when a value is set, deleting `bind` when every value is cleared, as 3b's style forms do; opening and closing changes nothing.
- **The diff.** `diffDoc` emits `{op: 'bind', id, bind}` when a block's `bind` differs (JSON compare), `bind: null` when it is removed.
- **The card.** `diff()` in `ChangesetCard.svelte` treats `bind` as one more row (label «داده‌ها», the JSON before and after), so an owner sees a binding before approving it.
- **Messages.** Persian and English for the six codes, for example `bind.source`: «این منبع داده برای این بلوک وجود ندارد.» / "This data source does not exist for this block."

- [x] **Step 1: Write the failing tests**

```rust
// crates/server/tests/binding_action.rs
#[tokio::test] async fn the_assistant_can_bind_a_block_and_never_sees_the_data() {
    // setup as agent_api.rs `setup`, with karb_modules::all() and a FakeAi; a page with shop_products;
    // script: page__change {page_id, version, ops: [{op: "bind", id: "grid", bind: {from: "shop.products", limit: 2}}]}, then text.
    // One changeset, status "proposed"; the stored page is unchanged; no request in FakeAi.seen contains a product's name
}
#[tokio::test] async fn the_assistant_is_refused_a_personal_source() {
    // the same with from "lead.find": the tool result the model receives names bind.source; no changeset
}
```

```ts
// pageOps.test.ts: the three new shared cases pass with 'emits exactly the operations of every shared case'
// widgets/Blocks.test.ts
it('a reading block has a closed data form that writes bind', ...)
it('opening and closing the data form changes nothing', ...)
// ChangesetCard.test.ts
it('a binding change is shown on the card', ...)
// e2e/content.spec.ts
test('page editor: a binding is sent as a bind operation', async ({ page }) => { /* body.ops == [{op:'bind', id, bind:{limit: 2}}] */ });
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test binding_action the_assistant && pnpm -C web/dashboard test -- pageOps Blocks ChangesetCard`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass.** `cargo test -p karb-core --test agent_turn --test page_change && cargo test -p karb-server --test binding_action --test agent_api && pnpm -C web/dashboard test && pnpm -C web/dashboard check && pnpm -C web/dashboard lint:styles`. Expected: all pass.
- [ ] **Step 5: Screenshots.** (Not run on the build machine, which had no disk left for a Docker run: left to CI's `dashboard-e2e` job on the pull request. Since conversation-first editing (#654) the page-editor baselines show the conversation, not the form, so no baseline is expected to move; the new e2e test `page editor: a binding is sent as a bind operation` runs there for the first time.) Page-editor baselines whose fixture page holds a posts or `shop_products` block gain a closed row; regenerate them with `pnpm -C web/dashboard e2e:update` under the Docker lock of the brief's rules, open every changed image, check that the only difference is the closed row, and list them in the pull request. No `site-e2e` baseline may change.
- [x] **Step 6: Commit**

```bash
git add crates web/dashboard && git commit -m "feat(dashboard): the owner and the assistant set a block's binding; the card shows it (#670)"
```

### Task 8: Records and the line limit of 4a; the draft pull request

**Files:**
- Create: `docs/adr/00NN-binding-and-action.md` (check the next free number first: `ls docs/adr` here and on `origin/dev`, and `git ls-tree -r --name-only` on every remote branch for `docs/adr/003*`; 0032 to 0035 were taken or planned by 2026-12-21)
- Modify: `docs/adr/README.md`, `KERNEL.md`, `crates/core/tests/architecture.rs`

- [x] **Step 1: Set the limit to what 4a added.** Count `find crates/core/src -name '*.rs' | xargs cat | wc -l` on this branch and on `origin/feat/ui-scale-style`. Set `CORE_LINE_BUDGET` to the base's limit + (this branch's count − the base's count). Comment: "Raised to N by Binding, public sources a page block reads (UI primitives stage 4a, `core-change`, #670): about M lines (A before, B after)."
- [x] **Step 2: Write the ADR.** Decision: a page block reads business data only through a named public source declared in code (module or server), over a record without personal data, with declared fields, filters and a maximum; the kernel projects and limits every read; a block's Definition gives its default binding from its props; `bind` on a node replaces it; no visitor value reaches a source; booking stays a leaf. Consequences: `BlockLoader` is gone (SDK change); the posts list reads on the read-only snapshot; a failed posts read now skips the block; 4b adds actions.
- [x] **Step 3: Ledger.** `KERNEL.md` under Proposed: "Binding: public sources a page block reads" ([ADR 00NN], #670), consumers "the posts block (`site.posts`); the shop's `shop_products` (`shop.products`)", review by 2027-02-18.
- [x] **Step 4: Run the kernel's own checks.** `cargo test -p karb-core --test architecture --test sdk_boundary --test source --test node --test page_change --test definition --test module_blocks`. Expected: all pass.
- [ ] **Step 5: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs
git commit -m "docs: ADR for Binding, ledger row; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-binding
gh pr create --draft --base feat/ui-scale-style --head feat/ui-binding --title "feat(site): Binding, public sources a page block reads (UI primitives stage 4a) (#670)" --body-file <file under .claude-drafts/>
```

The body follows `.github/pull_request_template.md`: what and why, `Part of #670`, the box (engine), how it was checked (each test binary and its result, both line counts, any `UNSTABLE` line of Task 1, the screenshots of Task 7 and that each was opened), the differences from this plan found in Task 0, the error-path change of Task 5, the SDK change, that it stacks on stage 3b, and that it waits for the `core-change` label and the order of U12. Report the number with a description in parentheses.

---

## Part 4b: Action (branch `feat/ui-binding-action`, from `feat/ui-binding`)

### Task 9: The worktree and room

Create the worktree `.worktrees/ui-stage4-action` on a new branch `feat/ui-binding-action` from `origin/feat/ui-binding` (copy `.sid-identity` and `.envrc`, `direnv allow .`, add the lane to `~/.local/share/karbaft-ops/lanes.tsv`). Raise `CORE_LINE_BUDGET` by 500 as working room ("Task 15 sets the measured number") and commit it alone. Run `cargo test -p karb-server --test binding_snapshots --test forms --test module_pages`; expected: all pass.

(Done: the worktree was made from part 4a's head and the three test binaries passed. The working-room commit was skipped by the brief: the limit rises by exactly the lines each commit adds.)

### Task 10: `on` in the kernel: the shape, the paths, the intake registry, the check

**Files:**
- Create: `crates/core/src/site/action.rs`, `crates/core/tests/action.rs`
- Modify: `crates/core/src/site/mod.rs` (`pub mod action;`), `crates/core/src/site/blocks.rs` (`BlockData.acts`; `BlockData::NONE`; the form Definition's `acts`), `crates/core/src/site/page.rs` (`Block.on`; `Page::check` calls `action::on_errors`; the catalogue gains `x-actions`), `crates/core/src/site/node.rs` (`refuse_common` allows `on` on a block whose Definition acts; `to_node`/`from_node` carry it), `crates/core/src/site/change.rs` (`ChangeOp::On`, `KINDS`, `check_new`), `crates/core/src/definition.rs` (`Definition.acts`; keyword `x-actions`), `crates/core/src/module.rs` (in `build`: `action::register_intake` for every intake entity of every module; `check_pages` uses `action::check_page_intake`), `crates/core/tests/fixtures/page_ops.json`, `crates/core/tests/page_change.rs` (register a stand-in intake type `lead` with `action::register_intake` beside Task 3's stand-in source), `crates/core/tests/fixtures/schemas.json` (refreshed in Step 4)
- Test: `crates/core/tests/action.rs`, `node.rs`, `page_change.rs`, `definition.rs`

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/action.rs
//! Action: what a page block runs when a visitor submits it (map primitive 6). In this
//! stage only `submit`, only an intake command, input only as paths into the posted form.

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct On { #[serde(default, skip_serializing_if = "Option::is_none")] pub submit: Option<Act> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Act {
    /// `<type>.intake` of a registered intake record.
    pub command: String,
    /// Intake field -> "{{form.<posted field>}}". Empty: every intake field the post holds (today's behaviour).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub input: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root { Form, Item }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprPath { pub root: Root, pub segments: Vec<String> }
impl ExprPath {
    /// The whole string is one path (grammar in "The five security points", row 3).
    /// Codes: "expr.path" (not one path), "expr.root" (a root other than form and item).
    pub fn parse(s: &str) -> Result<ExprPath, &'static str>;
}

/// How a block's props make its action when the node has none, and what its template posts.
#[derive(Debug, Clone, Copy)]
pub struct BlockAct {
    /// The prop naming the intake record (`target` on the form).
    pub target_prop: &'static str,
    /// The fields the block's template posts.
    pub posts: &'static [&'static str],
    /// Variants that ask for consent (the form's `compact`).
    pub consent_variants: &'static [&'static str],
}
// form: BlockData { reads: None, acts: Some(BlockAct { target_prop: "target",
//     posts: &["name", "phone", "message", "consent"], consent_variants: &["compact"] }) }

/// Process-wide, append-only, filled at boot from every module's intake entities
/// (enabled or not, as module blocks are): `(type, label, intake fields)`.
pub fn register_intake(type_: &str, label: &str, fields: &[String]);
pub fn intake(type_: &str) -> Option<(String, Vec<String>)>;
/// `{command, label}` per intake record: the editor's `x-actions`.
pub fn actions_json() -> Vec<Value>;
/// "lead.intake" -> Some("lead"); anything else None.
pub fn intake_target(command: &str) -> Option<&str>;

/// Errors of a stored block's `on` (pointers under the block): `on.shape`; `on.command` (not
/// `<type>.intake` of a registered intake record); `on.target` (the record differs from the
/// block's target prop); `on.input` (a key that is `page`, `consent`, not an intake field of
/// the record, or not an identifier); `expr.path`, `expr.root` (`item` is refused in this
/// stage), `expr.field` (a form field the block does not post).
pub fn on_errors(block: &Value, acts: &BlockAct) -> Vec<(String, String)>;

/// What a block runs: (intake record, intake field -> posted field). Its own `on.submit` when
/// it passes `on_errors`, else the Definition's default (target prop, every intake field mapped
/// to itself); None when the Definition does not act or an own `on` is invalid.
pub fn action_of(block: &Block, acts: Option<&BlockAct>) -> Option<(String, BTreeMap<String, String>)>;
/// Boot: a module page's `intake` names an intake record of the same module (today's rule in
/// `check_pages`, moved here so pages and blocks share one check).
pub(crate) fn check_page_intake(module: &str, intake: Option<&str>, own: &[EntityDef]) -> anyhow::Result<()>;

// page.rs Block gains `pub on: Option<Value>` (as `bind`); change.rs:
ChangeOp::On { id: String, #[serde(default)] on: Option<Value> }    // replaces; null clears
pub const KINDS: [&str; 8] = ["add", "remove", "move", "set", "style", "variant", "bind", "on"];
```

`x-actions` enters `VOCABULARY` as `"x-actions", Field, Array, "the intake commands a form may run (added by the kernel)"`; `catalogue()` adds it. `Definition.acts` is `{target_prop, posts, consent_variants}` for the form, skipped otherwise.

Edits of earlier tests: `crates/core/tests/node.rs: from_node_refuses_what_todays_shape_cannot_hold`: the `on` on `children[0].children[0]` (the hero `h1` of `two_level`, which does not act) stays `node.on`; add an `on` on a form block, which `from_node` accepts. `crates/core/tests/page_change.rs: the_errors_name_the_op`: the `add` of a text node with `on` stays `node.on`.

- [x] **Step 1: Write the failing tests** in `crates/core/tests/action.rs` (a test module with an intake entity `t_lead`, `INTAKE_FIELDS` `["name", "phone", "message", "consent", "page"]`, and a non-intake entity `t_note`, booted with the `boot` helper copied from `crates/core/tests/module_blocks.rs`)

```rust
#[test] fn an_expression_that_is_not_a_path_is_refused() { /* the thirteen strings of row 3, each with its code */ }
#[test] fn a_path_is_parsed() { /* "{{form.name}}" -> Form ["name"]; "{{item.photo.url}}" -> Item ["photo","url"] */ }
#[tokio::test] async fn an_item_path_waits_for_repeated_children() { /* input {"name": "{{item.name}}"} -> expr.root */ }
#[tokio::test] async fn an_action_names_only_an_intake_command() {
    // command "t_lead.create", "t_note.intake", "t_lead.delete", "page.change", "t_lead" -> on.command; "t_lead.intake" ok
}
#[tokio::test] async fn an_action_must_agree_with_the_forms_target() { /* target t_lead, command other_intake.intake -> on.target */ }
#[tokio::test] async fn page_and_consent_cannot_be_mapped() { /* input {"page": "{{form.name}}"} and {"consent": ..} -> on.input */ }
#[tokio::test] async fn a_mapped_field_must_be_posted() { /* {"name": "{{form.email}}"} -> expr.field */ }
#[tokio::test] async fn action_of_falls_back_to_the_target() {
    // a form without on: ("t_lead", {name->name, phone->phone, message->message}) (consent and page are the server's)
}
#[test] fn only_a_block_that_acts_may_carry_on() { /* on a section, a text block -> node.on */ }
// page_change.rs
#[test] fn on_ops_set_and_clear() {}
// definition.rs
#[test] fn the_catalogue_says_what_a_form_runs() { /* form entry has acts.target_prop "target"; x-actions present */ }
```

Add to `page_ops.json`: `"on"` at the end of `kinds`, and two cases: "narrow a form" (`[{op: "on", id: "contact-form", on: {submit: {command: "lead.intake", input: {name: "{{form.name}}", phone: "{{form.phone}}"}}}}]`) and "clear an action" (`on: null`).

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test action --test node --test page_change --test definition`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Refresh `schemas.json` on purpose**, as in Task 3: only `Block.on`, the form entry's `acts` and `x-actions`, page half only.
- [x] **Step 5: Run them and see them pass.** `cargo test -p karb-core --test action --test source --test node --test page_change --test definition --test site --test site_edit --test changeset --test theme_scale --test public_pages --test module && cargo test -p karb-server --test binding_snapshots --test page_snapshots --test forms --test module_pages --test pack_targets --test h0_safety`. Expected: all pass; every golden unchanged.
- [x] **Step 6: Commit**

```bash
git add crates && git commit -m "feat(site): a form may carry an action: an intake command with its input as paths, checked at save (#670)"
```

### Task 11: One visitor path for the form block and module pages

**Files:**
- Create: `crates/server/src/action.rs`
- Modify: `crates/server/src/lib.rs` (`pub mod action;`), `crates/server/src/forms.rs` (`submit` finds the block by id only and asks `action::of_block`; the visitor steps move out; `intake_values`, `run_intake`, `field_errors`, `field_message_in` move to `action.rs`; `RateLimiter`, `ClientKey`, `closed`, `rate_limited`, `render_in_lang` stay), `crates/server/src/module_pages.rs` (`submit` builds a `VisitorAction` from `PublicPage.intake` and calls `action::run`), `crates/server/src/pack.rs` (`check_form_targets` asks `action_of` for every block, so a pack block's `on` is checked like its `target`)
- Test: `crates/server/tests/forms.rs`, `module_pages.rs` (all, unchanged), `crates/server/tests/binding_snapshots.rs: form_outcomes_are_unchanged`, `crates/server/tests/binding_action.rs`

**Interfaces:**
- Produces:

```rust
// crates/server/src/action.rs
//! The one path a visitor's submit takes, for a form block and for a module page:
//! closed unless the enabled modules accept the record, honeypot, per-address limit,
//! consent where asked, input from the declared paths, `page` and `consent` set by the
//! server, run as the anonymous visitor, errors mapped by the one table.

pub(crate) struct VisitorAction {
    /// The intake record; the command is "<target>.intake".
    pub target: String,
    /// Intake field -> posted field (the Definition's default maps each intake field to itself).
    pub input: BTreeMap<String, String>,
    /// Whether this block asks for consent (the form's consent variants); module pages: false.
    pub asks_consent: bool,
    /// The value of `page`, when the record has that intake field (a form: the page slug; a
    /// module page: its path without the leading slash).
    pub page: Option<String>,
}

pub(crate) enum Outcome {
    /// The honeypot was filled: answer as if it worked.
    Pretend,
    Created,
    /// Field errors by posted field, and the posted values by posted field, to render again.
    Fields { errors: BTreeMap<String, String>, values: BTreeMap<String, String> },
    /// Already answered: closed, rate limited, a server error.
    Answer(Response),
}

/// The visitor's form block action on a published page, or None (closed): the block by id,
/// its Definition's `acts`, `action_of`, and consent from its variant.
pub(crate) fn of_block(page: &Page, block_id: &str) -> Option<VisitorAction>;
/// The steps in today's order; `lang` as today.
pub(crate) async fn run(state: &AppState, a: &VisitorAction, client: &str, fields: &[(String, String)], lang: Option<Lang>) -> Outcome;
```

Today's order is kept exactly (forms: closed checks, honeypot, limit, consent, run; module pages: intake and module checks, honeypot, limit, run). With the default input the data sent is exactly today's (`intake_values` minus `page` and `consent`, plus `consent` on a form and `page` where the record has it); with a declared `input` only the mapped fields are sent, and errors at `/data/<intake field>` are shown on the posted field that fed it. The visitor's actor stays `Actor::visitor(state.modules.intake_perms())`. Nothing the visitor typed is logged (codes only, as today).

- [x] **Step 1: Write the failing tests** in `crates/server/tests/binding_action.rs`

```rust
#[tokio::test] async fn forms_rs_names_no_block_type() { /* include_str! of forms.rs has no "\"form\"" */ }
#[tokio::test] async fn a_narrowed_form_sends_only_its_mapped_fields() {
    // form on {submit: {command: "lead.intake", input: {name: "{{form.name}}", phone: "{{form.phone}}"}}}:
    // a post with a message stores a lead without message; page and consent as before
}
#[tokio::test] async fn a_renamed_field_shows_its_error_on_the_posted_field() {
    // input {"message": "{{form.name}}"} (a test of the mapping, not a sensible form): an over-long name
    // shows the maxLength message under the name field
}
#[tokio::test] async fn an_action_cannot_name_an_owner_command() { /* save refused with on.command, six commands */ }
#[tokio::test] async fn a_stored_action_that_is_not_intake_is_never_run() {
    // a page row edited in the database: on.submit.command "lead.delete" (and "page.change"): POST -> 404 closed; no lead, no page change, no event
}
#[tokio::test] async fn an_action_on_a_block_that_cannot_act_is_never_run() { /* a text block with on, edited in: POST /f/<slug>/<id> -> 404 */ }
#[tokio::test] async fn the_visitor_checks_still_apply_to_a_declared_action() {
    // a form with an explicit on: honeypot -> 303 and nothing stored; sixth post -> 429; compact without consent -> error;
    // a 17 KiB body -> 413
}
#[tokio::test] async fn a_disabled_module_closes_a_declared_action() { /* leads off -> 404 closed */ }
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test binding_action`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-server --test binding_action --test binding_snapshots --test forms --test module_pages --test pack_targets --test h0_safety --test language_public --test page_snapshots --test booking_flow`. Expected: all pass; `form_outcomes.txt` unchanged.
- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(site): one visitor path runs a form block's and a module page's action (#670)"
```

### Task 12: One table of field messages

**Files:**
- Modify: `crates/server/src/action.rs` (`FIELD_CODES`, `field_message`, `field_errors`), `crates/server/src/booking.rs` (`field_errors` keeps only its rename of `/data/answers/<key>` to `q_<i>` and of `name`, `mobile`, and calls `action::field_errors`; `field_message_in` callers call `action::field_message`), `web/dashboard/src/lib/messages/index.ts` and `messages/en/index.ts` (the shared codes come from the file), `web/dashboard/src/lib/messages/messages.test.ts`
- Create: `crates/server/tests/field_messages.rs`, `web/dashboard/src/lib/messages/field-codes.json` (generated in Step 4)

**Interfaces:**
- Produces:

```rust
// crates/server/src/action.rs
/// The one table: a field error code a visitor can see -> its wording key in `wording.rs`
/// (fa, ar, en). Any other code shows `err_value`. The dashboard's rows for these codes are
/// generated from it (`crates/server/tests/field_messages.rs`).
pub const FIELD_CODES: &[(&str, &str)] = &[
    ("required", "err_required"), ("minLength", "err_min"), ("maxLength", "err_max"),
    ("phone", "err_phone"), ("consent", "err_consent"),
];
pub const FIELD_FALLBACK: &str = "err_value";
pub fn field_message(lang: Lang, code: &str) -> &'static str;
/// `/data/<field>/...` codes to { shown field: message }, `shown` renaming a data field to
/// the field the visitor sees (None drops it). Forms, module pages and booking call this.
pub(crate) fn field_errors(e: &FieldErrors, lang: Lang, shown: impl Fn(&str) -> Option<String>) -> BTreeMap<String, String>;
```

The generated file is `{ "<code>": { "fa": "...", "en": "..." }, ..., "": { "fa": <err_value fa>, "en": <err_value en> } }` (the empty key is the fallback), pretty-printed, sorted. In the dashboard, `FIELDS` drops its own `required`, `maxLength` and `phone` rows and takes them from the file for both languages; `FIELD_FALLBACK` and `MIN_LENGTH_EMPTY` (`minLength`) come from the file; `MIN_LENGTH_SHORT` stays the dashboard's own (a dashboard-only wording for a minimum above 1). Persian text does not change; English changes for `maxLength`, `phone` and the fallback (B11): search the dashboard tests for the three old English strings and update each with the reason.

- [x] **Step 1: Write the failing tests**

```rust
// crates/server/tests/field_messages.rs
#[test] fn the_dashboard_copy_of_the_visitor_messages_is_current() {
    // builds the JSON from FIELD_CODES and wording; equal to web/dashboard/src/lib/messages/field-codes.json;
    // UPDATE_FIXTURES=1 writes it (message: "stale; run UPDATE_FIXTURES=1 cargo test -p karb-server --test field_messages")
}
#[test] fn booking_and_forms_use_the_one_table() {
    // include_str! of booking.rs and forms.rs: no "err_required", "err_min", "err_max", "err_phone" literal outside action.rs
}
```

```ts
// messages.test.ts
it('the visitor codes come from the shared table', ...)   // fieldMessage('phone') equals field-codes.json phone.fa
it('the persian messages did not change', ...)            // required, maxLength, phone, minLength(1), fallback: today's five strings
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test field_messages && pnpm -C web/dashboard test -- messages`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Generate the dashboard's copy on purpose.** `UPDATE_FIXTURES=1 cargo test -p karb-server --test field_messages`, then read the file: six entries, Persian equal to the dashboard's strings of today.
- [x] **Step 5: Run them and see them pass.** `cargo test -p karb-server --test field_messages --test forms --test booking_flow --test booking_language --test binding_snapshots --test module_pages && pnpm -C web/dashboard test && pnpm -C web/dashboard check`. Expected: all pass; `form_outcomes.txt` unchanged.
- [x] **Step 6: Commit**

```bash
git add crates web/dashboard && git commit -m "feat(site): one table of field messages for forms, module pages, booking and the dashboard (#670)"
```

### Task 13: The write-safety review

No new mechanism: this task reads the whole write path once more and closes any hole it finds in the kernel or the server, never in a test.

- [x] **Step 1:** Run `cargo test -p karb-server --test h0_safety --test binding_action --test forms --test module_pages && cargo test -p karb-core --test action`. Expected: all pass.
- [x] **Step 2:** Read `crates/server/src/action.rs` against the five checks of row 2 (closed, honeypot, limit, consent, actor) and write in the pull request, for each, the line that does it and the test that proves it.
- [x] **Step 3:** Confirm by search that nothing else runs `<x>.intake` for a visitor: `grep -rn "\.intake\"" crates/server/src` lists only `action.rs` and the unchanged booking and end-user paths (which run their own reviewed visitor commands, not intake). Record the output in the pull request.

### Task 14: The assistant and the dashboard set an action

**Files:**
- Modify: `crates/core/src/agent/turn.rs` (one sentence), `web/dashboard/src/lib/types.ts` (`BlockDef.acts?`, `FieldSchema['x-actions']?`, `PageBlock.on?`), `web/dashboard/src/lib/pageOps.ts` (`on` op, `KINDS`, `diffDoc`), `web/dashboard/src/lib/widgets/Blocks.svelte` (the action form), `web/dashboard/src/lib/ChangesetCard.svelte` (`on` shows), `web/dashboard/src/lib/messages/*` (labels; `FIELDS` for `on.shape`, `on.command`, `on.target`, `on.input`, `expr.path`, `expr.root`, `expr.field`, `node.on`), `web/dashboard/e2e/content.spec.ts`
- Test: `crates/server/tests/binding_action.rs`, `pageOps.test.ts`, `widgets/Blocks.test.ts`, `ChangesetCard.test.ts`

The sentence: "A form may carry on.submit {command, input}: command is <target>.intake of the form's own target, input maps an intake field to {{form.<field>}} for a field the form posts; page and consent are set by the site."

- **Action form.** Under a block whose entry has `acts`, a closed `<details>` «عمل فرم» showing the command as a select over `x-actions` (only the entry whose record equals the block's `target`, so in practice one) and, read only, the current `input` as a list of «فیلد ← خانهٔ فرم» rows. Setting the command writes `on.submit.command`; clearing it removes `on`. Editing `input` in the editor waits for form fields as nodes (map stage 5); the editor keeps an `input` it did not write.
- **The diff and the card** as in Task 7, for `on` (label «عمل»).

- [x] **Step 1: Write the failing tests**

```rust
#[tokio::test] async fn the_assistant_can_set_an_action() {
    // script: page__change ops [{op: "on", id: "f", on: {submit: {command: "lead.intake", input: {"name": "{{form.name}}", "phone": "{{form.phone}}"}}}}]:
    // a proposed changeset; the stored page unchanged
}
#[tokio::test] async fn the_assistant_cannot_set_an_owner_command() { /* command "lead.delete": on.command in the tool result, no changeset */ }
```

```ts
it('a form has a closed action form that writes on.submit.command', ...)
it('the editor keeps an input it did not write', ...)
it('an action change is shown on the card', ...)
test('page editor: an action is sent as an on operation', ...)
```

- [x] **Step 2: Run, see fail, implement, run.** `cargo test -p karb-core --test agent_turn && cargo test -p karb-server --test binding_action --test agent_api && pnpm -C web/dashboard test && pnpm -C web/dashboard check && pnpm -C web/dashboard lint:styles`. Expected: all pass.
- [x] **Step 3: Screenshots** as Task 7 Step 5, for page-editor baselines with a form block. (Run in Docker under the lock: the dashboard suite passed, 532 tests, and the site suite passed, 26 tests, with no baseline changed: the page-editor baselines show the conversation since #654.)
- [x] **Step 4: Commit**

```bash
git add crates web/dashboard && git commit -m "feat(dashboard): the owner and the assistant set a form's action; the card shows it (#670)"
```

### Task 15: Records and the line limit of 4b; the draft pull request

- [x] **Step 1: Set the limit to what 4b added**, as in Task 8, against `origin/feat/ui-binding`. Comment: "Raised to N by Action, a form's intake command as data (UI primitives stage 4b, `core-change`, #670): about M lines (A before, B after)."
- [x] **Step 2: Amend the ADR.** A form block (and only a block whose Definition acts) may carry `on.submit` naming `<target>.intake` and its input as paths into the posted form; paths are the only expressions; one visitor path serves form blocks and module pages; one table of field messages serves the public site and the dashboard. Consequences: booking stays a leaf; a non-human's press waits for `Commands::submit`; `item` paths wait for repeated children.
- [x] **Step 3: Ledger.** `KERNEL.md` under Proposed: "Action: what a page block runs" ([ADR 00NN], #670), consumers "the form block; module pages' request forms".
- [x] **Step 4: Run the kernel's own checks.** `cargo test -p karb-core --test architecture --test sdk_boundary --test action --test source --test node --test page_change --test definition`. Expected: all pass.
- [x] **Step 5: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs
git commit -m "docs: Action in the ADR and the ledger; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-binding-action
gh pr create --draft --base feat/ui-binding --head feat/ui-binding-action --title "feat(site): Action, a form's intake command as data, one visitor path, one message table (UI primitives stage 4b) (#670)" --body-file <file under .claude-drafts/>
```

The body says it stacks on 4a, lists each test binary run and its result, both line counts, the review of Task 13 line by line, the English dashboard strings that changed (B11), the screenshots regenerated and that each was opened, and that it waits for the `core-change` label, for 4a to merge and for the order of U12.

---

## Back-out

- **4b alone:** revert it. A 4a binary reads a block's `on` as an unknown key and ignores it (`Block` has no `deny_unknown_fields`); the form then runs `<target>.intake`, which is the same command because decision B10 required them to agree; a narrowed form sends every intake field again, as before this stage. The dashboard's English messages return to their old wording.
- **4a and 4b:** a stage 3 binary ignores `bind` and `on` the same way and reads posts and products through its special cases, from the same props. A page saved by that binary loses its `bind` and `on` keys (the typed `Block` drops them), which is safe: the defaults are what it reads and runs. A module built against 4a's SDK (`ModuleBuilder::source`, no `BlockLoader`) does not compile against stage 3: only the shop in this repository, reverted with it.
- The map's back-out line for stage 4 ("`bind` and `on` are new optional fields, so no stored page uses them before the stage") holds.

## The kernel line limit

| Part | Kernel lines (estimate) | Where they go |
|---|---|---|
| 4a | about +340 | `site/source.rs` about +230 (types, registry with remove, `check_records`, `Bind` and its check, `binding_of`, `read` with projection); `blocks.rs` about +25 (`BlockData`, `BlockRead` on posts, the module-block check, 21 one-line `data` fields) and about −20 (`BlockLoader`, `load`); `page.rs` about +30 (`Block.bind`, the checks, `x-sources`); `node.rs` about +15; `change.rs` about +25; `definition.rs` about +8; `module.rs` about +25; `sdk.rs`, `site/mod.rs`, `agent/turn.rs` about +5 |
| 4b | about +280 | `site/action.rs` about +200 (`On`, `Act`, `ExprPath`, `BlockAct`, the intake registry, `on_errors`, `action_of`, `check_page_intake`); `blocks.rs` about +10; `page.rs` about +20; `node.rs` about +10; `change.rs` about +20; `definition.rs` about +6; `module.rs` about +10 and about −8 (the intake check moved out of `check_pages`); `agent/turn.rs` about +2 |
| Stage 4 | about +620 | |

The map estimated about +200 (+120, +80). This plan comes out higher because the map did not count the registry's checks and removal, the projection, the default bindings and actions from props (which keep stored pages unchanged), the path grammar, the intake registry, the two new operations, or the boot checks that make the security rules structural. It also keeps the visitor path (about 250 lines) and the message table in the server, outside `crates/core/src`, by design. Stage 1 was estimated at +190 and measured +341; part 2a at about +300 and measured +397. Take this table as a floor: expect +700 to +1,200. Each part's last task sets the measured number. The map's table should be updated with the measured numbers after both parts land (a documents change, not in this stage's pull requests).

## Not in this stage

- **Waits for map stage 5 (layout and compositions):** repeated children over a source, `item` paths, a bound child of a layout block, form fields as nodes (and so editing `input` in the editor, and dropping the form's `target`), the automatic menu as a source (chrome as composed nodes), the `press` event.
- **Waits for map stage 6:** the dashboard's screens on Node: `ReportPanel`, `ListDetail` and `EntityForm` declaring their reads and commands in these shapes; `DataContract` and `OperationContract` replaced.
- **Waits for the AI program:** a non-human pressing an action (`Commands::submit`, AI stage 2); the assistant reading business data (Read projection, AI stage 3); a dashboard report fed by a `<type>.find` read (AI stage 3 with map stage 6).
- **Needs a design of its own:** booking as a source and an action (B6); any source that takes a visitor's input; scalar, series and ranking shapes (no consumer on a public page); conditions in data (`a_condition_is_one_comparison` waits for the first condition); module public pages naming sources for their loaders (ADR 0026 loaders stay).

## What is not hidden

- Both parts move code that runs on every public page: 4a the renderer's data loading (every page with a posts or product block), 4b the contact form handler (every lead a site receives). Each move is guarded by snapshots taken before it and by the existing form and module page tests, but it touches what karbaft.ir and every customer site serve.
- An explicit `bind` on today's two reading blocks adds little an owner could not already do with props (a posts block has no filter; the shop's category and limit are props too). The mechanism, its checks and its consumers are what this stage delivers; the power arrives with repeated children in stage 5. The same is true of `on`: today the form posts four fixed fields, so `input` can only narrow or rename them.
- A posts block with an explicit `bind.limit` above its `count` still shows `count` posts, because the template slices by `count`. The editor shows both; this is a stage 5 cleanup.
- One block type is still named in the renderer: `booking` (B6).
- The posts list now reads on the read-only snapshot and a failed posts read skips the block instead of showing "no posts yet" (error path only).
- The dashboard's English wording changes for three field messages (B11).
- The registries (sources, intake commands) are process-wide, as module blocks are; "remove" removes for every site the process serves (the map's note).
- Under U12 (a) this stage's pull requests become ready after AI stages 2 and 3; this plan uses neither, so the order is about the kernel line limit and review load, not about a dependency.
- The line counts are estimates.

## How this plan was checked

Read on `feat/ui-change` at `f284dc53` (the worktree `ui-stage2b-change`), with the stage 3 plan for what 3a and 3b add:

- `crates/core/src/site/node.rs`: `Node.bind` and `Node.on` are `Option<Value>`, refused in `refuse_common` (`node.bind`, `node.on`) and in `change.rs::check_new`; `styled` allows style on a section only (3b changes it).
- `crates/core/src/site/page.rs`: `Block` has `id`, `type_`, `variant`, `props` and no `deny_unknown_fields`; `Page::lenient` reads blocks one by one; `Page::check` resolves a block's Definition through `builtin_blocks()` and `module_block()`; `catalogue()` writes `x-blocks` and `x-block-groups`; `refresh_catalogue` runs after every module registers.
- `crates/core/src/site/change.rs`: `ChangeOp` has six kinds, `KINDS` and the shared case file `crates/core/tests/fixtures/page_ops.json` (28 named cases and ids) list them; `apply` runs `Page::check`.
- `crates/core/src/site/blocks.rs`: `BlockDef` (no field for data), `BlockLoader`, `ModuleBlock.load`, `MODULE_BLOCKS`, `register_module_block`, `module_block`; `PostsProps.count` 1 to 12 default 3; `FormProps.target` a free string; `BookingProps.service`.
- `crates/core/src/module.rs`: `ModuleBuilder::block`, `check_pages` (the module page intake check), `ModuleRegistry::build` (blocks registered, then `refresh_catalogue`), `intake_perms`, `BUILTIN_MODULE = "site"`.
- `crates/core/src/entity/mod.rs`: `INTAKE_FIELDS`, `RETENTION_DAYS`, `EntityDef.retention_days`, `is_intake()`. Retention is set on `lead`, `appointment`, the CRM contact, `shop_request` and the fleet's record; intake on `lead` and `shop_request`.
- `crates/core/src/public_page.rs` (`PublicPage.intake`, `PageFuture`), `module_db.rs` (`Read::begin`, `Read::conn`), `definition.rs` (`VOCABULARY` with `x-blocks`, `Definition`), `sdk.rs` (exports `BlockLoader`), `wording.rs`, `text.rs` (`Lang`).
- `crates/server/src/public.rs`: `module_block_data` (2-second `MODULE_BLOCK_LOAD`, one read snapshot), `render_block` (`posts` by type name at the context, `booking` by id map), `render_page_in` (`wants_posts` by type name, the booking loop by type name), `published_posts` on the main pool, `nav_pages`.
- `crates/server/src/language.rs`: `translated_posts` on the main pool, `published`, `localize_page` working on JSON values (so `bind` and `on` survive translation).
- `crates/server/src/forms.rs`: the comment at lines 234-235 ("mirrors the dashboard's `fieldMessage`"), `field_errors`, `intake_values`, `run_intake` (visitor actor with `intake_perms`), `submit` (`b.type_ == "form"`, `compact` for consent, honeypot `website`, `RateLimiter::intake` 5 per 10 minutes, `BODY_LIMIT` 16 KiB); `module_pages.rs::submit` (same steps, `same_origin`); `booking.rs` (`field_errors` at line 673 using `field_message_in`; `hold` with three code limiters and SMS); `pack.rs::check_form_targets`; `render.rs::FUEL` 50,000; `wording.rs` `err_*` in fa, ar, en.
- The shop: `products_block`, `products_section`, `load_catalogue`'s product fields; `themes/storefront/blocks/posts.html` reads `posts` and `p.body`; `themes/storefront/shop/products_block.html` exists.
- Tests named as existing: `page_snapshots.rs` (helpers and `UNSTABLE`), `language_public.rs` (`enable_english`, `translate`), `forms.rs` (`form`, `submit_from`), `module_pages.rs` (`setup_in`), `module_blocks.rs` (server and core), `h0_safety.rs` (`VISITOR_COMMANDS`, `REVIEWED_PUBLIC_PAGES`, `f1_visitor_runs_only_the_reviewed_list`, `module_public_pages_are_reviewed`), `agent_api.rs` (`setup`, `fake`, `chat_roundtrip_returns_reply_and_changeset`), `FakeAi.seen`, `page_change.rs`, `node.rs` (the `bind`/`on` refusals at lines 176-181), `crates/modules/shop/tests/block.rs`, `crates/core/tests/settings_form.rs` (the `UPDATE_FIXTURES` pattern).
- The dashboard: `pageOps.ts` (`KINDS`, `PageBlock`, `PageNode`, `diffDoc`), `ChangesetCard.svelte` (`diff()` compares props only), `messages/index.ts` (`FIELDS`, `fieldMessage`, `MIN_EMPTY`, `MIN_SHORT`) and `messages/en/index.ts`, `components/catalog.ts` (`DataContract`, `OperationContract`), `components/patterns/types.ts` (`EntityCommands`).
- No industry pack on `dev` uses a `posts` or `shop_products` block; eight use `form` (dental, engineering, handicrafts, law-office, mobile-shop, professional, restaurant, salon), four use `booking`.
- The AI program on `origin/dev`: Proposal and `Commands::submit` (primitive 3), Read projection (primitive 6: "Auto, permission `<type>:read`, refused for a visitor").

Not determined: what 3a and 3b merge exactly (names this plan takes from the stage 3 plan are re-read in Task 0); the kernel line count and limit on `feat/ui-scale-style`; the next free ADR number at that time; whether the dashboard's English tests assert the three strings that change.
