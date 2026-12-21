# Inventory: the UI primitives, and where the code already writes each one

**Date:** 2026-12-20 · **For:** #658 (UI primitives inventory). **Status:** research record, non-authoritative. No plan and no code.
**Measured against:** the AI program (`docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, branch `docs/628-primitives-plan`) and the page-model RFC (`docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md`, PR #652).
**How it was made:** a read-only pass over `origin/dev` at `da684210`. Rust, templates and the dashboard were read at the cited lines; counts come from `grep` and a small script over `packs/*/pack.json`, so they are exact for what they match and say nothing about what they do not. Three draft branches were read, not changed: `feat/617-studio-foundation` (PR #644), `feat/ui-catalog-foundation` (PR #645), `feat/conversation-first-editor` (#653). **An occurrence on a draft branch or in a spec is listed but not counted**: only merged code counts toward "two consumers".

Reading rules, as in the I/O inventory (#627):
- "occurrence" = a place where the code writes the idea on its own, with its own type, table or function. Two call sites of one function are one occurrence.
- "draft" = on an unmerged branch. "spec" = written down, not built.
- "not found" = I looked and found nothing. It is not proof of absence.

## (a) The verdicts in one table

| # | Candidate | Separate occurrences on `dev` | Verdict |
|---|---|---|---|
| 1 | Node | 4 envelope declarations, 11 hand-written walkers of the same two-level shape | **Primitive** |
| 2 | Scale | 5 separate sources of design values, plus 2 pairs of duplicated enums | **Primitive** (absorbs Motion) |
| 3 | Style | 1 typed occurrence (a section's `band` and `spacing`) | **Not a primitive.** A field of Node whose values come from Scale |
| 4 | Definition | 7 description formats, plus 2 side tables keyed by type | **Primitive** (absorbs Composition and Guarantee's save-time half) |
| 5 | Composition | 0 as data; many as code (39 variants in 19 templates, 3 dashboard patterns, the storefront package) | **Not a primitive.** A Definition whose body is a Node tree instead of a template |
| 6 | Binding | 5 mechanisms on public pages, 3 in the dashboard | **Primitive** |
| 7 | Action | 3 mechanisms, 2 copies of the error-message table | **Primitive**, thin; it is how a node reaches `Commands::run` and `Commands::submit` |
| 8 | Change | 2 op sets on the same page tree (server and dashboard), 2 draft-and-preview paths | **Primitive, narrowed** to tree ops. The queue and the approval are Proposal (AI program primitive 3) |
| 9 | Render target | 1 renderer reads a stored tree (MiniJinja) | **Not a primitive.** No second renderer exists in code |
| 10 | Guarantee | save-time: 3 (`Page::check`, the contrast refusal, module block boot checks); publish-time: 0 | **Not a new primitive.** Save-time checks are `Entity::check` plus Definition; a publish-time check runner has no occurrence |
| 11 | Motion | 3 numbers per site in the derivation; reduced motion handled in 8 places | **Not a primitive.** Part of Scale |
| 12 | Text that can be translated (not in the brief) | 4 | **Not a primitive.** A keyword of Definition |
| 13 | Navigation (not in the brief) | 2 | **Not a primitive.** Data on top: a node with a Binding over pages or menu entries |

Six primitives remain: **Node, Scale, Definition, Binding, Action, Change.**

## (b) The evidence, candidate by candidate

### 1. Node

The envelope `{id, type, variant, props}` is written four times on `dev`:

| Where | Shape |
|---|---|
| `crates/core/src/site/page.rs:14-28` `Block` | `{id, type, variant?, props}` |
| `crates/core/src/site/page.rs:73-98` `Section`, `PageDoc` | a container with no id and no type: `{band?, spacing?, blocks}` |
| `crates/core/src/site/chrome.rs:127-160` `SlotBlock`, `header_block`, `footer_block` | `{type, variant, props}`, no id, rebuilt from flat settings fields (`chrome.rs:50-101`) because "the generic settings form edits them" (`chrome.rs:4`) |
| `web/dashboard/src/lib/types.ts:134` and `web/dashboard/src/lib/widgets/Blocks.svelte:24` | the same page shape declared again in TypeScript, twice |

Draft and spec, not counted: Studio `Item {id, at, content, props}` (`crates/modules/studio/src/lib.rs:76-86` on PR #644); the descriptor's `{type, variant, props}` list (`2026-12-20-ui-descriptor-design.md` §5.5, PR #645); the RFC's `{id, type, variant?, props, style?, children?}` (§5.4).

Code that walks the tree, each knowing the two levels by hand:
`page.rs:158` (`Page::check`), `edit.rs:23`, `edit.rs:64`, `edit.rs:87`, `edit.rs:102`, `translatable.rs:54`, `translatable.rs:94`, `public.rs:496` (`lenient_page`, a second parser of the stored page), `public.rs:534`, `public.rs:689`, `public.rs:711`, `public.rs:726`, `booking.rs:452`, `forms.rs:445`, `language.rs:141`, `api/onboarding.rs:96` (all under `crates/`), and `web/dashboard/src/lib/ChangesetCard.svelte:26`. That is 11 files. A tree with `children` breaks every one of them.

Nesting today: none. A page is exactly two levels (`Section.blocks`); props repeat item lists (cards, gallery, services, team, testimonials, faq, hours, actions, before_after: 9 types) as flat arrays, not children.

**Verdict: primitive.** Four declarations and eleven walkers of one idea.

- **What it is.** One envelope for anything visible, and one way to walk it.
- **Signature sketch.**
  ```rust
  pub struct Node { pub id: String, pub type_: String, pub variant: Option<String>,
                    pub props: Value, pub style: Option<Style>, pub children: Vec<Node> }
  impl Node { pub fn walk(&self) -> impl Iterator<Item = (&Path, &Node)>;
              pub fn find(&self, id: &str) -> Option<(&Path, &Node)>; }
  // reader: accepts today's {sections:[{band, spacing, blocks}]} and returns a tree
  ```
- **Lives in:** `crates/core/src/site` (the site model is already there).
- **Consumers at entry:** page sections and blocks; the chrome slots (header and footer), which today rebuild a node from flat settings.
- **Replaces:** `SlotBlock`; `lenient_page`'s hand parse; the eleven walkers.
- **Kernel lines, rough:** about +150 (the RFC's figure for tree support) plus about +60 for the walker, minus what the walkers in `core` lose.
- **Done when:** every walker above goes through `walk` or `find`; a stored page of today's shape renders byte-identical; the chrome is stored as nodes and the settings form still edits it.

### 2. Scale

Design values are written in five separate places:

| Source | Where | What it holds |
|---|---|---|
| DTCG token files | `design/tokens/primitive.json` (1,049 lines), `semantic.json` (250), compiled by `web/dashboard/scripts/tokens.mjs` to `crates/server/assets/tokens/site.css` and `web/dashboard/src/lib/tokens/tokens.css` | static roles: touch size, type scale, layers, dashboard colours |
| The Rust derivation | `crates/core/src/theme/derive.rs:178` (colours, contrast) and `derive.rs:563-601` (`statics`) | radius, space, font and motion per site, as `match` arms on four enums: the steps are code, not data |
| Brand presets | `crates/core/src/theme/presets.rs:7-52` | five colour pairs |
| Looks | `themes/default/looks.html` (one line per look, 10 looks) | token overrides written as CSS strings (`--radius-card:1.5rem`, `--radius-control:999px`, …): 49 raw sizes |
| The storefront package | `themes/storefront/theme.toml` `[tokens]` (6 variables of its own: `ink`, `navy`, `orange`, `orange-strong`, `paper`, `water`), `themes/storefront/css/look.css` | its own token vocabulary beside the semantic one: 328 raw sizes, 34 hex colours, 66 `var()` references |

Duplicated definitions: `TypePair`, `Roundness`, `Density`, `Motion` in `crates/core/src/theme/mod.rs:39-96` and again as `TypePairChoice` … `MotionChoice` in `crates/core/src/site/theme.rs:194-220` (a macro, `theme.rs:141-159`); `Band` in `page.rs:35` and again in `theme/derive.rs:31`.

Raw values the brief asked for: `themes/default/base.html` has 52 raw sizes (px, rem, em, vw, vh) and **no raw colour**, against 205 `var(--…)` references. Its three breakpoints are written by hand (`base.html:108` 40rem, `:229` 48rem, `:234` 22rem), and `looks.html` adds a fourth (bento, 40rem). **There is no breakpoint token anywhere**: `primitive.json` has `color, space, radius, font, size, duration, distance, z` and nothing for widths. The dashboard is guarded by a style lint (`web/dashboard/scripts/style-lint.mjs`); no theme file is linted.

Per site, an owner sets six choices (`site/theme.rs:78-136`). In the 8 industry packs those are identical except the colours and, twice, roundness: all `vazirmatn`, `comfortable`, `subtle` (measured over `packs/*/pack.json`).

**Verdict: primitive.** Five sources, two duplicated enum sets.

- **What it is.** Named steps of design values (space, type, radius, shadow, width, breakpoint, motion, colour roles) as data per site, validated by range, derived into tokens.
- **Signature sketch.**
  ```rust
  pub struct Scales { pub space: Ramp, pub type_: Ramp, pub radius: Steps, pub shadow: Steps,
                      pub width: Steps, pub breakpoints: Steps, pub motion: MotionSteps }
  pub struct Look { pub id: String, pub scales: Scales, pub motif: Option<String> }
  impl Scales { pub fn check(&self) -> Vec<Refusal>; pub fn css(&self) -> String; }
  ```
- **Lives in:** `crates/core/src/theme` (FD-27: "theme derivation lives once in Rust").
- **Consumers at entry:** the per-site derivation (every site) and the looks (ten, each today a CSS string of overrides). The storefront tokens are the third and would map onto semantic roles.
- **Replaces:** the `match` arms in `statics`; `looks.html` as CSS; the `*Choice` copies of the enums and the second `Band`; the hand-written breakpoints.
- **Kernel lines, rough:** about +150 for the record and its range checks, about −100 for the duplicated enums and `LookChoice`.
- **Done when:** a look is data (a named set of scales and a motif), `looks.html` is generated, breakpoints are tokens, and two sites with the same pages and different scales render differently with every contrast check passing.

### 3. Style

Typed style on a node exists once: a section's `band` (4 values) and `spacing` (3 values), `page.rs:30-82`, emitted as `data-band` and `data-space` in `themes/default/page.html:4`. Everything else that looks like style is something else:

- **Variants** are layout written as template branches: 21 `block.variant` branches over 19 templates (`grep -c block.variant themes/default/blocks/*.html`), for example `themes/default/blocks/cards.html:1`. A variant id is a style choice whose meaning lives in code.
- **Looks** style by global selectors (`.card`, `.hero`, `form.lead`), not per node.
- **Studio** `Item.props` is free-form "position, style" (`lib.rs:82-85` on PR #644), untyped on purpose (Studio spec D8). Draft.
- **Conditions for screen size as data:** not found.

**Verdict: not a primitive.** One typed occurrence. Style enters as the `style` field of Node, its keys a Definition vocabulary and its values steps of Scale. Said plainly: per-node typed style is new design, not an extraction; the founder's rule allows it into the kernel only as part of Node.

### 4. Definition

The description of a type (schema, labels, variants, fixtures, where it may go, checks) is written in seven formats:

| Format | Where | How many |
|---|---|---|
| `BlockDef` | `crates/core/src/site/blocks.rs:49-102` | 19 built-in types (`blocks.rs:663-936`), 39 variants |
| `ModuleBlock` (a `BlockDef` plus fixture, group label, loader) | `blocks.rs:109-118`, registered by `ModuleBuilder::block` (`crates/core/src/module.rs:210`) | 1: `shop_products` (`crates/modules/shop/src/block.rs:64`) |
| `Entity` schemas with `x-` keywords | `crates/core/src/entity/mod.rs:23` | 32 implementations |
| `SettingsGroup` schemas with `x-` keywords | `crates/core/src/settings/mod.rs:21` | 7 implementations |
| `PublicPage` (a module page: path, loader, template, intake) | `crates/core/src/public_page.rs:46-56` | 6 (`shop/src/pages.rs:60,66`, `licenses/src/pages.rs:22,28`, `journeys/src/pages.rs:28,34`) |
| `CatalogEntry` (TypeScript, props as prose) | `web/dashboard/src/lib/components/catalog.ts:53-84` | 23 entries on `dev` (16 more on PR #645) |
| `EntityDescription` with its own field kinds | `web/dashboard/src/lib/components/patterns/types.ts:18-53`, built by `web/dashboard/src/routes/daftar/describe.ts:24` | `FieldKind` (7 kinds, `types.ts:18`) parallel to `x-widget` (17 widgets, `web/dashboard/src/lib/SchemaForm.svelte:66-83`) |

Side tables keyed by type, outside the definition: which props are translatable, `SPECS` (`crates/core/src/site/translatable.rs:18-36`); the sample props, `crates/core/src/site/fixtures.json`.

The `x-` vocabulary these share is not written down anywhere in code; the descriptor spec counted it (`x-label` 416 uses, `x-widget` 174, …) and found a misspelt keyword fails nothing.

**Verdict: primitive.** Seven formats, two side tables. It also absorbs:
- **Composition** (candidate 5): a saved composition is a Definition whose body is a Node tree instead of a template.
- **Guarantee** at save time (candidate 10): a Definition declares its checks; `Entity::check` already runs them.
- **Text that can be translated** (candidate 12): a keyword (`x-translatable`) instead of `SPECS`.

- **What it is.** One description of a type, in JSON Schema plus a closed `x-` vocabulary, read by the editor, the agent, the gallery and the tests.
- **Signature sketch.**
  ```rust
  pub struct Def { pub type_: String, pub label: String, pub hint: String, pub description: String,
                   pub schema: Value /* JSON Schema + x- */, pub variants: Vec<VariantDef>,
                   pub accepts: Vec<String> /* child types */, pub region: Region,
                   pub body: Body /* Template(path) | Tree(Node) | Leaf(server logic) */,
                   pub fixtures: Vec<Value>, pub version: u32 }
  pub const VOCABULARY: &[Keyword];      // keyword, target, value type, meaning
  pub fn check_schema(s: &Value) -> Vec<(String, String)>;   // unknown or mistyped keyword
  ```
- **Lives in:** `crates/core` (the vocabulary and the check). The descriptor spec put the vocabulary in `server` to stay outside the line budget; under the founder's rule it belongs where the schemas are served from, which is the kernel. Decision U2.
- **Consumers at entry:** `BlockDef` (page blocks) and the entity and settings schemas (the dashboard's `SchemaForm`); both already are JSON Schema plus `x-`. `CatalogEntry` is the third, when it gains a `schema`.
- **Replaces:** `SPECS`; `fixtures.json` as a side file; `EntityField` kinds; the prose props of `CatalogEntry`; the base of the RFC's stage 1 (catalogue out).
- **Kernel lines, rough:** about +200 (vocabulary, check, `Body`), about −30 (`SPECS`). Moving the catalogue out (RFC stage 1) is a separate −890.
- **Done when:** one table lists every `x-` keyword; the boot check refuses an unknown one; blocks, entities and settings pass it; a composition can be saved as a Definition with a tree body and the picker lists it beside the blocks.

### 5. Composition

As data, a named subtree with slots: **not found.** Pack pages (`packs/*/pack.json`, 41 pages) are saved trees, but they are seed content, not named, not reusable and without slots. As code the idea is everywhere: the 39 variants in 19 template files; the dashboard patterns `ListDetail`, `EntityForm`, `ReportPanel` (`web/dashboard/src/lib/components/patterns/`); the storefront package (5 block templates and 3 shop templates replacing the engine's, `themes/storefront/blocks`, `themes/storefront/shop`). Draft: Studio's `Content::Template { template, slots }` (`lib.rs:109-114` on PR #644).

**Verdict: not a primitive.** Part of Definition (`body: Tree`). Zero data occurrences, so there is nothing to extract yet; the RFC's §5.7 is the design.

The word "slot" means four different things today: where a block may go (`Slot { Page, Header, Footer }`, `blocks.rs:38-47`), the chrome's places (`chrome.rs:1-6`), a component's snippet props (`CatalogEntry.slots`, `catalog.ts:67-68`), and named text holes in a template (Studio, `lib.rs:113`). Decision U8.

### 6. Binding

A visible thing reads business data in five separate ways on public pages and three in the dashboard:

| Mechanism | Where | Consumers |
|---|---|---|
| `posts` block, special-cased by type name | `crates/server/src/public.rs:687-708` (load), `public.rs:612` (`if block.type_ == "posts"`) | the `posts` block |
| `booking` block, special-cased by type name | `public.rs:709-718`, `crates/server/src/booking.rs:318` (`block_view`) | the `booking` block; its view also depends on the visitor's form state |
| `BlockLoader` for module blocks | `blocks.rs:104-107`, run by `public.rs:525-564` with a 2-second limit on a read-only snapshot | 1: `shop_products` (`shop/src/block.rs:51`) |
| `PublicPage` `Loader` for module pages | `public_page.rs:36`, run by `crates/server/src/module_pages.rs:159-163` on the read-only pool | 6 pages |
| The automatic menu | `public.rs:447` (`nav_pages`), used at `public.rs:249` | the header |
| Dashboard: shape-driven report data | `web/dashboard/src/lib/components/patterns/ReportPanel.data.ts:37-73` (`scalar`, `series`, `ranking` decide the view) | 8 Bazdid screens (`web/dashboard/src/routes/bazdid/*`) |
| Dashboard: table loaders | `web/dashboard/src/lib/components/data/table.ts:37`, `patterns/types.ts:56-61` | `ListDetail` in Daftar and `/e/[type]` |
| Dashboard: `DataContract` | `catalog.ts:26-32` | 15 entries, prose only; nothing reads it at run time |

**Verdict: primitive.**

- **What it is.** A node names a read source and its arguments; the kernel runs the read on the read-only snapshot, with a time limit, and hands the result to the node in one of four shapes (`scalar`, `series`, `ranking`, `records`). Repeating a child over `records` is part of it.
- **Signature sketch.**
  ```rust
  pub struct SourceDecl { pub name: &'static str, pub shape: Shape, pub args: Value /* schema */,
                          pub read: for<'a> fn(&'a mut Read, &'a Value) -> PageFuture<'a> }
  // module: m.source(SourceDecl { name: "posts.latest", shape: Shape::Records, .. })
  // node:   { "type": "list", "props": { "source": "posts.latest", "args": { "count": 3 } }, "children": [ … ] }
  ```
- **Lives in:** `crates/core` (beside `module_db::Read` and `public_page`), declared through the SDK.
- **Consumers at entry:** the `posts` block (moved off its special case) and `shop_products` (its loader becomes a source). Both real.
- **Replaces:** the two `if block.type_ == …` cases in `public.rs`; `BlockLoader` becomes the general form; module page loaders can name sources too.
- **Kernel lines, rough:** about +120.
- **Done when:** `render_block` names no block type; `posts` and `shop_products` load through sources; a dashboard `ReportPanel` can be fed by the same source by name.

Booking stays a leaf for now: its view is a function of the visitor's choices, so it is Binding and Action at once.

### 7. Action

A visible thing runs a named command and shows its errors in three separate ways:

| Mechanism | Where | Error display |
|---|---|---|
| Intake: the form block's `target` prop (`blocks.rs:321-322`) and a module page's `intake` (`public_page.rs:55`), both through `run_intake` (`crates/server/src/forms.rs:354-374`; `module_pages.rs:202-248`) | `<target>.intake` as an anonymous visitor | `forms.rs:250` (`field_errors`), messages from `forms.rs:236` (`field_message_in`) |
| Booking | hard-wired routes `booking.rs:88`, `hold` `booking.rs:690`, `confirm` `booking.rs:1041` | its own mapper `booking.rs:675`, same messages |
| Dashboard `EntityForm` | command names in `EntityCommands` (`patterns/types.ts:32-39`), run by `CommandRunner` (`types.ts:63`) through `POST /v1/commands/{name}` (`web/dashboard/src/lib/api/commands.ts:4`) | `patterns/errors.ts` (`PATTERN_ERRORS`) |

The error-message table is written twice: `forms.rs:234-235` says Persian "mirrors the dashboard's `fieldMessage`" (`web/dashboard/src/lib/messages`). `OperationContract` (`catalog.ts:43-51`) describes commands and errors in prose in 2 entries; nothing runs from it. Beyond these, 10 dashboard files call `runCommand` and 13 API modules call REST endpoints by hand (`web/dashboard/src/lib/api/*`).

**The command bar runs no command.** It is navigation: `{label, href, section}` built from the menu (`web/dashboard/src/lib/components/frame/commands.ts:3-10`).

**Verdict: primitive, thin.** Most of the weight is already in the kernel's command door; what is missing is one declaration on the node and one error table.

- **What it is.** A node declares the command it runs, how its fields map to the command's input, and the codes it can show; the error-to-field mapping and messages are shared.
- **Signature sketch.**
  ```rust
  pub struct ActionDecl { pub command: String, pub input: BTreeMap<String, String> /* field -> pointer */,
                          pub on_ok: OnOk /* message | redirect | rerender */ }
  pub fn field_errors(e: &FieldErrors, fields: &[String], lang: Lang) -> BTreeMap<String, String>;
  ```
- **Lives in:** `crates/core` (beside `command.rs`). A person's action goes through `Commands::run`; an agent's through `Commands::submit` (AI program primitive 3).
- **Consumers at entry:** the form block and `EntityForm`. Both real.
- **Replaces:** the two `field_errors`; the second copy of the message table; `OperationContract` prose.
- **Kernel lines, rough:** about +80.
- **Done when:** the form block, a module page and `EntityForm` declare their command the same way; one error table serves the public site and the dashboard.

### 8. Change

Edits to the page tree are written twice, as two different op sets:

| Op set | Where | Ops |
|---|---|---|
| Server, used by the agent's changesets | `crates/core/src/site/edit.rs:56` (`set_block`), `edit.rs:85` (`add_block`); replayed by the simulation `crates/core/src/changeset.rs:716-735` | `set_block`, `add_block`, plus whole-page `update` and `create` (`changeset.rs:35-40`). **No move, no remove, no section ops** |
| Dashboard page editor, client side | `web/dashboard/src/lib/widgets/Blocks.svelte:30-92` | `setBand`, `setVariant`, `addSection`, `removeSection`, `addBlock`, `removeBlock`, `move`, drag; then the whole page is saved through `page.update` |

So a person and the agent edit the same tree with different vocabularies, and the server never sees the person's edit as ops.

Draft and preview, separately:
- changesets: `Simulation` (`changeset.rs:82-100`), preview route `crates/server/src/api/changesets.rs:28`, approval `changeset.rs:869`;
- theme and site drafts: `POST /v1/theme/preview` (`crates/server/src/api/theme.rs:36,152`), rendered by `render_page_drafts` (`public.rs:665`), shown by `web/dashboard/src/routes/settings/HeaderPreview.svelte`.

Draft, not counted: Studio's 11 ops applied as a whole (`crates/modules/studio/src/edit.rs:20-75,134` on PR #644); `ProposalPreview.svelte` on #653; the RFC's 10 tree ops (§5.10).

A changeset op is `{command, input}` (`changeset.rs:53-58`): the same thing the AI program's Proposal pins (a command and a hash of its input).

**Verdict: primitive, narrowed.** The tree ops are a primitive (two op sets on one tree). The queue, the approver and the expiry are Proposal; they are not defined twice.

- **What it is.** Pure operations on a Node tree, validated once at the end, one list of ops per change.
- **Signature sketch.**
  ```rust
  pub enum TreeOp { Insert { parent: String, at: usize, node: Node }, Remove { id: String },
                    Move { id: String, parent: String, at: usize }, Wrap { ids: Vec<String>, with: Node },
                    Unwrap { id: String }, SetProps { id: String, patch: Value },
                    SetStyle { id: String, patch: Value }, SetVariant { id: String, variant: Option<String> } }
  pub fn apply(tree: &Node, ops: &[TreeOp]) -> Result<Node, FieldErrors>;   // pure, checked as a whole
  ```
- **Lives in:** `crates/core/src/site` (replaces `edit.rs`).
- **Consumers at entry:** the agent's changesets and the dashboard page editor. Both real.
- **Replaces:** `edit.rs`; the client-only ops in `Blocks.svelte`; whole-page saves from the editor.
- **Kernel lines, rough:** about +150, about −120 (`edit.rs` is 218 lines).
- **Done when:** the dashboard editor sends ops, not a whole page; the agent has the same ops including move and remove; a changeset is a list of these ops and is listed as one item in the Proposal inbox.

### 9. Render target

Only one renderer reads a stored tree: MiniJinja (`crates/server/src/render.rs`), for public pages, module pages, the chrome and every preview. The dashboard does not render pages; it shows the server's HTML in a sandboxed frame (`web/dashboard/src/routes/settings/PreviewFrame.svelte:45-52`). **No image renderer exists in code**: image handling is upload re-encoding (`crates/core/src/storage/media.rs`); the render service is a spec (`2026-12-17-render-service-design.md`). Studio export is not built (Studio spec §7). The `seo` module edits finished HTML (`crates/server/src/seo.rs:199-218`); that is a filter, not a renderer. The agent's `read__page` tool (`crates/core/src/agent/turn.rs:255-258`) and the translation walker are projections of the tree, counted under Node.

**Verdict: not a primitive.** One occurrence. Keep the door open: when Studio stills are rendered from a tree, that is the second consumer.

### 10. Guarantee

| Check | When | Where |
|---|---|---|
| Ids, block type, variant, props schema, alt text | save | `Page::check` `page.rs:151-200`; `missing_alt` `blocks.rs:987-1013` |
| Contrast | save (theme) | `Check`, `Refusal` `theme/derive.rs:95-150`; refused at `site/theme.rs:356` and `api/theme.rs:75` |
| Module block shape | boot | `blocks.rs:141-184` |
| Accessibility (axe) | test | 17 Playwright specs (`web/dashboard/e2e`, `web/dashboard/e2e-site`) |
| No raw colour or size | test, dashboard only | `web/dashboard/scripts/style-lint.mjs`; no theme file is covered |
| Script budget | test | `crates/server/tests/public.rs:263`; no block adds script `crates/server/tests/blocks_catalogue.rs:178` |
| Any check on a rendered page at publish | **not found** | |

**Verdict: not a new primitive.** The save-time half is `Entity::check` (already kernel) plus what a Definition declares; the contrast half belongs to Scale. The publish-time half has no occurrence, so it is a feature to design, not an extraction. Studio's `validate` (`crates/modules/studio/src/validate.rs` on PR #644) is the same shape and draft.

### 11. Motion

Per site, motion is three numbers chosen by one enum (`derive.rs:592-599`: `fast`, `base`, `distance`). Reduced motion is handled in 8 places: `derive.rs:771`, `themes/default/base.html:237`, `themes/storefront/css/look.css:132`, `web/dashboard/src/lib/components/kit.css:17`, `Button.svelte:104`, `Skeleton.svelte:38`, `patterns/Lesson.svelte:17`, `routes/bazdid/live/+page.svelte:147`. `CatalogEntry.motion` is prose (`catalog.ts:77-78`). The Studio timeline (`time.rs` on PR #644) is time in content, not motion of an interface.

**Verdict: not a primitive.** Motion steps are part of Scale; honouring reduced motion is a check (Guarantee) on the emitted CSS.

### 12. Text that can be translated (not in the brief)

Four separate places decide which text is translatable or how it is worded: `SPECS` (`translatable.rs:18-36`, per block type), module wording tables (`ModuleBuilder::wording`, `module.rs:199`; `crates/server/src/wording.rs:9`), the dashboard's bilingual messages (`web/dashboard/src/lib/messages/*`, `i18n.ts`), and the lessons that restate the block list in their own words (`web/dashboard/src/lib/lessons/blocks.ts`).

**Verdict: not a primitive.** `x-translatable` on a field of a Definition replaces `SPECS`; the wording tables stay data.

### 13. Navigation (not in the brief)

Two models: the site menu (`MenuItem`, `chrome.rs:37-48`, or automatic from `nav_pages`) and the dashboard menu (`MenuDecl`, `web/dashboard/src/lib/menu.ts:61`, from 19 `routes/**/menu.ts` files, also feeding the command bar).

**Verdict: not a primitive.** A menu is a node that repeats over a Binding (pages, or menu entries).

## (c) What is not a primitive

Data on top of the six:

- **Blocks** are Definitions with a template body (14 of 19) or a leaf body with server logic (`form`, `booking`, `posts`, `header`, `footer`).
- **Variants** are Definitions at a version (the RFC's composition versioning).
- **Compositions** are Definitions with a tree body.
- **Looks** are named sets of Scale values plus a motif.
- **Themes and theme packages** are Scales, compositions and, for what typed data cannot say, the fenced hatch.
- **Packs** are seed data: pages as Node trees, settings, records. Today they use almost none of the range: 8 packs, 41 pages, 85 blocks, **0 blocks with a variant, 0 of 84 sections with a band or a spacing**, 7 of 17 page block types.
- **Dashboard patterns** (`ListDetail`, `EntityForm`, `ReportPanel`) are compositions written in Svelte; they stay code until a second renderer or a data-built screen needs them as data.
- **Menus** are nodes over a Binding.

## (d) One vocabulary with the AI program

| UI primitive | Sibling among the seven | What both must share, so nothing is defined twice |
|---|---|---|
| Change | Proposal (3) | A change is a list of `TreeOp` inside one proposal. The proposal pins the command and the hash of its input; for a page the input is the op list. Changesets stay previewable batches (P3 default) and list in the same inbox |
| Action | `Commands::submit` (3), Delegated actor (5) | A node's action names a command. A person's click goes through `Commands::run`; the agent's through `submit`. Error codes and their messages are one table for both |
| Binding | Read projection (6) | A source has a name, a shape and an argument schema. A generated `<type>.find {where, limit}` is a source with shape `records`; a page node and an agent tool call the same thing |
| Definition | Read projection (6), AI gate (7) | Field-level facts live once on the record's Definition. `AGENT_FIELDS` should be an `x-` keyword (`x-agent`) beside `x-translatable` and `x-permission`, not a second list beside `INTAKE_FIELDS`. The AI gate's sensitivity labels read the same place |
| Node | Run (4) | When the chat assistant becomes a run (stage 6), its page tools read and edit Nodes through `walk`, `find` and `TreeOp`, not page JSON |
| Scale | none | |
| (Guarantee, not a primitive) | Proposal (3) | Checks run in a proposal's simulation before a person sees it |
| (none) | Job (1), Subscription (2) | A scheduled publish or "re-check every page after a theme change" would be a job; not needed now |

## (e) Against the RFC's stages

| RFC stage | Effect of this inventory |
|---|---|
| Now (packs refreshed, typefaces) | Unchanged. Data on top; it needs no primitive |
| 0. Fenced hatch | Unchanged. A module, not a primitive; it can move later without blocking anything |
| 1. Catalogue out | **Reordered and widened.** It becomes the Definition primitive: the `x-` vocabulary and its check, `translatable` as a keyword, and the catalogue registration path. The −890 lines of catalogue move in the same stage |
| 2. Primitives and compositions | **Split in four.** Node (tree, walker, reader of both shapes), Change (tree ops for both editors), Scale (site scales, looks as data, breakpoint tokens), and compositions as Definitions with a tree body. Style rides on Node |
| 3. Breakpoints, motion, islands | **Absorbed.** Breakpoints and motion go to Scale; islands are a Definition flag |
| (not in the RFC) | **Binding and Action are missing from the RFC.** Without them a tree can arrange text and images but cannot show business data or run a command except through the five leaf blocks, which is the boundary the founder asked to remove |

## (f) Decisions for the founder

The first option is the default.

| # | Question | Options |
|---|---|---|
| U1 | The UI program's list | **(a)** six primitives: Node, Scale, Definition, Binding, Action, Change; Style, Composition, Guarantee, Motion, Render target as parts or data. (b) The brief's eleven. (c) The RFC's stages as they are |
| U2 | Where the `x-` vocabulary lives | **(a)** the kernel, beside the schemas it serves. (b) `server`, as the descriptor spec proposed, outside the line budget |
| U3 | Order | **(a)** Definition first (it carries the RFC's stage 1), then Node with Change, then Scale, then Binding and Action. (b) Node first. (c) The RFC's order |
| U4 | Change and Proposal | **(a)** keep the AI program's P3 default (changesets stay a separate previewable batch in the same inbox); the op list is the shared format. (b) Rebuild changesets on proposals now |
| U5 | Style | **(a)** a field of Node with keys from a Definition vocabulary and values from Scale; no primitive of its own. (b) Its own primitive |
| U6 | Studio | **(a)** Studio keeps its own `Item` and positioned layout but takes the Definition vocabulary, the op naming and the slot format. (b) Studio is rebuilt on Node |
| U7 | Render target | **(a)** not now; a render port when Studio stills are rendered from a tree. (b) Design it now |
| U8 | The word "slot" | **(a)** "region" for where a block may go (today's `Slot`), "slot" only for a named hole a composition or template exposes. (b) Leave it |
| U9 | The dashboard's own descriptions | **(a)** `EntityDescription` and `CatalogEntry` take a JSON Schema from the Definition; `FieldKind` and prose props go. (b) Keep both formats with a test that compares them |

## (g) What is not hidden

- **Cost.** Six primitives, most with a kernel pull request behind the `core-change` label. Rough kernel lines: Node +210, Scale +150 −100, Definition +200 −30, Binding +120, Action +80, Change +150 −120: about +910 and −250 before the catalogue leaves (−890). Estimates only; the measured number goes in each pull request.
- **Two consumers is tight for Action and Binding.** Action's form block and module page intake already share `run_intake`, so I count them as one mechanism; the two consumers named at entry are the form block and `EntityForm`, one public and one in the dashboard. Binding's module loader has exactly one module consumer (`shop_products`).
- **Style and Composition are new design**, not extractions. This record says so instead of stretching the evidence.
- **The dashboard and the public site do not share a renderer, and this inventory does not propose one.** One document model, not one renderer.
- **Counts are by `grep`.** Raw-size counts include any `px`, `rem`, `em`, `vw`, `vh` literal, inside comments too. Walkers were counted in non-test files only.

Could not determine:
- Whether the storefront package or the theme override directory runs on any production site (code only; the RFC left this open too).
- How the conversation-first editor (#653) edits the page: read by file list only.
- The full content of the 17 axe specs, so which screens and public pages they cover.
- `booking.rs` past `block_view` and the hold handler; whether booking's view could be a Binding without the form state.
- The agent's prompt: whether it reads `x-blocks` from the page schema or another list.

## (h) Where the code contradicted the brief

1. PR #652 (page-model RFC) is **not a draft** (`isDraft: false`). The brief calls it a draft. Its state was not changed.
2. `SchemaForm` is at `web/dashboard/src/lib/SchemaForm.svelte`, not under `components`; its repeater is the `items` widget (`widgets/Items.svelte`), chosen at `SchemaForm.svelte:95`.
3. The command bar runs no commands (`frame/commands.ts:3-10`): it is navigation.
4. There is no image renderer and no Studio export in code.
5. `EntityDescription` is a Definition, not a Node.
6. The server's tree edits and the changeset are not two op sets: the changeset replays `edit.rs`. The second op set is the dashboard editor's.
7. Only one module block exists (`shop_products`), so `BlockLoader` has one consumer.
8. The Studio timeline is on draft PR #644 only.
9. `themes/storefront/css` holds `look.css` only; the storefront's tokens are named in `theme.toml` and set by each site overlay, which is not in the repository.
10. Packs use no variant, band or spacing at all, which is lower than the brief's framing of pack manifests as a source of node data.
