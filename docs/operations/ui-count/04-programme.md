# The interface primitives programme (#670): where it really stands (part 4 of 10)

1. **Everything planned as a stage is merged**: 15 pull requests for stages 1 to 6 and two follow-ups (full width, steps on a node). No stage is waiting on a branch. The programme did not lose work on 23 December: what stopped is what each plan wrote under "What waits".
2. **A dashboard screen can already be drawn from data, but only by the server's own code.** One real screen is (`operator-home`, for the control room). Two more (visit overview, data table) have finished documents whose switches are off, so nobody sees them.
3. **For "a module's page is drawn from data", six things are missing or half done:** a module cannot declare a view; it cannot declare a dashboard read; each read also needs hand-written dashboard code; the list of screen documents is fixed in the dashboard; a document cannot carry an action; a tree reads for itself, but without a shared request or a retry.
4. **I found no other waiting item that blocks those six**, and none of the nine open requests or the `codex/ui-views-finalize` branch contains any of them. The nine are about looks and page content.
5. **Not checked:** nothing was compiled and no test was run. "Merged" means the commit is in the base and the named code is there, not that it was seen working.

Base: `train/v0.18.37` at `a76d408cc`. "A module's page" is read here as a screen of a module inside the dashboard; a module's public page is a separate row (4-g). "Needed" is my reading, for F and the founder to correct.

## What was read and what was run

Read: the map, the stage 1 to 6 plans (for stages 1 to 5: status, "not in this stage", "what waits" and "what is not hidden", not every task), the stage 6 index and its four parts (same), ADR 0046, 0047, 0670 screens, 0670 answers, 0670 full width, 0670 steps, 0804, the nine requests' descriptions, and the code lines cited below. ADR 0032 to 0045 were not read in full.

| Number | Command |
|---|---|
| 17 pull requests merged | `gh api repos/mbaneshi/karbaft/pulls/N --jq '.merged_at,.merge_commit_sha'` for the 17 numbers in the table; each commit then checked with `git merge-base --is-ancestor SHA a76d408cc` |
| 15 view descriptions | `git ls-tree --name-only a76d408cc crates/server/src/views/ \| wc -l` |
| 7 dashboard reads, all declared by the server | `git show a76d408cc:crates/server/src/views.rs \| grep -c 'route: "'`; `git grep -n 'view::register' a76d408cc -- 'crates/*/src' 'crates/modules/*/src'` |
| 3 screen documents, 2 with a switch, both off | `git show a76d408cc:web/dashboard/src/lib/screens/index.ts \| sed -n 56,70p` |
| 68 dashboard pages, 3 of which use `ViewTree` for a real screen | `git ls-tree -r --name-only a76d408cc web/dashboard/src/routes \| grep -c '+page.svelte$'`; `git grep -l ViewTree a76d408cc -- web/dashboard/src/routes` (4 files; one is the gallery) |
| Commits behind and ahead | `git rev-list --left-right --count a76d408cc...HEAD_OF_REQUEST` |
| Conflicts | `git merge-tree --write-tree --name-only a76d408cc HEAD_OF_REQUEST \| grep -c ^CONFLICT` |

A "not started" row rests on a search that found nothing, plus the place where the thing would be.

## The table

70 rows: 24 merged, 11 half, 35 not started. 12 are needed for a module's page: 5 merged, 3 half, 4 not started (counted from the rows by a script; a row that joins several small items counts once).

### Stages and parts

