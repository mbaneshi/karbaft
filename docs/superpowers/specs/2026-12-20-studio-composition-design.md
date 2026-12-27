# Studio: a composition as typed data — foundation design

**Date:** 2026-12-20 · **Status:** draft for the founder and for the deep design review asked for in #617. **Issue:** #617. **Box:** customer space (a module per site); rendering in the engine (`karb`) through `RenderPort`.
**Builds on:** `2026-12-17-render-service-design.md` (stills through takumi, templates and slots), `2026-12-17-revenue-circulation-design.md` (`RenderPort` for video), `2026-12-18-envelope-design.md` (files as envelopes), the content engine draft (FD-49, PR #362), ADR 0001, 0006, 0016, 0022, 0025.
**Inspired by:** OpenChatCut (AGPL-3.0), an agent-native video editor on Node, Electron and Remotion. We take the idea and the tool vocabulary. We take no code.

> **Changed since (2026-12-27):** a first version is in `dev` as the `studio` module (`crates/modules/studio`, #617): carousels and one page template, drawn in-process. The rest of this draft is not built.

## 1. Intent

One document describes a poster, a carousel, a short video or an audio clip. A person and the agent edit it through the same changes, under the same Policy, and a renderer turns it into files. Video is one output among several.

This note covers **the document and its edits**, as pure code with no kernel dependency. Storage, kernel Commands, rendering, the editor and the agent loop are later stages (§7), each with its own issue, and none starts before the review in §8.

## 2. What is built now

A crate `crates/modules/studio` (`karb-module-studio`, Apache-2.0 like the other modules).

**The document**

- `Composition`: `format`, `kind` (`paged` or `timed`), optional `canvas`, optional `frame_rate`, `tracks`.
- `Track`: `id`, `kind` (`visual` or `audio`), `items`. Tracks are layers, bottom first.
- `Item`: `id`, `at` (a page, or a start and a duration), `content`, free-form `props`.
- `Content`: `media` (a stored file by id, optional `trim_start`), `text`, or `template` (a template id and named text slots, the shape the render service spec already uses).
- `validate()` returns every broken rule at once, each with a stable code (`studio.span.overlap`), a path (`tracks[0].items[1]`) and plain words.
- `Composition::schema()` gives a JSON Schema for forms, tools and the agent.

**Edits**

- `Op` is one change, written as `{"op": "place_item", "id": "...", "at": {...}}`. Eleven ops: `set_canvas`, `set_frame_rate`, `add_track`, `remove_track`, `move_track`, `add_item`, `remove_item`, `place_item` (move in time or to a page, and optionally to another track), `split_item`, `set_content`, `set_props`.
- `Composition::apply(&[Op])` applies a list of ops in order and returns a **new** composition. The rules are checked once, on the result. If an op fails, or the result breaks a rule, the caller gets an error naming the op or the rules, and the composition it started from is unchanged.
- `Op::schema()` gives the JSON Schema of an op.

The crate depends on `serde`, `serde_json` and `schemars` only. It does not depend on `karb-core`, is not registered in `modules/all`, has no `module.toml`, and changes nothing in the kernel, the server or the dashboard. Deleting the directory removes it.

## 3. Decisions in the document format

Each is a default, open to the review. The ones marked **costly later** are hard to change once compositions are stored.

| # | Decision | Why | Costly later |
|---|---|---|---|
| D1 | One document for all media, with `kind` choosing page or time placement | A carousel and a video share tracks, items, templates and the edits. Two formats would mean two editors and two tool sets | Yes |
| D2 | Time is an integer count of ticks, 705 600 000 per second | 24, 25, 30, 50, 60, 120 fps, the NTSC rates and 44.1, 48 and 96 kHz all divide it exactly, so edits never drift by rounding. Milliseconds cannot hold a 30 fps frame. Six hours stays below 2^53, so JavaScript reads every value exactly | Yes |
| D3 | Frame rate is a fraction (`num`/`den`) and must divide the tick base | 29.97 is exactly 30000/1001. A rate that does not divide (11 fps) is refused | Yes |
| D4 | On a visual track, start and duration are whole frames. Audio is free | A renderer never has to guess which frame an item starts on | Medium |
| D5 | Items on one track never overlap in time, and a track holds at most one item a page. Layering is done with tracks; the order of items inside a track carries no meaning | The simplest rule a person and a model can both keep, and the stacking order is never ambiguous. Transitions that need overlap would be an item property later | Medium |
| D6 | Ids are opaque strings (1 to 64 of letters, digits, `-`, `_`), unique across the whole document | An op can name any track or item by id alone. The caller supplies them; with the kernel they will be UUIDv7 (ADR 0001) | Low |
| D7 | `format: 1` and unknown fields are refused | A newer document is rejected loudly by an older build instead of being half-read. New fields mean a new format number and a migration | Medium |
| D8 | `props` is free-form JSON (at most 64 keys) | Position and style belong to the renderer and the template. Typing them now would freeze guesses | Low |
| D9 | Media is named by a storage id, never a path or URL | A render must not fetch arbitrary addresses (render service anti-goal). The id becomes an envelope id when that lands | Low |
| D10 | Hard limits: 64 tracks, 10 000 items, 20 pages, 8192 px a side, 10 000 characters a text, six hours, 500 ops a change | Bounds what a request or a model can make the renderer do | Low |
| D11 | A change is a list of ops applied as a whole, validated once at the end | Swapping two clips passes through an overlap; only the end state has to be valid. One change is also the natural unit for one saved version, one event and one approval | Medium |

Derived values are not stored: `duration()` is the end of the last item, `page_count()` the highest page plus one, `frame_count()` exists only when the duration sits on the frame grid.

## 4. Video spike (2026-12-20, local, not in the repo)

**Question:** can a template-driven video be made without Remotion or a browser, by drawing frames with takumi and encoding them with ffmpeg?

**Method.** A scratch program (not kept in the repo) built an HTML card for each frame (a gradient, a Persian title that fades and slides in, a Persian paragraph with a half-space, Persian digits and a Latin word, a progress bar), parsed it with takumi 2.23.2 `from_html`, rendered it at 1080×1920 with the vendored `themes/default/static/vazirmatn.woff2`, and wrote raw RGBA frames to ffmpeg 9.1 (`-f rawvideo -pix_fmt rgba -s 1080x1920 -r 30 -i - -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p`). 300 frames, which is 10 seconds at 30 fps. Machine: an M4 Max laptop that was busy with other builds (load average 10 to 21), so wall times swing widely.

| Check | Result |
|---|---|
| Output | A valid H.264 file: 1080×1920, 30 fps, 300 frames, 10.0 s, about 236 KB |
| Persian in a frame taken back out of the video | Correct by eye: joining, the half-space in «کسب‌وکار», «نمونهٔ», Persian digits, the Latin run in place, right alignment, gradient and rounded corners |
| Render time a frame | 3.4 to 11.4 ms across five runs (the spread follows the machine's load); parsing the HTML 0.05 to 0.26 ms |
| Whole job, render plus encode | 1.6 s, 1.6 s and 9.8 s in three runs with default threads; 3.4 s with ffmpeg held to two threads. So between 6 times faster than real time and about real time |
| Renderer peak memory | 38 to 40 MB at 1080×1920; 33 MB at 720×1280 |
| ffmpeg peak memory | 631 to 666 MB with default threads; 271 MB with two threads; 317 MB at 720×1280 |
| Program size | 11.3 MB for the spike binary with takumi inside |

**What this shows.** The path works for motion graphics made of text, shapes and gradients, and Persian text is right. The renderer is cheap; ffmpeg is where the memory goes, and its thread count changes that a lot.

**Not measured.** The `onprem` mini PC and a cloud VM (a small box may be several times slower a frame; that is a guess, not a number). Images and logos inside frames. Real camera footage (decoding and cutting source video is a different job from drawing frames). Sound and muxing. Shadows and blur. Videos longer than 10 seconds. Thousands of renders in one process.

**Open with ffmpeg.** It is a second program beside `karb`, so "one binary" becomes "one binary plus ffmpeg" on every host that renders video. The build used here is GPL (`--enable-gpl`, libx264); run as a separate process it does not change karb's licence, but shipping it has to be decided. An encoder inside the binary is the alternative and was not tried.

## 5. What this note does not decide

- **Where a composition is stored and how it is versioned.** The entity store keeps flat records with optimistic locking; a composition is a tree edited in many small steps. Options: one JSON field on an entity with a version counter, a side table of immutable versions, or a kernel primitive. Issue #617 loosely pointed at ADR 0011 for this; that ADR is about invoices and gapless numbering, so it is not a precedent. No ADR covers versioned documents yet.
- **How edits reach the event log.** One event per drag would flood a hash-chained log. D11 gives the unit (one applied change); whether each change, each saved version or each approved changeset writes the event is open.
- **Which ops become kernel Commands, and their autonomy levels.** The ops exist as pure functions. Which are `Auto` and which are `Ask` for an agent is not decided.
- **The render path for real footage and for sound.** §4 covers drawn frames only.
- **The editor.** A time line editor is a new class of UI for the catalog (FD-27). Time runs left to right even in an RTL interface; the rule is not written. (In the spike, a progress bar inside an RTL card filled from the right, which is what CSS does by default.)
- **AI senses.** The `ai` capability takes text and tools. Vision and speech input through Iranian providers or a local model are not designed.

## 6. What we take from OpenChatCut, and what we leave

| Take | Leave | Why |
|---|---|---|
| Tool vocabulary (split, move, set timing, captions) | Electron | KarBaft is one binary with a web dashboard |
| Template `propSchema` (it maps onto our slots) | Remotion | Source-available with a company licence; needs Node |
| Agent Skills layout, safe zones for captions, a verify script per feature | Foreign generation providers | Iranian providers only; foreign lane at most (ADR 0029) |

## 7. Stages after this one

1. Stills and carousels through the render service, taking a `paged` composition. Waits on the render service spec, which is still a draft.
2. Storage, kernel Commands and a browser preview. Waits on the storage and event log answers (§5).
3. Video render. The spike (§4) says the drawn-frames path is worth building; the mini PC measurement and the ffmpeg decision come first.
4. Captions and audio with a local whisper.
5. The agent edit loop with vision input.

## 8. Questions for the review

Listed in #617: which stage earns money first for the current sales path; whether D1 to D5, D7 and D11 are right; kernel primitive or module; event log batching; the render path and its fallback; the Iranian path for vision and speech; the editor in the UI catalog; overlap with the content engine, the render service, the asset library and the envelope; and where this sits in the FD-42/FD-43 order or `PARKING.md`.

## 9. Verification

`cargo test -p karb-module-studio`: 35 tests. 4 on time and frame rates; 16 on the document (valid carousel, video and audio-only compositions, JSON round trip, wire shape, refused unknown fields, every rule code, limits); 15 on edits (building from nothing, every op, every refusal code, a change that passes through an invalid state, the starting composition left unchanged, the wire shape of ops). `cargo clippy -p karb-module-studio --all-targets --locked -- -D warnings` and `cargo fmt --all --check` are clean. The workspace suite was not run locally; CI is the gate for it.

## 10. Stage S1: one carousel end to end (2026-12-22)

Built on top of the document, in the same crate and in the server and dashboard.

- **Module.** `crates/modules/studio` is a karb module (`module.toml`, `Studio`), behind the build feature `studio` of `karb-modules` and `karb-server`. The feature is in the default set of the workspace and not in the production build, which names its features one by one.
- **Record.** `studio_composition`: a title and the document. Its generated create, update and delete check the document with the same rules as an edit.
- **Edit.** `studio_composition.change` takes `{id, base, ops}`: the ops are applied as a whole on the version the caller saw. A stale `base` is a conflict. It is `Ask` for an agent and offers a dry run (`{before, after}`, nothing written), so an agent's edit can be filed as a proposal (ADR 0037).
- **Versions.** The record declares `VERSIONED`, so every save writes a version to the document store of ADR 0043, numbered by the record's own version. This replaces the history the first draft would have kept itself.
- **Presentation.** The renderer reads five props (`background`, `role`, `color`, `size`, `align`; `src/present.rs`) and accepts a fixed set of values for each. Text starts at the right. Titles are drawn above bodies. A page draws at most 8 texts and 2000 characters. A canvas is drawn up to 4096 pixels a side and 2 073 600 pixels in all (1080 by 1920), so that drawing stays inside the site unit's memory limit.
- **Renderer.** A port, `PageRenderer::render_page(composition, page) -> PNG`, with one adapter: takumi 2.23.2 in-process with the vendored Vazirmatn (crate feature `takumi`). A page is drawn whole or not at all: a character the font has no shape for, or text that does not fit the page at its size, refuses the page with a code, a count or a page number, and never the text.
- **Preview and export.** `GET /v1/studio/compositions/{id}/pages/{page}/preview` and `POST /v1/studio/compositions/{id}/export` (`crates/server/src/api/studio.rs`). Both draw through `render_page`. At most two pages are drawn at a time in the process, with a wait limit; a preview carries an `ETag` of the record's version, so an unchanged page is answered with `304`. The export needs the record's write permission and `storage:write`, draws and stores one page at a time as a file of the site's own storage (`carousel-<end of id>-v<version>-<page>.png`), and answers the file ids. It is all or nothing: a failure removes the pages already stored. The store re-encodes every image to drop metadata, so an exported file has the same pixels as the preview.
- **Screen.** `web/dashboard/src/routes/studio`: a list, and a page per carousel with its pages as the server draws them, the chosen page's title, text and background, and the export. Edits are saved as the person types and when the screen is left.

**What this slice covers, and what later slices add.** This slice is text on a coloured page. Later slices, each with its own issue under #802, add: pictures in a page (media items) and templates; reordering pages; renaming and deleting a carousel from the studio screen (today through the record's own screen); history, revert and pin for a carousel through the `document.*` commands, with the ops of each change (both need the kernel to know this kind); replacing an earlier export of the same version (each export adds files today); and the wallet charge for a render.

## 11. The first template: `tip@1`

- **Data.** `crates/modules/studio/templates/tip@1.json` with five drawings, shipped in the binary. It declares the sizes (1080 by 1350 and 1080 by 1920), the layouts `cover`, `body` and `closing`, their slots and boxes, and the furniture (site mark, page number, drawing, a rule). A test pins its bytes; a change is a new version.
- **A page** is one item with `Content::Template {template: "tip@1/<layout>", slots}`. Props: `ground` (`page`, `primary`, `accent`), `drawing` (cover only), `page_number` (body only). Plain-text props and anything else the layout has no place for are refused.
- **The site's look** (`crates/server/src/studio_brand.rs`): name, address (the host of `base_url`), logo, fonts and light-mode colours, read when a page is drawn and not stored in the composition. The drawings are repainted in the site's colours.
- **Words that do not fit** are refused by the composition's own check, so a person's save, an agent's dry run and the generated create and update give the same code and the slot's place (`pages[N].slots.<name>`). The check measures in every face a theme can choose, at its widest weight, so a change of theme does not break a saved page. The site's name and address are checked when a page is drawn.
- **Lines.** The last two words of a paragraph are held together, so no paragraph ends with one word alone on a line.
- **A new carousel** (`GET /v1/studio/templates/tip/starter`) has five filled pages, worded for the trade of the site's industry pack (`templates/tip-examples.json`; dental, law office, salon, mobile shop, surveyor, else neutral). The wording is not part of the pinned template.
- **Not built:** changing an existing carousel from blank to `tip`, or back; more than one template. The drawings are dental or general; there is none for the other trades.
