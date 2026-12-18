# Image render service: slides and cards from data — design note

**Status:** draft note for founder review (2026-12-17). Local only: not pushed, no PR. **Box:** engine (`karb`) for the in-process adapter; control room only if a shared remote adapter is ever built. **Builds on:** the content engine draft (FD-49, `2026-12-15-content-engine-design.md`, open PR #362, not on `dev`), the revenue circulation spec (`2026-12-17-revenue-circulation-design.md`, which names a `RenderPort` for video), the render research note (`docs/research/2026-12-13-render-and-browser-tools.md`). **Build starts:** not before the founder says go and the FD-42 order reaches it. Writing this note starts nothing.

## Why

The founder asked for a way to turn a business's own content into ready-to-post images (a 12-slide carousel was made by hand today as a trial). The idea he raised: make it a separate service, so each business can send its context and, later, a prompt.

The repo already chose where context lives. FD-49 puts content work inside each business's own site: the engine reads that business's data, drafts, asks the owner to approve, and spends from its wallet. Personal data stays out of prompts. This note keeps that and splits off only the part that does not need business data: turning finished text into pictures.

## What the spike showed (2026-12-17, local, not in the repo)

`takumi-cli` 0.3.4 (a command-line wrapper around the takumi Rust renderer) rendered all twelve trial slides from the same HTML that Headless Chrome rendered, using the vendored `themes/default/static/vazirmatn.woff2`. Each slide was then compared with its Chrome render.

| Check | Result |
|---|---|
| Persian joining, ZWNJ, ezafe, Persian digits | Correct by eye |
| Latin run (`https`) inside Persian, wrapped in `<bdi>` | Correct |
| `text-wrap: balance`, flex, card layout | Worked; the balanced wrap avoided an orphan word that Chrome left |
| Time and peak memory, one run each | about 0.01 s and 26 MB, against 1.7 s and 235 MB for Chrome via `htmlshot` (that figure includes its `bun` launcher) |
| Layout against Chrome, all 12 slides | Positions and line breaks match. 0.2 to 0.3% of pixels differ beyond a 10% colour tolerance on every slide, and a diff image of the worst one (slide 1) shows only glyph-edge anti-aliasing |
| Repeatability | Slide 7 rendered three times gave byte-identical PNGs, and the same checksum as the earlier run |
| Warnings | None, on all 12 slides |
| In-process crate (`takumi` 2.23.2, release build, scratch program outside the repo) | All 12 slides in one process in 85 ms (the first 14 ms, the rest 4 to 8 ms), 33 MB peak memory for the whole process. 11 of the 12 PNGs are byte-identical to the command-line tool's output (the twelfth differs only by the arrow, below), and three re-runs of slide 7 gave identical bytes |
| Symbol glyph | The cover's swipe arrow `←` is **not in the vendored Vazirmatn**. The command-line tool drew it with a built-in fallback font; the in-process crate, with only Vazirmatn registered, drew nothing at all. takumi's own `uncovered_characters` reports exactly that character on the cover and nothing on the other slides. (An earlier version of this note wrongly said takumi drew the arrow with Vazirmatn.) Templates draw symbols as SVG, and slot text is checked with `uncovered_characters` before rendering |
| Binary | 17.5 MB CLI |

**Not verified:** gradients and shadows (none used); long-running behaviour of the in-process crate (12 renders in one process were measured, not thousands); any machine other than one Mac; memory growth over many renders. The research note's warning about fast version churn still stands.

## Goals

- Turn a template id plus slots into PNG files, in-process, on both deploy targets.
- Hold no business data after the call.
- Keep Persian correct: joining, bidi, digits, the vendored font.
- Metered and capped through the wallet (FD-20).

## Non-goals (now)

- Our own image or video models. Video (the revenue spec's templated walkthrough) is a later sibling.
- A free-form designer. Templates are data we ship; owners pick one and fill it.
- Posting. Publishing belongs to the publisher port in FD-49.

## Anti-goals (a success that is still a failure)

- One shared service that holds every business's private context.
- A raw "send any prompt" endpoint.
- A foreign service on the render path (FD-21).
- A render that fetches arbitrary URLs.

## Design

### Port

`RenderPort`: `render(template_id, locale, slots, brand) -> files`.

- `template_id` names a versioned template shipped as data (for example `carousel.ten-signs@1`). It fixes the canvas (for example 1080×1350) and which slots exist.
- `slots` are named text values (title, body, test, counter) with length limits the template declares. Persian digits are converted before rendering by the existing `fa_digits()`.
- `brand` carries colours, a logo by storage media id, and a font choice from the vendored set.
- Output is one PNG per slide plus a manifest. Nothing is stored by the renderer.

The revenue spec already lists a `RenderPort` for video. Decision for the builder: extend that port with an image mode, or add a sibling `ImagePort`. Either way the same two adapters apply.

### Adapters

1. **In-process (default):** takumi inside `karb`. Works on `cloud` and `onprem` alone, which "every feature works in both" requires.
2. **Remote (optional, later):** the same request over HTTP to a render service. Useful only if the control room wants one shared renderer or a small box cannot afford the memory. Not needed to ship.

### Where the words come from

The site's own engine (FD-49) reads that business's data, applies a **prompt pack** (versioned, hashed files: system rules, named inputs, output shape, evaluation set) and writes the slot text. "Prompt later" means choosing a pack and filling its inputs. Raw prompts are not accepted, because they are a quality, cost and injection risk. Only the finished slot text and brand cross to the renderer.

### Rules for any remote adapter

- Requests are signed (the control room's existing signing, `fleet-proto`), per site.
- Wallet metering per render; a per-site daily cap.
- Allowlist of templates and canvas sizes; maximum slots and lengths.
- Images only by media id; no URL is ever fetched (server-side request forgery).
- No request body is logged. No business name, phone or lead data in slots by design; the FD-49 redaction list applies before any AI step upstream.
- Nothing persists after the response.

## Approaches

| Approach | Trade-off | Verdict |
|---|---|---|
| A. In-process only | Smallest; works everywhere; no shared state | Enough to ship first |
| B. In-process default, optional remote adapter behind the same port | Same as A, plus room to share a renderer | **Recommended** |
| C. A shared multi-tenant service holding context and prompts | Convenient for the owner of the service | Rejected: conflicts with FD-49 and onprem |
| D. Keep headless Chrome | Pixel-perfect today | Too heavy for small boxes; kept only as an on-demand worker for hard cases |

## Open questions for the founder

1. Is FD-49's per-site engine approach approved (PR #362 is still a draft)?
2. Is the first template the "ten signs" clinic carousel, or something from a customer's own content?
3. Image mode inside the video `RenderPort`, or a sibling port? (builder's call unless the founder cares)

## Acceptance (when built)

- The trial slides render byte-for-byte stable across runs with the pinned crate version (shown for one slide in the spike; to be shown for all twelve).
- The 12 trial slides match the Chrome renders within a stated pixel tolerance, checked by a script (the spike reached 0.2 to 0.3% of pixels differing beyond a 10% colour tolerance, by a hand-run ImageMagick `compare`).
- Peak memory and time are measured and recorded in `docs/metrics.md`.
- A slot containing HTML, a URL or a 10 MB string is refused or escaped, never fetched or crashed on.
- Slot text is checked with takumi's `uncovered_characters` before rendering: a character that no registered font draws (like `←` in Vazirmatn) is refused or replaced, never rendered as a blank or a box.
- The conformance run covers Persian digits, ZWNJ, a Latin run and a long title.

## Related

FD-49 content engine (#362) · `2026-12-17-revenue-circulation-design.md` (`RenderPort`) · `docs/research/2026-12-13-render-and-browser-tools.md` · FD-20 wallet · FD-21 Iranian critical path · FD-41 build in-house.
