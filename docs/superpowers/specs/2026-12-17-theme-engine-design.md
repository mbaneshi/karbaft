# Theme engine: one engine, many looks

**Date:** 2026-12-17 · **Status:** draft for discussion with the founder. Only the page budget (§5) is decided (FD-51).
**Builds on:** UI catalog (FD-27), Rangnameh and the Composer (FD-18), ADR 0021. **Evidence:** a clickable preview on a local KarBaft site (`~/.local/share/karbaft-ops/experiments/showcase`) and the research report `reports/Owner design options benchmark.md`.

## 1. Intent
Owners judge KarBaft by how their site looks. Give them rich, modern, Persian-native looks they can try and switch without losing content, inside guardrails (readable contrast, RTL, phones).

## 2. Approaches
| | How | Trade-off |
|---|---|---|
| A | One template set per theme | Unique looks; every block is rebuilt per theme and drifts |
| **B (recommended)** | A look is a named set of token values, plus optional motif and section variants | One set of blocks; looks are less radically different |
| C | Free canvas | Anything is possible; breaks phones, RTL and AI editing; ruled out by FD-18 *(lifted, 28 December 2026, FD-80)* |

The page copies on the eight preview sites are approach A by hand. They are temporary.

## 3. What an owner chooses
| Choice | Values |
|---|---|
| Industry kit | the packs; sets the defaults below |
| Look | 12 to start: soft, minimal, civic, dark, editorial, luxury, bento, neo-brutalist, nature, haft-rang, girih, Orosi |
| Brand colour | one or two; schemes are derived and contrast-checked |
| Font pair and density | self-hosted fonts only |
| Layout per section | 2 to 4 variants sharing one content shape |
| Motion | none, calm, lively; the visitor's reduced-motion setting wins |

Changing any choice never deletes or rewrites content.

## 4. Engine
- Derivation stays once, in Rust (`core::theme`). `theme` gains `look`; border, depth and surface tokens, reserved in the catalog spec, are added.
- A look = token values + optional **motif** (pattern, frame, divider as SVG) + default section variants.
- Section variants belong to block definitions, not to looks.
- A new derivation version, so existing sites do not change until their owner chooses.
- Preview is the real renderer with the unsaved choice (FD-27: faithful, no side effects).

## 5. Page budget (FD-51)
All script loaded automatically, gzipped, first view on a phone:

| Tier | Script | Total first load |
|---|---|---|
| Calm | 10 KB | 350 KB |
| Lively (default) | 35 KB | 800 KB |
| Showcase | 100 KB | 1.5 MB |

Heavy parts (map, 3D, video) load on tap or when visible, with a still fallback and their own cap. Each catalog entry declares its size; the server adds them per page and CI fails above the cap. The 2 KiB test in `crates/server/tests/public.rs` stays until this accounting exists.

## 6. Order
1. `look` token sets for soft, minimal, civic and dark; owner picks a look with live preview.
2. Editorial, luxury, bento, neo-brutalist, nature; section variants for hero and product list.
3. Motifs: haft-rang, girih, Orosi.
4. Size accounting and the Composer controls.

## 7. Open points for discussion
- Is a set of looks enough, or must an owner be able to change single tokens (shape, shadow, pattern)?
- Which industries and looks matter first?
- How different must two sites in one industry look?
- Which further fonts to vendor (the preview uses one family only).

## 8. Not shown by the preview
The preview switches looks in the browser with hand-written CSS; it does not use `core::theme`, has no contrast guard on the free colour picker, and uses one typeface. Looks differ mainly in colour, shape, weight and the hero, less in layout. No real phone, slow network or owner has tried it.

## 9. Founder's notes, 2026-12-17 (to be discussed, not decided)
- **Dashboard quality** is far below Cloudflare, Vercel, Apple, Google, Anthropic, ChatGPT, Jira. ReUI-level quality should be central.
- **Desktop-only power features** are acceptable: drag and drop, live preview.
- Cross-cutting: functionality, usability, accessibility, keyboard shortcuts, SEO.
- Conversational arranging of pages; template building.
- Demos and previews on the landing page.
- Extension: each new idea is an addition (look, section, effect, pack, module). The blocker: modules cannot add page sections (ADR 0026, approach C).
