# UI expressiveness, packages 1 and 2: steps on a node, then a badge and a connector. Plan

**Goal.** A page can say four more things as data that a person and the assistant both write: how large a piece of text is (not only its heading level), which of the site's own colours or colour blends a section or a box is painted with, what the page's ground colour is, and two small drawn things: a badge, and a line that joins the children of a grid or a stack. Every value is a named step. No page, pack or assistant operation ever holds a raw size, colour or gradient. No page stored today renders differently.

**Where this comes from.** The research record `docs/research/2026-12-22-two-sketches-as-data.md` on the branch `claude/two-sketches-as-data` (the draft pull request #830 (two landing sketches rebuilt as data)): two hand-written landing sketches were rebuilt as packs with no engine change, and fifteen missing things were written down in order. A second audit of all seven sketches (not in the repository) regrouped them into packages and added four. This plan covers:

- **Part A, package 1, size and colour:** piece 3 (a type size on a node, used by 7 of 7 sketches), piece 2 (colour steps beyond the four bands, 7 of 7), item C of the second audit (a gradient as a surface step, 6 of 7), and one fact the record found in passing: how a block's style is read when one key in it is bad.
- **Part B, package 2, the small drawing vocabulary:** piece 4 (a `badge`, 6 of 7) and piece 5 (a `connector`, 6 of 7), with the tasks; and only the shape of two neighbours, piece 6 (a `list` with a marker per item) and piece 14 (an inline mark a look can draw).

Piece 1 (a safe vector asset kind and an `icon` block) is another session's work. This plan assumes its result: a leaf block `icon` in `crates/modules/blocks` with props `name` (one of the shared set in `design/icons/icons.json`) and `label`, and no size or colour of its own.

**Program:** #670 (UI primitives program). **Box:** engine (`karb`). **Status:** a plan with defaults; the decisions marked as the founder's wait for him.

**Code read:** `dev` at `5dc096b5`, reading only, nothing compiled. Every path in this document is relative to the repository root. Line numbers are of that commit.

**Intended place of this file in the repository:** `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md`.

## The two pull requests

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| A, steps on a node | `feat/ui-node-steps` | `dev` | Style key `size`; one more type step; the site's palette (six tones, three blends, the page ground); `surface` takes a palette step; a block's style is read key by key; the editor, the assistant, a back-out command, the browser proof | New only where an owner, a pack or the assistant writes a new step or a palette value. Nothing changes for any stored page or theme | Yes, about +470 lines. Needs the founder's `core-change` label |
| B, two new things on the page | `feat/ui-badge-connector` | `dev`, cut after Part A has merged | The `badge` block; Style key `connector` on `stack` and `grid`; their rules; the assistant's sentence; a back-out command; the browser proof | New only for a page that holds a badge or a connector | Yes, about +20 lines. Needs the founder's `core-change` label |

Each pull request body follows `.github/pull_request_template.md` (what and why, the box, how it was checked) and says `Part of #670` (the UI primitives program), not `Closes`.

**Order: A, then B.** The badge names steps Part A defines (`size`, a palette `surface`), and Part A carries the kernel rule that lets a leaf block declare a look key of its own. Part B's back-out is also safer after Part A: from Part A on, a binary that meets a style key it does not know keeps the block's other keys.

## Rules for whoever builds this

These are complete here; nothing else needs to be read to follow them.

1. **Kernel changes need the founder's `core-change` label.** No agent adds it, asks another agent to add it, or works around its absence. Open the pull request as a draft, report its number with a short description, and stop.
2. **Never merge.** No `gh pr merge`, no `gh pr update-branch`, no merging `dev` into a pushed branch. One session (`release-agent`) merges, one pull request at a time. If `dev` moved, say so in the pull request; do not catch up.
3. **The repository is public.** Commits, decision records and pull request text state what the product guarantees and which test proves it. They never describe a weakness, a missing check or a way around a check. If you find one, report it privately to the session that started you and leave it out of the repository.
4. **Kernel size.** The kernel has a size test (`crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`). The limit is the constant there plus every claim file under `crates/core/line-budget/`. Never edit the constant. Each pull request that changes `crates/core/src` adds exactly one file there, `670-<short-name>.txt`: comment lines starting with `#` that say why and give the count before and after, then one line holding the signed number. Measure with `find crates/core/src -name '*.rs' | xargs cat | wc -l` on the branch after any rebase and correct your own file if it changes. Tests live under `crates/core/tests/`, not inside `crates/core/src`, so they do not count.
5. **Snapshots first.** A snapshot of today's output is committed on the base alone, before any code moves, and is never refreshed afterwards unless this plan names the file and the reason. Goldens are written with `UPDATE_GOLDEN=1`, the dashboard's settings fixture with `UPDATE_FIXTURES=1`. A refresh this plan names is its own commit, with its diff read and pasted into the pull request. A diff in any other golden is a bug to fix.
6. **Before any push, each to the end:** `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo clippy --workspace --all-targets --locked --features cad -- -D warnings`; `cargo test --workspace --locked --no-fail-fast`; `cargo test -p karb-server --locked --no-default-features`; `cargo test -p karb-server --locked --no-default-features --features leads`; `cargo test -p karb-modules --locked --no-default-features`; `pnpm -C web/dashboard check`; `pnpm -C web/dashboard test`; `pnpm -C web/dashboard lint:styles`; `pnpm -C web/dashboard tokens:check`; then both browser suites, `pnpm -C web/dashboard e2e:docker` and `pnpm -C web/dashboard e2e:site:docker`. The server embeds the dashboard, so run `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before the first cargo command in a fresh checkout.
7. **Browser runs on a shared machine go one at a time.** Take the lock directory with `/bin/mkdir` and release it with `/bin/rmdir`, as one shell command: `until /bin/mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap '/bin/rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; /bin/rmdir ~/.local/share/karbaft-ops/e2e.lock`. A cloud session on its own machine needs no lock. New screenshot baselines are made in the Playwright container (`pnpm -C web/dashboard e2e:site:update`, each file deleted first) and only compare against themselves, so open a sample and look at it.
8. **The release image.** `deploy/Dockerfile` copies `crates`, `themes`, `packs`, `design` and `docs/releases`. A file the kernel or a module reads at build time (`include_str!`, `include_bytes!`, `build.rs`) from anywhere else needs its own `COPY` line; CI does not build the image. Both parts read only `design/tokens/site-scales.json`, which is covered. The last task of each part greps for new build-time reads and says so.
9. **Tests.** No regular expression over markup or CSS, in code or in tests: use `contains`, `split` and `find`. A test password is built at run time from the process id and the clock (copy `test_password()` from `crates/server/tests/node_style.rs`). A test that changes the process-wide block table takes its file's lock (see `lock()` in `crates/core/tests/catalogue.rs`).
10. **Machine.** One cargo target folder per checkout; stop and report under 40 GB of free disk. Do sums with `python3 -I -c`, never `bc`. The shell may be zsh: quote every glob. `pnpm`, never `npm`.
11. **Words.** Plain English in code comments and documents, no em dashes. A pull request or issue number is always followed by its meaning in parentheses. Dashboard wording goes in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`; the Persian in this plan is a default for the founder's eye.
12. **Standing guarantees every rule below must keep.** A style value is a named step; a raw value is refused (`style.value`). Emitted CSS uses logical properties only (the tests refuse the substrings `left`, `right`, `-top`, `top:`, `bottom`, `margin:`, `{width:`, `;width:` and `height`, so a rule may not even set `line-height`). Nothing is loaded from another host. No part adds a `<script>` to a public page (the budget is 2 KiB of decorative script per page; both parts add none). Nothing from page data reaches a `<style>` except a step name from an enum, a block id that is `[a-z0-9-]`, a value the scale checked, or a colour the derivation parsed and wrote itself.

## What the code does today

| Fact | Where |
|---|---|
| A node's look is `Style`, a struct of optional step enums with `deny_unknown_fields`; 18 keys | `crates/core/src/site/node.rs:62-119`, `STYLE_KEYS` at 137 |
| Which key a type takes: a section `SECTION_STYLE`; every page block `BLOCK_STYLE` and `MOTION_STYLE`; plus the keys its catalogue entry declares (`BlockDef.layout.style`) | `node.rs:273-283` (`style_allowed`), `crates/core/src/site/blocks.rs:87-91` |
| A leaf may declare no key of its own | `blocks.rs:339-343` ("a leaf takes no style keys of its own") |
| The editor's and the assistant's style forms are generated: one form per kind, plus one per base type that declares keys | `node.rs:297-355` (`style_schema`), `crates/core/src/site/change.rs:740-782` (`ops_schema`) |
| A heading's size follows its level only: `h1` reads `theme.type.display`, `h2` the step `xl`, `h3` the step `lg` | `themes/default/base.html:87-90`; `themes/default/blocks/heading.html` |
| Type steps: `sm` 0.875rem, `md` 1rem, `lg` 1.25rem, `xl` 1.5rem, `display` `clamp(2rem, 6vw, 3.5rem)`; a site may set `sm`, `lg`, `xl` and the top of `display` | `design/tokens/site-scales.json` (`v1.type`, `v1.ranges`), `crates/core/src/theme/scale.rs:238-244`, `467-476` |
| Colour: four bands (`light`, `muted`, `brand`, `inverse`), each a scheme of twelve tokens under `[data-band='<name>']`, derived per mode with text adjusted until it passes | `crates/core/src/theme/derive.rs:40-58`, `490-561`, `589-667`; pairs and ratios at `71-102` |
| A section's band is its flat key `band`; a box's is `style.surface`; both are written as `data-band`, which `base.html` paints | `crates/core/src/site/page.rs:93-94`, `crates/server/src/style.rs:114-120`, `themes/default/page.html:7`, `themes/default/base.html:66` and `182` |
| The derived CSS of 648 theme combinations is frozen by hash | `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice`, `crates/core/tests/fixtures/derived_css.txt` |
| A site's theme is the settings group `theme`; it denies unknown keys | `crates/core/src/site/theme.rs:82-168`, `LATER_KEYS` at 56 |
| Rules for node style are emitted per page, only for what the page uses, into `<style data-page-style>` | `crates/server/src/style.rs:249-372`, `crates/server/src/public.rs:879-985` |
| The assistant edits pages through `page.change` and reads them through `read__page`, which returns the stored row; it is not offered theme settings | `crates/core/src/agent/turn.rs:63-101`, `544-557`; `crates/core/src/changeset.rs:40-53` |
| A block's stored style is read by `lenient_style`: if the style as a whole does not read, it is read as no style | `node.rs:191-198`, used by `Block.style` at `page.rs:36-41` |

---

# Part A: steps on a node (`feat/ui-node-steps`)

## Shape

**Where it lives.** Kernel: `crates/core/src/theme/scale.rs`, a new `crates/core/src/theme/palette.rs`, `theme/derive.rs`, `theme/mod.rs`, `site/node.rs`, `site/page.rs`, `site/layout.rs`, `site/theme.rs`, `site/blocks.rs`, `agent/turn.rs`. Data: `design/tokens/site-scales.json`. Blocks module: three entries of `crates/modules/blocks/src/layout.rs` declare `size`. Server: `crates/server/src/style.rs`, `public.rs`, `pack.rs`, `pages_cli.rs`, `main.rs`. Dashboard: three widgets and wording. No template changes. No script.

**Keys and values.**

| Thing | Written where | Allowed values |
|---|---|---|
| `size` (new Style key) | a block's `style`, on `heading`, `paragraph`, `button` | `sm`, `md`, `lg`, `xl`, `2xl`, `display` |
| `surface` (wider) | a box's `style.surface`; a section's flat key `band`, as today | `light`, `muted`, `brand`, `inverse`, and now `tone-1` to `tone-6`, `blend-1` to `blend-3` |
| `palette.ground` | the theme | `#RRGGBB` within the paper range (light, hardly tinted) |
| `palette.tones` | the theme | up to six entries `tone-N: #RRGGBB` |
| `palette.blends` | the theme | up to three entries `blend-N: {from, to}`; `from` and `to` are names: `primary`, `accent`, `tone-1` to `tone-6`; `to` may be left out |
| `scales.type.2xl` | the theme, beside the other type steps | a number from 1.5 to 4 (rem) |

**What a pack writes.**

```json
{ "theme": { "preset": "custom", "primary": "#2855A6", "accent": "#F2B84B",
    "palette": { "ground": "#FFF8ED",
      "tones": { "tone-1": "#F2B84B", "tone-2": "#E76F51", "tone-3": "#38C8BE", "tone-4": "#2855A6" },
      "blends": { "blend-1": { "from": "tone-3", "to": "tone-1" } } } },
  "pages": [ { "doc": { "sections": [
    { "band": "blend-1", "blocks": [
      { "id": "today-h", "type": "heading", "props": { "text": "…", "level": 2 }, "style": { "size": "2xl" } },
      { "id": "today-0", "type": "box", "props": {}, "style": { "surface": "tone-2", "pad": "xl" }, "children": [] } ] } ] } } ] }
```

This is an excerpt: the theme's other keys are as today. The assistant writes the same steps through `page.change`: `{"op": "style", "id": "today-h", "style": {"size": "2xl"}}`, `{"op": "style", "id": "today-0", "style": {"surface": "tone-2"}}`.

**What stays out.** A raw size, colour or gradient anywhere in a page, a pack's page or an operation. A second colour key `tone` (E9). A colour word as a step name. Coloured text. A blend's direction, a hard split, a third stop, radial and conic shapes, patterns. `size` on the rich-text block `text`, on containers and on module blocks. A size that changes by screen (the two large steps are fluid by themselves). The ground in dark mode. The header's own surface. Any shipped pack, piece or proof page adopting the new steps.

## Decisions (defaults)

The first option is the default.

| # | Question | Default | Other option | Why the default |
|---|---|---|---|---|
| E1 | One pull request or two for Part A | **(a)** One, in the commit order of the tasks | (b) Two: the reader and `size` first, colour second | The package was handed over as one change. The natural cut, if a reviewer wants it, is after Task A4; it costs a second label |
| E2 | Which type steps a node may name | **(a)** The five that exist and one new step, `2xl`, between `xl` and `display` | (b) Only the five. (c) A second scale for headings | The sketches' section headings are 1.8 to 3rem. Today's ladder jumps from `xl` (1.5rem) to `display` (2 to 3.5rem), so without a step there four heading sizes collapse into three |
| E3 | The new step's value, and where it is added | **(a)** `clamp(1.5rem, 4vw, 2.5rem)`, added to `v1.type` of `design/tokens/site-scales.json`; a site may set its top between 1.5 and 4rem; left to the platform it is never smaller than the site's `xl` | (b) A new derivation version | Nothing drawn today reads the step, so no output moves (the 648 hashes prove it). ADR 0035 point 7 forbids changing a default of `v1`; adding a step no rule reads changes none. This reading is the founder's to confirm |
| E4 | Which kinds take `size` | **(a)** `heading`, `paragraph`, `button`; the `badge` in Part B | (b) Also the rich-text `text` block | `text` holds its own headings and would scale them all; its `lead` variant already exists |
| E5 | Where a kind says it takes the key | **(a)** On its catalogue entry (`BlockDef.layout.style`), as containers do. The kernel rule "a leaf declares no key" becomes "a leaf declares only look keys", the list `LEAF_STYLE` (`size`; Part B adds `surface`) | (b) A fourth style kind, like `motion`, allowed on a fixed list of types | Decision B2 of stage 5b put this on the entry. The generated forms then appear with no further code |
| E6 | How a size reaches the page | **(a)** One rule per sized block in the page's own style, keyed by the block id | (b) A data attribute, with template changes | No template byte changes; the selector already wins over `h1` to `h3` and over the one look that sets a heading size |
| E7 | Level and size | **(a)** `level` stays a prop and stays meaning (the element, the outline). `size` is look. A heading without `size` renders as today | (b) Size replaces level | Search engines and screen readers read the level |
| E8 | How many colour steps, and their names | **(a)** Six, `tone-1` to `tone-6` | (b) Eight. (c) Names with meaning | The notebook sketch uses five fills on one page. A neutral order is the earlier rule; a meaning ("warm") turns into a colour word. A seventh is additive |
| E9 | One key or two for colour on a node | **(a)** One: `surface` takes the step on every node that paints a ground (section, box; the badge in Part B). No `tone` key | (b) A second key `tone` for leaves, same values | One meaning, one key. The record's "per-node colour" is a box naming a step. `data-band` then paints with no new rule. The name `tone` stays free for coloured text later |
| E10 | Where the palette is stored | **(a)** In the `theme` group, key `palette` | (b) A new settings group | The derivation, the live preview, packs, page and theme history and changesets all read the theme group (stage 3 decision S1). The cost is named under "Back-out" |
| E11 | A tone the site did not set | **(a)** A platform default from the site's own brand: six hues 60 degrees apart, starting at the accent's hue, lightness 0.84, chroma 0.11 | (b) Refuse a step the site did not set | A pack or a page that names `tone-3` must still render after the owner changes brand colours |
| E12 | A tone in dark mode | **(a)** The same colour in both modes, as the brand band keeps the exact primary; the text on it is derived per fill | (b) A darker variant in dark mode | A site's colour is the site's; (b) is a second colour the owner never chose |
| E13 | The page ground | **(a)** One site value, `palette.ground`, accepted only in the paper range (OKLCH lightness at least 0.93, chroma at most 0.04), applied in light mode; dark mode keeps the derivation's dark page | (b) Any colour. (c) The ground names a tone | Outside that range the cards, the hover and selected tints and the state colours stop meaning what they mean. Ivory `#FFF8ED` is lightness 0.98, chroma 0.016 |
| E14 | Gradient steps | **(a)** Three, `blend-1` to `blend-3`. A blend is two stops, each a name the site already has; it runs down the block axis | (b) A direction per blend. (c) Free stops | Names keep every colour in one place and a blend follows a palette change. Down the page needs no right-to-left rule and paints a full band exactly; another direction is additive |
| E15 | Text on a blend | **(a)** One text colour must read at 4.5 to 1 on the blend's lightest and darkest point; a blend where none does is refused when the theme is saved, naming the two stops | (b) Text with a veil behind it | See "Text on a blend" below |
| E16 | Where the scheme rules go | **(a)** Into the page's own style, only for the steps that page uses | (b) Into the derived CSS of every site | (b) moves all 648 hashes and every page's bytes |
| E17 | A bad style key in a stored page | **(a)** Keep every key that reads, drop each bad key alone, and report it: a log line, a field in the assistant's `read__page`, a note in the editor | (b) Today's behaviour | A read never fails a page; one unknown word no longer costs a block its spacing |
| E18 | A bad style key in a pack | **(a)** `karb pack apply` refuses the pack before anything is written and lists each bad key with its place; `--dry-run` reports the same | (b) Apply and list | A pack is authored. An unknown block type already refuses a pack; an unknown style word should not be quieter. This changes what a pack author sees: the founder's to confirm |
| E19 | The editor | **(a)** The section's fold gains a select of the palette steps under today's four swatches; the box's select gains them from the schema; a text leaf's fold gains `size` | (b) More swatches | Swatches are in the page editor's screenshots; a closed fold moves none |
| E20 | The assistant | **(a)** It names steps on nodes through `page.change`; one sentence tells it so. It is not offered theme values, as today | (b) Offer the theme too | The assistant has no theme tool today (`changeset.rs:50-53`); widening that is its own decision |
| E21 | Back-out | **(a)** One command, `karb pages unstep [--dry-run]` | (b) None | See "Back-out" |
| E22 | Packs, pieces, the proof | **(a)** Unchanged | (b) Adopt the steps now | A pack change moves `packs.txt`, `proof.txt` and baselines, and changes what a new site looks like |

## Type size

- **Vocabulary.** `SizeStep { sm, md, lg, xl, 2xl, display }` joins the other steps in `crates/core/src/theme/scale.rs` through the `steps!` macro, with `x-labels` «نوشتهٔ کوچک», «نوشتهٔ معمولی», «نوشتهٔ درشت», «عنوان میانی», «عنوان بزرگ», «بزرگ‌ترین عنوان». `Style` gains `size: Option<SizeStep>`; `STYLE_KEYS` and `STYLE_LABELS` go from 18 to 19 (`size`, «اندازهٔ نوشته»). `TypeSteps` gains the field for `2xl` (serde name `2xl`); `v1.ranges` gains its row (1.5 to 4 rem, «عنوان‌های بزرگ»). A site's own number `n` is written as `clamp(1.5rem, 4vw, <n>rem)`, as `display` already is. A site's own `2xl` must be at least its `xl` and at most its `display` (`scale.order`, reported on `2xl`). Left to the platform, its top is the larger of 2.5rem and the site's `xl`, so a stored theme without `2xl` is never refused for it and never draws `2xl` smaller than `xl`.
- **Who takes it.** `heading`, `paragraph` and `button` declare `style: &["size"]` on their entries. `style_allowed` already reads that. `check_base_block` (`blocks.rs:339-353`) changes one rule: a leaf's own keys must all be in `node::LEAF_STYLE`; a container may not declare `size`. A module block still declares none.
- **The rule.** `SEL` is `section>.block[id="<id>"]` for a block directly in a section and `.l>.block[id="<id>"]` for a nested one, the selectors spacing and motion already use.

| Step | Rule |
|---|---|
| `sm`, `md`, `lg`, `xl` | `SEL{font-size:var(--font-size-<step>);overflow-wrap:anywhere}` |
| `2xl` | `SEL{font-size:<the site's resolved 2xl>;overflow-wrap:anywhere}` |
| `display` | `SEL{font-size:<the site's resolved display>;overflow-wrap:anywhere}` |

- **The looks and the type pairs.** A size is a length, so it holds for all six type pairs. The eleven entries of `design/tokens/looks.json` set corners and heading weight; one look's motif also sets a size, `editorial` (`themes/default/looks.html:5`, a bare `h1` rule). `SEL` is more specific than that rule and than `h1` to `h3` in `base.html`, and comes later in the document, so the node's step wins. The browser spec proves it under every look and pair.
- **Phones.** Both large steps are fluid and start at 1.5rem and 2rem on a narrow screen; `overflow-wrap:anywhere` lets an unbroken word wrap. Proof: `web/dashboard/e2e-site/steps.spec.ts: no size overflows a 360 px page`, on the three brand sites and on the two sites that hold every scale at its extreme (`scales`, `scales-compact` of `e2e-site/brands.json`), with a 40-character unbroken word in a two-column grid.

## Colour steps, the ground and blends

**Vocabulary (kernel).** In `scale.rs`: `Tone { tone-1 .. tone-6 }`, `Blend { blend-1 .. blend-3 }`, `Stop { primary, accent, tone-1 .. tone-6 }`. In the new `crates/core/src/theme/palette.rs`: `Surface`, an untagged enum of `Band`, `Tone` and `Blend` with `name()`, `Copy`, and a hand-written schema that is one flat `enum` with one `x-labels` list (as `LookId` has), so the editor's select stays a select. Labels: the four of today, then «رنگ ۱» to «رنگ ۶», then «آمیزهٔ ۱» to «آمیزهٔ ۳». `Style.surface` and `Section.band` change type from `Option<Band>` to `Option<Surface>`; the stored strings do not change. `Band` and `Band::ALL` stay as they are: the derivation's own four schemes.

**The site's values.** `ThemeSettings` gains `palette: Palette` (`ground: Option<String>`, `tones`, `blends`), serialized only when it holds a value, so the default theme's JSON is unchanged. Its schema is built from the step lists, as `scale::values_schema` is: a group «رنگ‌های بیشتر» holding «زمینهٔ صفحه» (colour), the group «رنگ‌های سایت» (six colours) and the group «آمیزه‌ها» (three groups of two selects, «از» and «تا»); every field carries its `x-label` and every group its `x-order`, which `crates/core/tests/settings_form.rs` demands. `upgrade_value` stores a field the form sent as null or empty as absent. `palette` joins `AUDIT_VALUES` and the form's `x-order`. The platform's numbers (the default tones' lightness, chroma and turn; the shade distance 0.12; the paper range) are data under `v1.palette` of `design/tokens/site-scales.json`.

**How a scheme is derived.** A tone or a blend is a scheme of the same twelve tokens a band has, built by the same code. `band_tokens` (`derive.rs:506-561`) becomes a thin caller of a private `scheme_tokens` that takes a scope name and a list of further surfaces; its output for the four bands is unchanged.

- A tone: `page` is the tone's colour (the site's, or the platform default of E11), `raised` is `lift(page)`, text is `text_on_fill(page, [raised])`: a near-black or near-white tinted with the brand hue that passes 4.5 to 1 on both, exactly as on the brand band. Muted text, the edge of the accent, the strong border, the danger colour and the focus ring are each moved in lightness until they pass against both surfaces (`Builder::ensure`), as on every band.
- A blend: its two stops are resolved to colours (`primary`, `accent`, a tone). A blend without `to` runs to a shade of `from`: the same hue and chroma, 0.12 of OKLCH lightness away from the side its text is on (lighter under dark text, darker under light text). Every token of the scheme is derived against `page` (the `from` stop), `raised`, and the blend's lightest and darkest point.
- The ground: in `mode_tokens` (`derive.rs:399`), light mode's `color.surface.page` is the site's ground when it is inside the paper range, else the derivation's own. Every other root token is already derived against that surface by `ensure`, so they follow. A ground outside the range is refused when the theme is saved (`/palette/ground`, code `palette.ground`, naming the nearest accepted colour) and ignored at render, so a stored value can never take a site down.

**Text on a blend.** The stops are written as hex colours with no interpolation keyword, so browsers blend them in sRGB. Along such a blend the relative luminance is a convex function of position. So the lightest point is always one of the two stops; the darkest point is a stop when one stop is darker in all three channels, and can otherwise lie between them (coral `#E76F51` to turquoise `#38C8BE` is darkest 16 percent of the way along). The derivation therefore takes the lighter stop as the worst case for light text, finds the darkest point by sampling and refining for dark text, and accepts a blend only if one text colour reads on both. Saffron `#F2B84B` to lapis `#2855A6` is refused: dark text fails on lapis (2.9 to 1) and light text fails on saffron (1.8 to 1). Refusal: `/palette/blends/blend-N`, code `contrast`, with the pair and the ratio, as the derivation refuses a brand colour today.

**The tests that prove contrast** (all in the new `crates/core/tests/theme_palette.rs`):

- `every_tone_scheme_passes_every_pair_in_both_modes`: the five presets and a custom pair, each default tone, and a sweep of site tones (36 hues, 5 lightnesses, 2 chromas), every pair of `PAIRS` the scheme defines.
- `text_reads_on_every_point_of_every_accepted_blend`: every blend the derivation accepts over the same sweep, sampled at 101 points, every text token against every point.
- `a_blend_no_text_reads_across_is_refused_with_its_pair`; `a_blend_to_its_own_shade_is_always_accepted`.
- `a_ground_keeps_every_pair`: the presets against grounds on the edge of the paper range; `the_ground_stays_within_the_paper_range`; `the_ground_changes_light_mode_only`.
- `a_theme_without_a_palette_derives_and_serializes_as_before`, beside the unrefreshed `derived_css.txt`.

**The rules on a page.** A section or box that names a palette step gets `data-band="<step>"` through the code path bands use today. `crates/server/src/style.rs` gains `schemes_css(theme, uses)`, appended to the page's style after `node_css`'s output, which emits once per step the page uses:

```
[data-band='tone-3']{<the twelve tokens, light>}
@media (prefers-color-scheme: dark){:root:not([data-color-mode='light']) [data-band='tone-3']{<dark>}}
:root[data-color-mode='dark'] [data-band='tone-3']{<dark>}
```

and for a blend two more declarations, the same in both modes:

```
[data-band='blend-1']{background-image:linear-gradient(#A,#B)}
section.band[data-band='blend-1']{border-image:linear-gradient(#A,#B) fill 0 / / 0 100vw}
```

The second line is `base.html`'s own band rule (line 182) with the blend in place of the flat colour, so a blend band reaches both edges of the screen as a colour band does. `#A` and `#B` are colours the derivation wrote; no string of the stored palette reaches the page. A page that names no palette step gets exactly the bytes it gets today. The ground needs no page rule: it is part of that site's derived root colours.

## The bad style key on a read

**Today.** `lenient_style` (`crates/core/src/site/node.rs:191-198`) reads a block's stored `style` with `serde_json::from_value(v).ok()`. `Style` denies unknown fields (`node.rs:63`), so one key this binary does not know, or one value that is not a step, makes the whole style read as none, with no log line. Every typed read of a page goes through it (`Block.style`, `crates/core/src/site/page.rs:36-41`): the public page (`Page::lenient`, `page.rs:234`), the editor's `page.change` (`change.rs:866`, which then saves the page without that style), the page tools of `crates/server/src/pages_cli.rs`, and a pack file, because a pack's pages are typed (`crates/server/src/pack.rs:74`, parsed at 1517), so the style is gone before `page.create` runs (1196). The other ways in refuse instead: the generic save checks the page schema first, where `Style` allows no additional property (`crates/core/src/entity/mod.rs:317`), and a `style` operation answers `style.unknown` or `style.value` (`change.rs:385-405`). The generic save's refusal is read from the code and the frozen schema, not run; Task A2's test pins it.

**New.** `lenient_style` first reads the style whole, exactly as today. Only if that fails does it read key by key: each key that reads alone is kept, each that does not is dropped with one warning. A new pure function `node::style_problems(doc) -> Vec<(pointer, code)>` lists each bad key of a stored or authored page (`style.unknown` for a key that is no style key, `style.value` for a value that does not read) with whole-page pointers. Three readers use it: `read__page` adds `style_problems` to what the assistant sees; `pack::from_path` and `pack::by_name` refuse a pack that has any (E18); the editor shows a note on the block's card («این بلوک تنظیمی دارد که این نسخه نمی‌شناسد و با ذخیرهٔ بعدی برداشته می‌شود»), computed from the generated forms it already holds.

**Why no stored page renders differently.** The two readers differ only where today's returned none for a style that is present, and no write path of this binary stores such a style: the generic save and `page.change` refuse it, and a pack dropped it before saving. So the only page that changes is one written by a later binary or by hand, and it now shows its good keys instead of none. Proof:

- `crates/core/tests/node.rs: a_style_that_reads_whole_reads_the_same_key_by_key`, over every page of every pack directory in the repository (`packs/`, `sites/`, `crates/server/tests/fixtures/packs-before-stage5/`, `crates/server/tests/fixtures/proof/`), and `every_stored_style_in_the_shipped_packs_reads_whole`, committed in Task A1 on the base.
- `no_write_path_stores_a_style_this_binary_cannot_read`: the generic save, `page.change` (`style`, `add`, `wrap`) and `page.add_block`.
- Unrefreshed: `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `home.html`, `page.html`, `not_found.html`, `bound_blocks.txt`, `form_outcomes.txt`.

## A person and the assistant get the same powers

- **The editor.** The forms are generated, so `x-style.heading`, `x-style.paragraph` and `x-style.button` appear by themselves and the box's «رنگ زمینه» select gains the palette steps. Two small changes: `web/dashboard/src/lib/widgets/BlockCard.svelte:79` uses a type's own form for any block that has one, not only for containers; `web/dashboard/src/lib/widgets/Blocks.svelte` keeps the four swatches and, when the schema lists palette steps, offers them as one select inside the section's fold (choosing one clears the swatches; choosing a swatch clears it). Field errors are today's: `style.value`, `style.not_allowed`, `style.unknown`.
- **The theme form.** Generated from the schema: the group widget and the colour widget exist. `web/dashboard/src/lib/widgets/Color.svelte` sends an emptied field as null. Errors show at the field: `contrast`, `palette.ground` (new wording in `messages/index.ts` and `messages/en/index.ts`), `scale.order`.
- **The assistant.** The `style` operation's schema is generated and lists `size` and the wider `surface`. `INSTRUCTIONS` in `crates/core/src/agent/turn.rs` gains: "A heading, a paragraph and a button may take size (sm, md, lg, xl, 2xl, display): a heading's level says what it is, its size how large it is drawn. A section and a box may take a surface from the site's palette (tone-1 to tone-6, blend-1 to blend-3) beside light, muted, brand and inverse; never write a colour or a gradient, the owner sets those in the theme." It cannot set theme values, as today (E20).
- **Conformance.** `size` and the palette are steps, not catalogue entries; `web/dashboard/e2e-site/steps.spec.ts` runs them over the catalogue's axes: three brands, light and dark, 360 and 1280 px, right to left, axe clean, no sideways scroll, nothing from another host, the same accessibility tree for every brand.

## What must not move, and what moves

**Pass unrefreshed at every commit:** `crates/core/tests/fixtures/derived_css.txt` (648 combinations); `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `catalogue.json`, `block_errors.txt`, `layout_block_errors.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/`; every screenshot under `web/dashboard/e2e/__screenshots__/` except the five named below; and Task A1's new `steps_base.html`.

**Named moves, each its own commit with its diff read:**

| File | Why |
|---|---|
| `crates/core/tests/fixtures/schemas.json` | Page half: `Style` gains `size`; `surface` and `band` become the flat surface enum (the `Band` definition is inlined); `x-style` gains `heading`, `paragraph`, `button`; the section and box forms' `surface` gains nine steps; the `style` operation's union gains `size`. Theme half: `palette`; `scales.type.2xl` |
| `crates/server/tests/fixtures/golden/layout_catalogue.json` | Three definitions gain `"style": ["size"]` |
| `crates/core/tests/layout.rs` | `SECTION_FORM`'s `surface` gains the nine steps and labels (in `the_section_and_block_style_forms_are_unchanged`; `BLOCK_FORM` does not move); `the_primitives_declare_their_layout` expects `["size"]` on `heading` and `button` |
| `crates/core/tests/fixtures/page_ops.json` | Three new cases, appended; no kind is added |
| `web/dashboard/e2e/fixtures/settings.json` | The theme schema gains `palette` and `2xl` (`crates/core/tests/settings_form.rs: dashboard_fixture_is_current`) |
| `web/dashboard/e2e/__screenshots__/settings.spec.ts/settings-theme-{360,1280}-{light,dark}.png`, `settings-theme-custom-360-light.png` | The theme form shows one more closed group. A dashboard screen, not a visitor's page |

## Back-out

`karb pages unstep [--dry-run]`, beside `unmotion` and `unfull` in `crates/server/src/pages_cli.rs`: one `page.change` per page that clears `size` on every block and clears a `surface` or `band` that names a tone or a blend (one version each; every other key stays); then one `settings.update` of the theme that removes `palette` and `scales.type.2xl` (one theme version). It prints `page <slug>: cleared <n>` and `theme: palette cleared`. Run it with `--dry-run`, then without, on each site before going back to an older binary; then revert the pull request. No migration; no stored shape changed.

Why it is needed: an older binary reads a block style that holds `size` or a palette surface as no style, reads a section whose band it does not know as a plain section and refuses to edit that page, and cannot read a theme that holds `palette` at all, so the site would show the default theme. `crates/server/tests/node_style.rs: a_step_this_binary_does_not_know_keeps_the_rest_and_refuses_no_public_page` stands in for the older binary.

## Tasks, tests first

| # | Task | Files | Tests (file: test) |
|---|---|---|---|
| A0 | Base green; kernel lines before (39,448 on `5dc096b5`; measure again) | none | `cargo test --workspace --locked --no-run`, then the binaries named below |
| A1 | Freeze today (committed alone) | `crates/server/tests/palette_render.rs` (new), `crates/server/tests/fixtures/golden/steps_base.html` (new), `crates/core/tests/node.rs` | `palette_render.rs: bands_headings_and_buttons_render_unchanged` (one page: a section on each band, a box on each surface, headings of levels 1 to 4, each paragraph variant, both button kinds; under the looks `classic`, `editorial`, `neo`); `node.rs: every_stored_style_in_the_shipped_packs_reads_whole` |
| A2 | The style reader | `crates/core/src/site/node.rs`, `crates/core/src/agent/turn.rs`, `crates/server/src/pack.rs` | `node.rs: a_style_that_reads_whole_reads_the_same_key_by_key`, `one_bad_style_key_is_dropped_alone`, `style_problems_names_each_bad_key`, `no_write_path_stores_a_style_this_binary_cannot_read`; `crates/core/tests/agent_turn.rs: the_assistant_is_told_of_a_style_key_this_version_cannot_read`; `crates/server/tests/cli.rs: a_pack_with_an_unread_style_key_is_refused_before_anything_is_written`, `the_dry_run_names_the_same_keys`; `crates/server/tests/node_style.rs: a_stored_style_with_one_unread_key_keeps_the_rest_on_the_public_page` |
| A3 | Size: vocabulary and data | `crates/core/src/theme/scale.rs`, `site/node.rs`, `site/blocks.rs`, `design/tokens/site-scales.json`, `crates/modules/blocks/src/layout.rs` | `node.rs: size_is_taken_by_the_kinds_that_declare_it`; `layout.rs: a_leaf_may_declare_only_look_keys`, `the_primitives_declare_their_layout` (named edit); `crates/core/tests/page_change.rs: a_size_is_set_and_cleared_by_a_style_op`, `a_raw_size_is_refused`; `crates/core/tests/theme_scale.rs: the_2xl_step_is_data_and_a_site_may_set_it`, `a_sites_2xl_keeps_its_place_between_xl_and_display`, `derived_css_is_unchanged_for_every_choice` (unrefreshed), `the_page_and_theme_schemas_are_unchanged` (named refresh); `crates/server/tests/catalogue_snapshots.rs: the_layout_catalogue_is_stable` (named refresh) |
| A4 | Size: the rule | `crates/server/src/style.rs` | `node_style.rs: a_size_step_emits_one_rule_for_its_block`, `a_fluid_size_follows_the_sites_own_value`, `a_page_without_size_emits_nothing_new`, `node_css_uses_logical_properties_only` (a third batch for `size`: no physical side, and `vw` only inside a `font-size:clamp(`; the first batch keeps its "no `vw`" line) |
| A5 | Palette: vocabulary | `crates/core/src/theme/scale.rs`, `theme/palette.rs` (new), `theme/mod.rs`, `site/node.rs`, `site/page.rs`, `site/layout.rs`, `site/mod.rs`, `crates/server/src/style.rs`, `public.rs` | `node.rs: a_section_and_a_box_take_a_palette_step` (stored flat, exact through the tree), `an_unknown_surface_reads_as_no_band_and_only_that`; `layout.rs: the_section_and_block_style_forms_are_unchanged` (named edit), `a_backdrop_needs_inverse_and_a_scrim` (unchanged); `page_change.rs: a_palette_surface_is_set_and_cleared_by_a_style_op`, `a_colour_is_never_a_style_value`; `palette_render.rs: bands_headings_and_buttons_render_unchanged` (unrefreshed) |
| A6 | Palette: the site's values and their derivation | `crates/core/src/theme/palette.rs`, `theme/derive.rs`, `theme/mod.rs`, `site/theme.rs`, `design/tokens/site-scales.json` | every test of "The tests that prove contrast"; `theme_palette.rs: an_emptied_palette_field_is_stored_absent`; `crates/core/tests/settings_form.rs: every_kernel_group_is_labelled_ordered_and_hides_internals`, `dashboard_fixture_is_current` (named refresh); `theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (named refresh, theme half) |
| A7 | Palette: the rules on the page | `crates/server/src/style.rs`, `public.rs` | `palette_render.rs: a_tone_emits_its_scheme_once_and_only_when_used`, `a_blend_band_writes_its_two_stops_for_the_box_and_the_band`, `the_sites_own_tone_reaches_the_page`, `a_ground_reaches_the_root_in_light_mode_only`, `a_page_without_a_palette_step_renders_todays_bytes`, `scheme_css_uses_logical_properties_only` (the one `100vw` allowed is the band outset `base.html` uses), `two_sites_with_one_page_and_different_palettes_differ_and_pass_contrast` |
| A8 | The assistant | `crates/core/src/agent/turn.rs`, `crates/core/tests/fixtures/page_ops.json` | `agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step` (extended: `size`, the surface steps, the sentence), `the_assistant_sets_a_size_and_a_palette_surface`, `the_assistant_and_the_editor_offer_the_same_ops` (unchanged, twelve kinds); `page_change.rs: every_shared_case_applies` |
| A9 | The editor and the theme form | `web/dashboard/src/lib/widgets/BlockCard.svelte`, `Blocks.svelte`, `Color.svelte`, `web/dashboard/src/lib/messages/ui.ts`, `messages/en/ui.ts`, `messages/index.ts`, `messages/en/index.ts` | vitest `Blocks.test.ts`: `a heading's look fold offers its size`, `a section takes a palette step from its fold and a swatch replaces it`, `a block with a style key this version does not know shows a note`; `Color.test.ts`: `an emptied colour is sent as null`; `pageOps.test.ts` (the new shared cases); dashboard e2e `content.spec.ts`: `page editor: a heading size is sent as a style operation` (a test-local schema, as the motion test has, so no page-editor baseline moves); `settings.spec.ts` (five named baselines) |
| A10 | The back-out | `crates/server/src/pages_cli.rs`, `main.rs` | `cli.rs: unstep_clears_sizes_palette_surfaces_and_the_palette`, `unstep_dry_run_writes_nothing`; `node_style.rs: a_step_this_binary_does_not_know_keeps_the_rest_and_refuses_no_public_page` |
| A11 | In a browser | `web/dashboard/e2e-site/steps.spec.ts` (new) | Below |
| A12 | Records | `docs/adr/0670-steps-on-a-node.md` (new), `docs/adr/README.md`, `KERNEL.md` (the Scale row), `crates/core/line-budget/670-steps-on-a-node.txt` (new) | `architecture.rs: f20_core_stays_within_its_line_budget` |
| A13 | The whole set of rule 6, then the draft pull request | none | every command, to the end |

**The proof in a browser (Task A11).** `steps.spec.ts`, modelled on `e2e-site/full-width.spec.ts`: pages made through the API on the sites `e2e-site/serve.mjs` starts. A page `steps` holds every size on a heading of each level, a paragraph and a button; a section and a box on every tone and on every blend, each holding a heading, a muted paragraph, a button and a link; one site carries its own palette and ground.

- Three brands, light and dark, 360 and 1280 px: right to left; no sideways scroll; axe clean; nothing from another host; the same accessibility tree for every brand.
- Each sized node's computed `font-size` is its step's value at that width; again under each of the eleven looks (on the `looks` site) and each of the six type pairs (on the `type-pairs` site).
- On each blend, the computed text colour against both stops read back from the computed `background-image` is at least 4.5 to 1.
- The ground: the page's computed background is the site's ground in light mode and the derivation's in dark mode.
- Baselines on the brand `karbaft`: `steps-{light,dark}-{360,1280}.png`. In them the blend band must touch both edges of the screen: look.

**Kernel lines:** about +470 (between 400 and 600): `palette.rs` about 255, `scale.rs` 55, `node.rs` 55, `site/theme.rs` 45, `derive.rs` 25, the rest 35. The claim file holds the measured number.

**Size, honestly:** about 2,300 changed lines (plus or minus 400): kernel 470, server 330, blocks 10, tests 900, dashboard 260, data and records 300. About three to four working days for one builder: one for the reader and size, one for the palette's derivation and its gate, one for the server, editor and back-out, and up to one for the browser proof, baselines and CI rounds.

**What is not hidden.**
- `size` sets the font size only. A paragraph keeps the page's line spacing at any size; a large statement belongs in a heading.
- A tone is the same colour in light and dark mode; the ground applies in light mode only.
- The header's bar keeps the card colour over a ground; its surface belongs with the chrome as nodes.
- A blend runs down the page and has two stops. A tone whose colour the owner later changes can make a blend that names it unreadable; the theme save then refuses, naming the blend.
- A badge-like pill built from a box, as the two research packs build it, takes `surface` today; the nine pills of the notebook sketch share six tones.
- The assistant cannot set a palette. An owner does, in the theme form.
- Module blocks take no `size`.

---

# Part B: two new things on the page (`feat/ui-badge-connector`)

## Shape

**Where it lives.** The badge is a leaf block in `crates/modules/blocks` (`src/layout.rs`, `src/layout_props.rs`, `src/fixtures.json`), group `layout`, with one template, `themes/default/blocks/badge.html`. The connector is one Style key. Kernel: one step enum and one key (`crates/core/src/theme/scale.rs`, `crates/core/src/site/node.rs`), one word in `LEAF_STYLE`, one sentence for the assistant. Server: `crates/server/src/style.rs`, `public.rs`, `pages_cli.rs`, `main.rs`. No dashboard component changes: the picker, the forms and the folds are generated. No script.

**Keys, props and values.**

| Thing | Written where | Allowed values |
|---|---|---|
| block `badge` | anywhere a page block goes | variants `default` (a pill label), `number` (a number circle), `sticker` (a larger mark) |
| `badge.props.text` | props | 1 to 40 characters, translatable |
| `badge.props.href` | props, optional | a link a visitor can follow (the pattern `button` uses) |
| `badge.props.fill` | props | `full` (default), `half`, `outline` |
| `badge` look | its `style` | `size` (Part A), `surface` (a band or a palette step), and what every block takes: `space_after`, `hide_below`, `hide_from`, `enter`, `hover` |
| `connector` (new Style key) | the `style` of a `stack` or a `grid` | `line`, `dashed` |

**What a pack writes.**

```json
{ "id": "steps-grid", "type": "grid", "props": {},
  "style": { "columns": { "base": "1", "tablet": "3" }, "gap": "l", "connector": "dashed" },
  "children": [
    { "id": "step1", "type": "box", "variant": "card", "props": {}, "style": { "pad": "l" }, "children": [
      { "id": "step1-n", "type": "badge", "variant": "number", "props": { "text": "۱" }, "style": { "surface": "tone-1", "size": "lg" } },
      { "id": "step1-h", "type": "heading", "props": { "text": "…", "level": 3 } } ] } ] }
```

and for the roadmap's three states: `{"type": "badge", "props": {"text": "اکنون", "fill": "full"}}`, `"fill": "half"`, `"fill": "outline"`.

**What stays out.** A badge on or over a card's edge (it needs the missing `overlap` key). A drawing or an icon inside a badge. A badge that reads data by itself (a repeat over a source already binds its `text`). Tilt. A connector as a node, between chosen children, with arrows, or drawn as it scrolls. A connector's colour or weight as a site value. A look's own motif for either. The `list` block and the inline mark: shape only, below.

## Decisions (defaults)

| # | Question | Default | Other option | Why the default |
|---|---|---|---|---|
| E23 | What a badge is | **(a)** A leaf block of the blocks module with three variants | (b) A variant of `paragraph`. (c) A kernel node kind | A badge paints a ground, which a paragraph does not. Nothing about it needs the kernel beyond the leaf rule Part A adds |
| E24 | Where `fill` lives | **(a)** A prop of the badge, as `kind` is a prop of `button` | (b) A Style key | It is not a value a site sizes, and no other node takes it today |
| E25 | What `half` draws | **(a)** The label sits on a filled half; the other half is empty inside the same outline. Two equal grid cells, no gradient | (b) A pale tint. (c) A 50 percent gradient under centred text | The text then always sits on one opaque fill with that fill's own text colour. (c) puts half the label on the page's ground, where nothing guarantees contrast. (b) needs two more derived tokens per scheme and cannot exist for the four bands without moving the frozen CSS |
| E26 | A badge's colour | **(a)** `surface`, declared on its entry; with none it uses the inverse surface and its text, a pair every theme already passes | (b) A `tone` key | E9 |
| E27 | A badge on a card's edge | **(a)** It cannot yet. As a card's first child it sits inside the card's padding at the start corner | (b) A negative margin step | A step that overlaps is the `overlap` key, piece 10, with its own phone and right-to-left proof |
| E28 | What a connector is in the tree | **(a)** Nothing new: a Style key on the container, `line` or `dashed` | (b) A node between siblings | The record's own suggestion; a node would need rules for where it may stand and what holds it |
| E29 | What it draws | **(a)** A rail the children hang from: along the start side while they stand under each other, along the block start from the screen where they stand side by side | (b) Segments in the gaps, drawn by the children's pseudo-elements. (c) One line behind the children | The notebook sketch draws exactly this rail. (b) collides with pseudo-elements the looks and the scrim already use on cards and boxes; (c) runs under the text of a child that has no ground |
| E30 | Its colour and weight | **(a)** `--color-border-strong`, 2px | (b) Site values | That token passes 3 to 1 on the page and card surface of every scheme; a weight scale has no second consumer |
| E31 | Looks | **(a)** No look gets a motif for the badge or the rail | (b) Motifs now | `looks.txt` stays untouched; a motif is additive |
| E32 | Back-out | **(a)** `karb pages unbadge [--dry-run]` | (b) None | See "Back-out" |

## The badge

- **Entry.** `def("badge", "نشان", …)` in `crates/modules/blocks/src/layout.rs`, icon `check-circle`, group `layout`, `Layout { accepts: Accepts::Nothing, style: &["size", "surface"] }`. Variants, all on `blocks/badge.html`: `default` «برچسب», `number` «شماره», `sticker` «برجسته». `BadgeProps` in `layout_props.rs`, `deny_unknown_fields`, `x-order` `["text", "href", "fill"]`; `fill` labels «پر», «نیمه», «دورخط». A fixture in `fixtures.json`. Like the other small leaves it is always offered, with the page builder on or off.
- **Template.** One element, an `a` when `href` is set and a `span` otherwise, with `id`, `class="block l-badge"` plus `l-badge-number` or `l-badge-sticker`, `data-fill` only for `half` and `outline`, the entry's attributes, and one inner `span` holding the escaped text. No `style=`, no event handler.
- **Attributes for a leaf.** `render_block` (`crates/server/src/public.rs:750`) passes `block.attrs` to every leaf, built as a container's are (`layout_steps`, `layout_attr`), so a badge with a surface gets `data-band`. No existing template reads `attrs`, so their bytes do not change. A badge on a palette step also asks for that step's scheme (Part A's `schemes_css`).
- **Rules,** emitted once on a page that holds a badge (`primitive("badge")` in `crates/server/src/style.rs`):

```
.l-badge{display:inline-flex;align-items:center;justify-content:center;align-self:start;box-sizing:border-box;min-block-size:2em;padding-block:0;padding-inline:var(--space-gap-stack);border:2px solid transparent;border-radius:var(--radius-pill);background:var(--color-surface-inverse);color:var(--color-text-on-inverse);font-weight:700;text-decoration:none}
.l-badge[data-band]{background:var(--color-surface-page);color:var(--color-text-default)}
.l-badge-number{min-inline-size:2em;padding-inline:0;font-variant-numeric:tabular-nums}
.l-badge-sticker{min-block-size:3em;padding-inline:var(--space-inset-card);font-family:var(--font-heading);font-size:var(--font-size-lg)}
.l-badge[data-fill="outline"]{background:transparent;color:inherit;border-color:var(--color-border-strong)}
.l-badge[data-band][data-fill="outline"]{border-color:var(--color-surface-page)}
.l-badge[data-fill="half"]{display:inline-grid;grid-template-columns:1fr 1fr;padding-inline:0;overflow:hidden;background:transparent;border-color:var(--color-surface-inverse)}
.l-badge[data-band][data-fill="half"]{border-color:var(--color-surface-page)}
.l-badge[data-fill="half"]>span{display:flex;align-items:center;justify-content:center;padding-inline:var(--space-gap-stack);background:var(--color-surface-inverse);color:var(--color-text-on-inverse)}
.l-badge[data-band][data-fill="half"]>span{background:var(--color-surface-page);color:var(--color-text-default)}
.l-badge[data-fill="half"]::after{content:""}
```

- **Contrast, by construction.** `full` and the filled half of `half`: the text is the fill's own text colour (the inverse pair, or the scheme's text on its page surface, both in `PAIRS`). `outline`: the text inherits the colour of what the badge stands on, which already reads there; the border is decoration. The browser spec checks each with axe. If the browser shows a rule above does not do what this paragraph says, change the rule, keep the contract, and say so in the pull request.

## The connector

- **Vocabulary.** `Connector { line, dashed }` in `scale.rs`, labels «خط پیوسته», «خط‌چین»; `Style.connector`; `STYLE_KEYS` and `STYLE_LABELS` go from 19 to 20 («خط پیوند»). `stack` and `grid` add `connector` to the keys their entries declare. `layout_steps` writes it as `data-connector`.
- **In the output.** No element and no script: a border and its padding on the container.

```
.l[data-connector="line"]{--connector:2px solid var(--color-border-strong)}
.l[data-connector="dashed"]{--connector:2px dashed var(--color-border-strong)}
.l[data-connector]{border-inline-start:var(--connector);padding-inline-start:var(--space-inset-card)}
ROW{border-inline-start:0;padding-inline-start:0;border-block-start:var(--connector);padding-block-start:var(--space-inset-card)}
```

`ROW` is the container's own side-by-side arrangement, at the screen where it begins: `.l-stack[data-connector][data-direction="row"]`, `.l-grid[data-connector][data-columns="2"]` to `"6"`, and inside the tablet or desktop media query `[data-direction-tablet="row"]`, `[data-columns-tablet="3"]`, `.l-grid[data-connector][data-tracks]` and their desktop forms; a container that goes back to one column at a wider screen gets the first rail back there. Only the arrangements the page's connected containers use are emitted.

- **When the grid folds to one column.** That is the base case: the rail runs along the start side, beside the stacked children, and turns to the top edge at the screen where the columns begin.
- **Right to left.** Every property is logical, so the rail is on the right in Persian and on the left in English with no further rule.
- **Reduced motion.** Nothing moves. The reduced-motion checker (`crates/server/tests/common/motion.rs`) runs over the part's fixture page all the same.
- **Limit, said plainly.** The rail joins what hangs from it. A grid whose children wrap into several rows has its rail above the first row only.

## The shape of two neighbours (not built in this part)

**A `list` with a marker per item (piece 6).**
- Where: a leaf block `list` in `crates/modules/blocks`, group `layout`, template `themes/default/blocks/list.html`. No kernel change; it declares `size`.
- Props: `items`, 1 to 24, each `{text, marker}`: `text` plain, 1 to 300 characters, translatable; `marker` optional, an icon name of `design/icons/icons.json`. `marker`: the default icon name for every item. The names come from the same list the `icon` block's `name` uses. Variants: `default` (one item per line) and `row` (a wrapping row, the "four trust lines" of both sketches).
- Output: one `ul`; each `li` holds the icon through the template function `icon()` that exists (`crates/server/src/render.rs`), hidden from assistive technology, then the text. The marker takes `--color-text-brand` of the scheme it stands in.
- Stays out: nested lists; rich text or a link inside an item (the `text` block's Markdown list stays for prose); a marker that is an uploaded drawing (it waits for the asset kind); a colour per item; numbers (a `badge` of variant `number` does that); items as nodes, so no style, motion or binding per item.

**An inline mark a look can draw (piece 14).**
- Where: `crates/server/src/markdown.rs`, the one rich-text renderer. No kernel change, no block, no key.
- Shape: inside any Markdown field, `==words==` becomes `<mark>words</mark>`. The text says only "these words matter"; how the mark is drawn belongs to the look, as corners and shadows do: an underline in `--color-accent-edge` by default, a highlight in the accent pair (`--color-accent-default` with `--color-accent-on-accent`, a pair every scheme passes) where a look's motif says so. The rule is emitted only on a page that holds a mark.
- Stays out: a kind or a colour chosen per mark; marks in the plain-text leaves `heading` and `paragraph`, which would need inline nodes; nesting; raw HTML.

## A person and the assistant

- **The editor.** The picker lists the badge from the schema; its card shows the props form with `fill` as a select and, through Part A's one-line change, its own look fold with `size` and `surface`. The `stack` and `grid` folds gain «خط پیوند» from the schema. Field errors are today's.
- **The assistant.** `INSTRUCTIONS` gains: "A badge is a small label: variant default (a pill), number (a circle) or sticker; its fill is full, half or outline, and it may take size and surface. A stack or a grid may take connector (line, dashed): a line its blocks hang from." Adding a badge is an `add`; a connector is a `style` operation.
- **Conformance.** The badge is a catalogue entry (label, hint, icon, description, schema, variants, fixture). `e2e-site/catalogue.spec.ts` leaves the group `layout` to its own specs, so `web/dashboard/e2e-site/badge-connector.spec.ts` runs the same axes over it.

## What must not move, and what moves

**Pass unrefreshed:** everything in Part A's list (with the theme screenshots as Part A left them), Part A's `steps_base.html` and `steps-*.png`, `looks.txt`, `catalogue.json`, and Task B1's new `containers_base.html`.

**Named moves:**

| File | Why |
|---|---|
| `crates/core/tests/fixtures/schemas.json` | Page half only: `Style.connector`; `x-style` gains `badge`, and `stack` and `grid` gain `connector`; `x-blocks` gains the entry |
| `crates/server/tests/fixtures/golden/layout_catalogue.json`, `layout_block_errors.txt` | The badge's entry and its three validation lines; `stack` and `grid` list `connector` |
| `crates/server/tests/catalogue_snapshots.rs` | `the_layout_catalogue_is_stable` counts one more layout entry |
| `crates/core/tests/catalogue.rs` | `PAGE_TYPES` and the three counts of built-in types gain one; the variant count gains three |
| `crates/core/tests/layout.rs` | `the_primitives_declare_their_layout`: `stack` and `grid` list `connector` |
| `crates/server/tests/layout_render.rs` | `no_layout_template_has_a_script` and the two type lists gain `badge` |
| `crates/core/tests/fixtures/page_ops.json` | Two new cases, appended |

## Back-out

`karb pages unbadge [--dry-run]`: one `page.change` per page that replaces every badge by a `paragraph` of variant `marker` with the same id, words and link (a `remove` and an `add`), and clears `connector` on every stack and grid. Then revert. No migration. The binary before this part (Part A's) skips a block type it does not know on the public page and refuses to save a page that holds one; it reads a container style that holds `connector` key by key, keeping the other keys.

## Tasks, tests first

| # | Task | Files | Tests (file: test) |
|---|---|---|---|
| B0 | Base green on `dev` with Part A in; kernel lines before | none | as A0 |
| B1 | Freeze today (committed alone) | `crates/server/tests/badge_connector.rs` (new), `crates/server/tests/fixtures/golden/containers_base.html` (new) | `badge_connector.rs: stacks_and_grids_render_unchanged` (a stack as a column and as a row, a grid with one column, with `columns` by screen and with `tracks`) |
| B2 | Vocabulary (kernel) | `crates/core/src/theme/scale.rs`, `crates/core/src/site/node.rs` | `node.rs: a_connector_is_taken_by_stack_and_grid_only`; `layout.rs: a_leaf_may_declare_surface`; `page_change.rs: a_connector_is_set_and_cleared_by_a_style_op`; `theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (named refresh, page half) |
| B3 | The badge's entry; `stack` and `grid` declare `connector` | `crates/modules/blocks/src/layout.rs`, `layout_props.rs`, `fixtures.json`, `themes/default/blocks/badge.html` | `crates/core/tests/catalogue.rs` (named edits), `every_block_has_variants_fixture_and_a_known_group`, `every_block_and_layout_has_a_persian_hint`; `crates/core/tests/translatable.rs: every_built_in_page_block_is_translatable`; `layout.rs: the_primitives_declare_their_layout` (named edit); `catalogue_snapshots.rs: the_layout_catalogue_is_stable` (named), `every_catalogue_template_is_in_the_default_theme` |
| B4 | The badge on the page | `crates/server/src/public.rs`, `style.rs` | `badge_connector.rs: a_badge_is_one_element_with_its_text_escaped`, `each_fill_writes_its_attribute_and_full_writes_none`, `a_badge_with_href_is_a_link`, `a_badge_on_a_palette_step_asks_for_its_scheme_once`, `a_leaf_without_layout_keys_renders_todays_bytes`, `badge_css_uses_logical_properties_only`; `layout_render.rs: no_layout_template_has_a_script` (named edit); `crates/server/tests/motion.rs: motion_adds_no_script` (unchanged) |
| B5 | The connector on the page | `crates/server/src/style.rs`, `public.rs` | `badge_connector.rs: a_connector_runs_along_the_start_side_while_stacked`, `it_turns_to_the_block_start_where_columns_begin`, `only_the_arrangements_in_use_are_emitted`, `a_container_without_a_connector_renders_todays_bytes`, `connector_css_uses_logical_properties_only`, `the_fixture_page_passes_the_reduced_motion_check` |
| B6 | The assistant | `crates/core/src/agent/turn.rs`, `crates/core/tests/fixtures/page_ops.json` | `agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step` (extended), `the_assistant_adds_a_badge_and_a_connector` |
| B7 | The editor (tests only, unless one asks for a change) | `web/dashboard/src/lib/widgets/Blocks.test.ts`, `web/dashboard/e2e/content.spec.ts` | vitest `a badge shows its fill and its look fold`, `a grid's fold offers the connector`; e2e `page editor: a connector is sent as a style operation` (a test-local schema) |
| B8 | The back-out | `crates/server/src/pages_cli.rs`, `main.rs` | `cli.rs: unbadge_turns_badges_into_paragraphs_and_clears_connectors`, `unbadge_dry_run_writes_nothing` |
| B9 | In a browser | `web/dashboard/e2e-site/badge-connector.spec.ts` (new) | Below |
| B10 | Records | `docs/adr/0670-badge-and-connector.md` (new), `docs/adr/README.md`, `KERNEL.md`, `crates/core/line-budget/670-badge-and-connector.txt` (new) | `architecture.rs: f20_core_stays_within_its_line_budget` |
| B11 | The whole set of rule 6, then the draft pull request | none | every command |

**The proof in a browser (Task B9).** A page with each variant in each fill, with no surface, on a band and on a tone; a number badge as a card's first child; three cards in a grid with `columns` `{base: 1, tablet: 3}` and a dashed connector; a stack with a line. Three brands, light and dark, 360 and 1280 px: right to left; axe clean; no sideways scroll; nothing from another host; the same accessibility tree per brand. Measured: the rail is on the start side at 360 px and on the block start at 1280 px, and its colour is the strong border's; in `half` the label's box lies inside the filled half; under reduced motion `document.getAnimations()` is empty. Baselines on `karbaft`: `badge-connector-{light,dark}-{360,1280}.png`.

**Kernel lines:** about +20 (the enum, the key, its label, one word, the sentence).

**Size, honestly:** about 1,150 changed lines (plus or minus 250): kernel 20, blocks 110, server 220, template 6, tests 520, dashboard 90, records 180. About one and a half to two working days for one builder.

**What is not hidden.** A badge sits inside its card, not on its edge. In `half` the badge is twice the width of its label. A connector on a grid that wraps shows above the first row only. No look styles either yet.

---

## Seams with the icon work

The other session's change adds a block to the same catalogue and an asset kind. It shares these files with this plan: `crates/modules/blocks/src/layout.rs` (the list in `defs()`), `fixtures.json`, `crates/core/tests/catalogue.rs` (`PAGE_TYPES` and the counts), `crates/server/tests/catalogue_snapshots.rs` (the count of layout entries), `crates/server/tests/layout_render.rs` (the type lists), the generated `schemas.json` and `layout_catalogue.json`, `crates/core/tests/fixtures/page_ops.json`, `KERNEL.md`, and, if it adds an operation, the three lists of kinds (`KINDS` in `crates/core/src/site/change.rs`, `KINDS` in `web/dashboard/src/lib/pageOps.ts`, `kinds` in `page_ops.json`). Neither part of this plan adds a kind.

- **Part A and the icon change may merge in either order.** Part A touches the style vocabulary and the theme, not the list of blocks. Whichever comes second regenerates the generated goldens; it never merges them by hand.
- **Part B is cut from `dev` after both.** It then adds its entry after the icon's and resolves the shared counts once.
- **What they share by design.** Part A's rule lets any leaf declare `size`, and Part B's lets a leaf declare `surface`; the icon block can take either later with one word on its entry. The `list` block's marker and the icon block's `name` must read one list of names.
- Pull request #805 (the assistant's answers as views) is open and may touch `crates/core/src/agent/turn.rs`; the sentences here are appended lines.

## What the two sketches gain

By the record's own strict table no section turns from "in part" to "whole" through either part alone, because every remaining section also lacks a drawing, a marker, an overlap or motion linked to scroll. What each part removes:

| Section | Part A | Part B | Still missing after both |
|---|---|---|---|
| Notebook header | the ivory ground | | staying in view (12) |
| Notebook 1, counter 1 (heroes) | the statement's size | | the moving desk (11, 10, 1); page-local state (7) |
| Notebook 2, today | four panels in four colours | | drawings (1), tilt and shape (10) |
| Notebook 3, counter 4 (steps) | heading sizes | the number as a badge, the line as a rail | the badge on the card's edge (10), the line drawn as the page scrolls (11) |
| Notebook 4, industries | each pill its own colour | a pill as a badge that links | tilt (10) |
| Notebook 5, why | the heading's size | | the drawn underline (14), the torn outline (10) |
| Notebook 6, counter 6 (roadmap) | a colour per column | the state labels, full, half and outline | list markers (6) |
| Notebook 8, request | the panel's own colour | the "free" mark as a sticker, in the flow | the starburst drawing on the corner (1, 10) |
| Counter 2, industries | a colour per card only if the cards are rebuilt as boxes | | the rail (9), state (7), drawings (1), container width (13) |
| Counter 3, today | the band's heading at its size | | nothing (it was whole) |
| Counter 8, request | | | the fields as one bar (8), icons (1) |
| Counter header | | | a quiet call to action (15) |
| Every heading on both pages | its size | | |

## What waits

| # | Missing thing | What it would need |
|---|---|---|
| 6 | `list` with a marker per item | The shape above: a leaf block and a template; no kernel. After the icon work |
| 7 | Page-local state, `input` and `select` outside a form | A Binding that reads a value the visitor set and an Action that writes it; it needs script on the public page that is more than decoration, so a new public promise and a kernel change |
| 8 | `field` nodes inside `form` | The form block becomes a container of field leaves; its action must still know exactly what it posts; a version 2 of the form, not an edit |
| 9 | A layout block `rail` | One container in the blocks module with scroll snap in CSS; the previous and next buttons need script within the 2 KiB budget, or it ships without them |
| 10 | `overlap`, `tilt`, `shape` | Three Style keys with steps; overlap needs a phone and right-to-left proof that nothing covers text; shape is a small fixed set of outlines |
| 11 | Motion beyond `enter` and `hover` | Scroll-linked progress, a stagger over children and a loop as motion steps in the same CSS-only way as `enter`, under the same reduced-motion check; the second audit puts scroll-linked motion in the first tier |
| 12 | `sticky` | A Style key on the header slot first, which waits for the chrome as nodes; then a pinned scene |
| 13 | `Responsive` by container width | A second axis beside screens: container queries, with the container named by the layout block |
| 14 | An inline mark | The shape above: the renderer and one rule; no kernel |
| 15 | `kind` on the header's call to action | One optional prop on the chrome block, mirroring `button.kind` |
| A | A device frame around children or a picture (second audit) | A container in the blocks module with two fixed frames; every hero uses one |
| B | `span` on a grid child (second audit) | A Style key the child takes and its grid reads; a rule for phones |
| D | Tilt in depth (second audit) | With `tilt` in piece 10; one sketch uses it |

## The founder's decisions

None of these migrates stored pages, and none changes what an existing site shows.

1. The `core-change` label on each of the two pull requests.
2. A new public promise: a site may set six colours, three blends and a page ground of its own, and the platform keeps text readable on each (E8, E11 to E15).
3. A pack that holds a style word this version cannot read is refused, where today it is applied without that block's style (E18).
4. One more type step is added to derivation v1's data rather than starting a new derivation version (E3).
5. No second colour key `tone`: `surface` is the one key (E9). This departs from the wording of the research record.
6. One pull request or two for Part A (E1).
7. Whether any shipped pack, piece or the proof site adopts the new steps (E22); the default is no.
8. The Persian wording of the new labels.
9. The theme form shows one more group, so five dashboard screenshots are renewed.

## Checked while writing

- Read on `dev` at `5dc096b5`: every file, type, function and test this plan names as existing. Tests marked new, and the files marked new, do not exist yet.
- A script over every pack file in the repository (23 files, 407 blocks, 59 with a style) and over the two research packs (174 blocks, 72 with a style) found no block style that today's reader would drop. It mirrors the vocabulary in Python; the Rust test of Task A1 is the proof.
- Arithmetic in Python, not in the kernel's code: ivory `#FFF8ED` is inside the paper range; near-black text reads at 10 to 1 or better on every default tone; luminance along a two-stop sRGB blend was convex in five pairs tried, with the darkest point inside the blend in three; a blend to its own shade passed in 2,880 sampled cases. The tests of Task A6 are the proof.
- Not run in a browser: the two blend rules, the badge's rules and the rail. Tasks A11 and B9 prove them; each states the contract a changed rule must keep.
- Not determined: the exact kernel line counts; whether exactly five dashboard screenshots move; how the settings form draws a group three levels deep; the icon work's own plan.
