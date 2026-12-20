# Studio: a composition as typed data — foundation design

**Date:** 2026-12-20 · **Status:** draft for the founder and for the deep design review asked for in #617. **Issue:** #617. **Box:** customer space (a module per site); rendering in the engine (`karb`) through `RenderPort`.
**Builds on:** `2026-12-17-render-service-design.md` (stills through takumi, templates and slots), `2026-12-17-revenue-circulation-design.md` (`RenderPort` for video), `2026-12-18-envelope-design.md` (files as envelopes), the content engine draft (FD-49, PR #362), ADR 0001, 0006, 0016, 0022, 0025.
**Inspired by:** OpenChatCut (AGPL-3.0), an agent-native video editor on Node, Electron and Remotion. We take the idea and the tool vocabulary. We take no code.

## 1. Intent

One document describes a poster, a carousel, a short video or an audio clip. A person and the agent edit it through the same Commands, under the same Policy, and a renderer turns it into files. Video is one output among several.

This note covers **the document only**. Storage, commands, rendering, the editor and the agent loop are later stages (§6), each with its own issue, and none starts before the review in §7.

## 2. What is built now

A crate `crates/modules/studio` (`karb-module-studio`, Apache-2.0 like the other modules) with pure types:

- `Composition`: `format`, `kind` (`paged` or `timed`), optional `canvas`, optional `frame_rate`, `tracks`.
- `Track`: `id`, `kind` (`visual` or `audio`), `items`. Tracks are layers, bottom first.
- `Item`: `id`, `at` (a page, or a start and a duration), `content`, free-form `props`.
- `Content`: `media` (a stored file by id, optional `trim_start`), `text`, or `template` (a template id and named text slots, the shape the render service spec already uses).
- `validate()` returns every broken rule at once, each with a stable code (`studio.span.overlap`), a path (`tracks[0].items[1]`) and plain words.
- `json_schema()` for forms, tools and the agent.

It depends on `serde`, `serde_json` and `schemars` only. It does not depend on `karb-core`, is not registered in `modules/all`, has no `module.toml`, and changes nothing in the kernel, the server or the dashboard. Deleting the directory removes it.

## 3. Decisions in the document format

Each is a default, open to the review. The ones marked **costly later** are hard to change once compositions are stored.

| # | Decision | Why | Costly later |
|---|---|---|---|
| D1 | One document for all media, with `kind` choosing page or time placement | A carousel and a video share tracks, items, templates and the edit commands. Two formats would mean two editors and two tool sets | Yes |
| D2 | Time is an integer count of ticks, 705 600 000 per second | 24, 25, 30, 50, 60, 120 fps, the NTSC rates and 44.1, 48 and 96 kHz all divide it exactly, so edits never drift by rounding. Milliseconds cannot hold a 30 fps frame. Six hours stays below 2^53, so JavaScript reads every value exactly | Yes |
| D3 | Frame rate is a fraction (`num`/`den`) and must divide the tick base | 29.97 is exactly 30000/1001. A rate that does not divide (11 fps) is refused | Yes |
| D4 | On a visual track, start and duration are whole frames. Audio is free | A renderer never has to guess which frame an item starts on | Medium |
| D5 | Items on one track never overlap; layering is done with tracks | The simplest rule a person and a model can both keep. Transitions that need overlap would be an item property later | Medium |
| D6 | Ids are opaque strings (1 to 64 of letters, digits, `-`, `_`), unique across the whole document | A command can name any track or item by id alone. The caller supplies them; with the kernel they will be UUIDv7 (ADR 0001) | Low |
| D7 | `format: 1` and unknown fields are refused | A newer document is rejected loudly by an older build instead of being half-read. New fields mean a new format number and a migration | Medium |
| D8 | `props` is free-form JSON (at most 64 keys) | Position and style belong to the renderer and the template. Typing them now would freeze guesses | Low |
| D9 | Media is named by a storage id, never a path or URL | A render must not fetch arbitrary addresses (render service anti-goal). The id becomes an envelope id when that lands | Low |
| D10 | Hard limits: 64 tracks, 10 000 items, 100 pages, 8192 px a side, 10 000 characters a text, six hours | Bounds what a request or a model can make the renderer do | Low |

Derived values are not stored: `duration()` is the end of the last item, `page_count()` the highest page plus one, `frame_count()` exists only when the duration sits on the frame grid.

## 4. What this note does not decide

- **Where a composition is stored and how it is versioned.** The entity store keeps flat records with optimistic locking; a composition is a tree edited in many small steps. Options: one JSON field on an entity with a version counter, a side table of immutable versions, or a kernel primitive. Issue #617 loosely pointed at ADR 0011 for this; that ADR is about invoices and gapless numbering, so it is not a precedent. No ADR covers versioned documents yet.
- **How edits reach the event log.** One event per drag would flood a hash-chained log. Edits need batching (one event per saved version, or per approved changeset).
- **Which commands exist and their autonomy levels.** OpenChatCut's split of 122 edit tools and 23 read-only ones suggests the shape; the list is not written.
- **The render path for video.** Frames from takumi piped to ffmpeg is a hypothesis. Only stills were measured.
- **The editor.** A time line editor is a new class of UI for the catalog (FD-27). Time runs left to right even in an RTL interface; the rule is not written.
- **AI senses.** The `ai` capability takes text and tools. Vision and speech input through Iranian providers or a local model are not designed.

## 5. What we take from OpenChatCut, and what we leave

| Take | Leave | Why |
|---|---|---|
| Tool vocabulary (split, move, set timing, captions) | Electron | KarBaft is one binary with a web dashboard |
| Template `propSchema` (it maps onto our slots) | Remotion | Source-available with a company licence; needs Node |
| Agent Skills layout, safe zones for captions, a verify script per feature | Foreign generation providers | Iranian providers only; foreign lane at most (ADR 0029) |

## 6. Stages after this one

1. Stills and carousels through the render service, taking a `paged` composition.
2. Storage, edit Commands and a browser preview.
3. Video render, after a spike on frames plus ffmpeg (speed, memory, ffmpeg licence and size, Persian text, the `onprem` mini PC).
4. Captions and audio with a local whisper.
5. The agent edit loop with vision input.

## 7. Questions for the review

Listed in #617: which stage earns money first for the current sales path; whether D1 to D5 and D7 are right; kernel primitive or module; event log batching; the render path and its fallback; the Iranian path for vision and speech; the editor in the UI catalog; overlap with the content engine, the render service, the asset library and the envelope; and where this sits in the FD-42/FD-43 order or `PARKING.md`.

## 8. Verification

`cargo test -p karb-module-studio`: 20 tests (4 on time and frame rates, 16 on the document: valid carousel, video and audio-only compositions, JSON round trip, wire shape, refused unknown fields, every rule code, limits). `cargo clippy -p karb-module-studio --all-targets -- -D warnings` is clean.