| # | Item | Written in | State | Proof in the code | Branch or draft left | Needed for a module's page from data |
|---|---|---|---|---|---|---|
| 1 | Definition: one checked description of a type | stage 1 plan | merged `8a0162c8` (#679) | `crates/core/src/definition.rs:49`, `:298` | none open; `feat/ui-definition` merged by squash | yes: a view is a Definition |
| 1b/5a | The block catalogue leaves the kernel | stage 5a plan | merged `c21fabe7` (#706) | `crates/modules/blocks/src/lib.rs:408` | none open | no: page blocks only |
| 2a | Node: one envelope | stage 2 plan | merged `9a2c7f1b` (#683) | `crates/core/src/site/node.rs:33`, `:307` | none open | yes: a screen is a Node tree |
| 2b | Change: one list of operations | stage 2 plan | merged `a8b842bc` (#687) | `crates/core/src/site/change.rs:27`, `:920` | none open | no: only for editing a document |
| 3a | Scale: design values as steps | stage 3 plan | merged `57118c72` (#689) | `crates/core/src/theme/scale.rs:413` | none open | no: public site only |
| 3b | A site's own step values; style on blocks | stage 3 plan | merged `dc5f600f` (#695) | `crates/core/src/site/node.rs:74` | none open | no: views refuse style |
| 4a | Binding: public sources | stage 4 plan | merged `4a794cc4` (#699) | `crates/core/src/site/source.rs:90`, `crates/core/src/module.rs:256` | none open | yes: a view repeats over a source through it |
| 4b | Action: a form's command as data | stage 4 plan | merged `3cf1bb19` (#704) | `crates/core/src/site/action.rs:17` | none open | no: it covers public forms; see 6b2-c |
| 5b-1 | Layout blocks | stage 5b plan | merged `b89d3a91` (#709) | `crates/modules/blocks/src/layout.rs:98` | none open | no: views have their own layout types |
| 5b-2 | The page builder's switch and outline | stage 5b plan | merged `1aa48500` (#710) | `crates/core/src/settings/layout.rs:20` (default off) | none open | no: page editor |
| 5c | Reusable pieces | stage 5c plan | merged `b5c1c347` (#711), rest in `18bca66d` (#722) | `crates/core/src/site/library.rs:445` | none open | no: views hold no pieces |
| 5d | Eight blocks as pieces; packs on pieces | stage 5d plan | merged `18bca66d` (#722) | `crates/modules/blocks/src/lib.rs:26` | none open | no |
| 5e | The proof site | stage 5e plan | merged `18bca66d` (#722) | `docs/adr/0045-the-proof-site.md:1` (record only; the proof was not re-run) | none open | no |
| 6a | Motion as data | stage 6a plan, ADR 0046 | merged `c4feb460` (#750) | `crates/core/src/site/node.rs:150`, `crates/server/src/style.rs:249` | none open | no |
| 6b-1 | Views: one catalogue, one check, one renderer | stage 6b-1 plan, ADR 0047 | merged `c4feb460` (#750) | `crates/core/src/view.rs:185`, `:408` | `codex/ui-views-finalize`, see below | yes: this is the base of it |
| 6b-2 | Two screens as documents | stage 6b-2 plan, 0670 screens | half: merged `5dd06b4e` (#780), both switches off | `web/dashboard/src/lib/screens/index.ts:68`, `:69` | none open | yes: this is the document format |
| 6b-3 | The assistant answers with a view | stage 6b-3 plan, 0670 answers | merged `d54d7a2e` (#805) | `crates/core/src/agent/answer.rs:285`, `web/dashboard/src/lib/components/patterns/Conversation.svelte:393` | none open | no: a reply is not a page |
| G1 | Full-width section | 0670 full width | merged `d8d4e992` (#798) | `crates/core/src/theme/scale.rs:82` | none open | no |
| P1 | Text size, palette and ground on a node | 0670 steps | merged `d358ad8d` (#869); the record still says "proposed" | `crates/core/src/site/node.rs:152` | none open | no |

### Waiting items on the way to a module's page

| # | Item | Written in | State | Proof in the code | Branch or draft left | Needed for a module's page from data |
|---|---|---|---|---|---|---|
| 6b1-a | A module declares its own view (`ModuleBuilder::view`) | ADR 0047, waits | not started | builder has `block` and `source` only: `crates/core/src/module.rs:250`, `:256`; the server registers all: `crates/server/src/views.rs:156` | none found | yes: today a module cannot bring a view |
| new-1 | A module declares its own dashboard read | not written as waiting; found in the code | not started | only caller of `register_read`: `crates/server/src/views.rs:150` | none found | yes: its page has nothing to read otherwise |
| new-2 | A read that works without hand-written dashboard code | not written as waiting; found in the code | not started | one entry or branch per read: `web/dashboard/src/lib/view/apiReads.ts:46`, `:105`, `:112` | none found | yes: each new read needs a dashboard change |
| new-3 | A screen document that comes from a module | not written as waiting; found in the code | not started | fixed list: `web/dashboard/src/lib/screens/index.ts:30`, `:56` | none found | yes: the dashboard must know the page by name |
| 6b2-a | The tree reads for itself: own waiting and failed state, one request for several views, retry, whole-screen empty state | 0670 screens, waits | half: each block reads and shows its own failure on the operator home; the reply frame loads once for its views | `web/dashboard/src/routes/control/OperatorHome.svelte:75`, `web/dashboard/src/lib/view/ViewNode.svelte:72`, `web/dashboard/src/lib/view/AnswerView.svelte:82` | none found | yes: otherwise a route must be written for each page |
| 6b2-c | An action (`on`) in a screen document | 0670 screens and ADR 0804, wait | half: the check refuses it; the operator home gets a row button from its route, not from data | `crates/core/src/view.rs:488`, `web/dashboard/src/lib/view/rowActions.ts:4` | none found | yes for a page that acts; a read-only page does not need it |

### Other waiting items

| # | Item | Written in | State | Proof in the code | Branch or draft left | Needed for a module's page from data |
|---|---|---|---|---|---|---|
| 1-a | Settings groups, module public pages and all dashboard entries as Definitions | stage 1 plan | half: composable dashboard entries joined in 6b-1 | `crates/core/src/definition.rs:266` | none found | no: views already are |
| 1-b | `x-permission`, `x-pattern`, `x-shape`, `x-command` | stage 1 plan | not started | absent from `crates/core/src/definition.rs:49` | none found | no: no reader of them exists |
| 1-c | A migration hook for a Definition at version 2 | stage 1 plan, map | not started: only settings have one | `crates/core/src/settings/mod.rs:39` | none found | no: no view is at version 2 |
| 1-d | `x-agent` (listed as waiting for the AI programme) | stage 1 plan | merged since | `crates/core/src/definition.rs:75`, `crates/core/src/entity/agent_read.rs:101` | none | no: it serves the assistant |
| 2-a | Remove `page.set_block` and `page.add_block` after one release | stage 2 plan | not started: both are still there | `crates/core/src/site/change.rs:950`, `:969` | none found | no: clean-up |
| 2-b | A page changeset in the inbox | stage 2 plan | merged since | `crates/core/src/changeset.rs:1255` | none | no |
| 2-c | Header, footer and menu as editable nodes | stage 2 and stage 5 plans | half: flat settings, turned into a Node to draw | `crates/core/src/site/chrome.rs:58`, `:130` | #986 adds footer settings, not nodes | no: public site |
| 3-a | Per-screen values; padding, radius on a container | stage 3 plan | merged since | `crates/core/src/site/node.rs:107`, `:110` | none | no |
| 3-b | Shadow as a step | stage 3 plan (founder's decision) | half: only on a draft | no shadow key among `crates/core/src/site/node.rs:68` to `:134` | #1007 | no |
| 3-c | A site's scales saved as a named look | stage 3 plan | not started | looks are one built-in list: `crates/core/src/theme/scale.rs:431` | none found | no |
| 3-d | Raw values and raw HTML behind a fence | stage 3 and stage 5 plans | not started | style takes named steps only: `crates/core/src/site/node.rs:68` | none found | no |
| 4-a | Repeated children, item paths, a bound layout block | stage 4 plan | merged since (5c) | `crates/core/src/site/expand.rs:280` | none | yes: a list on a page is a repeat |
| 4-b | Booking as a source and an action | stage 4 plan (B6) | half: services are a source; the page still names the block | `crates/server/src/public.rs:1191`, `crates/modules/appointments/src/block.rs:148` | none found | no: public page |
| 4-c | The `press` event; form fields as nodes | stage 4 plan | not started | the only event is a form's submit: `crates/core/src/site/action.rs:17` | shape note only, #840 | no: public site; the dashboard side is 6b2-c |
| 4-d | `EntityForm` declares its command as data; old contract types go | stage 4 plan | not started | `web/dashboard/src/lib/components/patterns/EntityForm.svelte:82`, `web/dashboard/src/lib/components/catalog.ts:83` | none found | no: the form already runs the record's own commands |
| 4-e | A one-comparison condition in data | map, stage 4 plan | not started | only the path rule has a test: `crates/core/tests/action.rs:119` | none found | no |
| 4-f | Series and ranking shapes for reads | map, stage 4 plan | not started | two shapes: `crates/core/src/view.rs:109` | none found | no: a scalar read can carry a series, as visits do |
| 4-g | Module public pages and the menu reading named sources | stage 4 plan | not started | `crates/server/src/module_pages.rs:3` | none found | no for a dashboard page; yes if F means public pages |
| 5-a | Record pages | stage 5 plan | half: a page can be made from a template, not one page per record | `crates/core/src/site/composition.rs:41` | none found | no: public site |
| 5-b | `gallery`, `faq`, `hours`, `contact` as pieces | stage 5 plan | not started: eight others are | `crates/modules/blocks/src/lib.rs:26` | none found | no |
| 5-c | A `video` block | stage 5 plan | not started | absent from `crates/modules/blocks/src/lib.rs:63` to `:369` | none found | no |
| 5-d | `/blog` and `/products` read a page document | stage 5 plan | not started: both are code | `crates/server/src/public.rs:34`, `crates/modules/shop/src/pages.rs:176` | none found | no: public pages |
| 5-e | A check of heading order and photo contrast when publishing | stage 5 plan | not started | no such check found in `crates/core/src` or `crates/server/src` | none found | no |
| 6a-a | `slide`, `stagger`, `exit` | ADR 0046, waits | not started | three entrances: `crates/core/src/theme/scale.rs:141` | #950 carries an earlier closed draft's sequence (#897), not these words | no |
| 6a-b | Section entrances; entrance length per site | ADR 0046, waits | not started | sections take no motion key: `crates/core/src/site/node.rs:138` | none found | no |
| 6a-c | Motion in packs | ADR 0046, waits | merged since, in five packs | `packs/dental/pack.json` (`git grep -cE '"(enter\|hover)"' a76d408cc -- packs`) | none | no |
| G1-a | Full-width image or grid; first section under a floating header; proof hero uses the step | 0670 full width, waits | not started | only a box does it: `docs/adr/0670-full-width-section.md:23` | none found | no |
| P1-a | A key that pins light or dark; a direction per blend; size on module blocks; header bar over a ground | 0670 steps, waits | not started | no such key found in `crates/core/src/site/theme.rs` or `crates/core/src/theme/palette.rs`; size is a leaf key: `crates/core/src/site/node.rs:152` | none found | no |
| 6b1-b | `bazdid.report` and the six report screens | ADR 0047 and 0670 screens, wait | not started | seven reads, no report: `crates/server/src/views.rs:37` | none found | no: visits are the server's own screens |
| 6b1-c | A repeat over data-table rows | ADR 0047, waits | not started | rows are consumed whole: `crates/core/src/view.rs:113` | none found | no: `list-detail` already shows a record table |
| 6b1-d | A money keyword, after which `fields` can go | ADR 0047, waits | half: `x-money` exists, `fields` is still there | `crates/core/src/definition.rs:76`, `web/dashboard/src/lib/components/patterns/types.ts:57` | none found | no: the schema form already draws money |
| 6b2-b | The record list `/e/[type]` and its editor as documents | 0670 screens, waits | not started | hand-written: `web/dashboard/src/routes/e/[type]/+page.svelte:12` | none found | no: it already works for any module's record |
| 6b2-d | A document the owner or the assistant edits | 0670 screens, waits | not started | documents are files in the build: `web/dashboard/src/lib/screens/index.ts:24` | none found | no: drawing comes before editing |
| 6b2-e | `label` on `view-stack` | 0670 screens, waits | not started as asked; `view-section` now gives a visible heading | `crates/server/src/views/view-section.json:1` | none found | no |
| 6b2-f | Word props marked in the Definition | 0670 screens, waits | not started | no `x-translatable` in `crates/server/src/views/` | none found | no: a test list does it today; it matters once modules bring words |
| 6b2-g | Turn the two switches on for everyone | 0670 screens, waits | not started; waits for the founder's look | `web/dashboard/src/lib/screens/index.ts:67` | none found | no: but it is the cheapest proof that the way works |
| 6b2-h | One view that names several reads | ADR 0804, waits | not started | one read per view: `crates/server/src/views/inbox-list.json:1` | none found | no: one type per read works, with repetition |
| 6b3-a | An action in the assistant's view | 0670 answers, waits | not started: refused; the door it waited for (`Proposals::submit`) now exists | `crates/core/src/agent/answer.rs:350`, `crates/core/src/proposal.rs:334` | none found | no |
| 6b3-b | `<type>.find` and report rows as dashboard reads | 0670 answers, waits | half: `find` exists for the assistant, not as a dashboard read | `crates/core/src/entity/agent_read.rs:245` | none found | no: `daftar.browse` reads record tables |
| 6b3-c | The three bare charts offered to the assistant | 0670 answers, waits | not started | absent from `crates/server/src/views_assistant.json` | none found | no |
| 6b3-d | Streaming | 0670 answers, waits | half: the rule is written, nothing calls it | `crates/core/src/view.rs:772` | none found | no |
| 6b3-e | A compact line form of the operations | 0670 answers, waits | not started; waits for a measurement | operations are JSON: `crates/core/src/view.rs:764` | none found | no |
| 6b3-f | Views in the page editor's conversation | 0670 answers, waits | not started | no `AnswerView` in `web/dashboard/src/lib/widgets/` | none found | no |
| 6b3-g | The view tools move with the assistant into a run | 0670 answers, waits | merged since `682539b8` (#1000) | `crates/engine/src/assistant/turn.rs:443` | none | no |
| 6b3-h | The offer shown in the gallery; types on a read's fields | stage 6b-3 plan, waits | not started | fields are names only: `crates/core/src/view.rs:126` | none found | no: but types would catch a wrong pairing in a module's page |

## The open requests and the codex branch

Verdicts on looks belong to the area "looks"; these rows only say what the programme would lose or gain.

| Item | What it is | Behind / ahead | Conflicts | Holds anything needed for a module's page |
|---|---|---|---|---|
| [#1013](https://github.com/mbaneshi/karbaft/pull/1013) (a badge element) | draft, looks | 1222 / 3 | 11 | no |
| [#1008](https://github.com/mbaneshi/karbaft/pull/1008) (letters filled with a blend, colour swatches) | draft, looks; contains the closed #920 and #926 | 1224 / 9 | 11 | no |
| [#1007](https://github.com/mbaneshi/karbaft/pull/1007) (a box's shadow, three hover effects) | draft, looks; the only work on 3-b | 1222 / 6 | 5 | no |
| [#986](https://github.com/mbaneshi/karbaft/pull/986) (a grouped footer) | draft, looks | 1362 / 1 | 3 | no |
| [#950](https://github.com/mbaneshi/karbaft/pull/950) (a line joining blocks) | draft, looks; contains #897, closed without merging | 1684 / 7 | 10 | no |
| [#912](https://github.com/mbaneshi/karbaft/pull/912) (six shape notes) | documents, open; its new notes are not in the base | 1636 / 4 | 0 | no |
| [#844](https://github.com/mbaneshi/karbaft/pull/844) (five sketches rebuilt as data) | research, draft; not in the base | 1752 / 1 | 0 | no |
| [#840](https://github.com/mbaneshi/karbaft/pull/840) (shapes of layout reach and motion) | documents, open; not in the base | 1740 / 1 | 0 | no |
| [#830](https://github.com/mbaneshi/karbaft/pull/830) (two sketches rebuilt as data) | research, draft; not in the base | 1784 / 2 | 0 | no |
| `codex/ui-views-finalize` | two review fixes on top of part 6b-1 (`b0831f85`, `b10a4011`) | 1955 / 192 | not measured | no: already covered, below |

`codex/ui-views-finalize`: the 192 commits are part 6b-1's own history, which was merged by squash; only two are its own (`git log origin/feat/ui-views..origin/codex/ui-views-finalize`). Three of their four changes to the program's code are in the base: a view root without props is refused (`crates/core/src/view.rs:423`), a failed read shows its message (`web/dashboard/src/lib/view/ViewNode.svelte:72`), and old options are cleared during a search (`web/dashboard/src/lib/widgets/Ref.svelte:46`). The fourth, taking `searchable` out of `list-detail`, is not: the base keeps it (`crates/server/src/views/list-detail.json:11`) and hands it on (`web/dashboard/src/lib/view/adapters.ts:77`). I did not judge which is right. Nothing else there needs keeping.

## Where the written plan and the code disagree

- The records of 6a, 6b-1 and 6b-3 still say the change needs the founder's `core-change` label; the label ended with FD-63.
- 0670 screens says "`apiReads` is still used by no screen". The operator home uses it (`web/dashboard/src/routes/control/OperatorHome.svelte:75`).
- ADR 0047 says "No screen anyone uses draws from a tree yet". The operator home does.
- ADR 0047 counts ten view descriptions; there are fifteen.
- The stage 1 plan's task boxes are all unticked although the stage is merged, so ticks are no proof in either direction.
