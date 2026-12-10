# Karbaft brand identity v1.0

The approved logo set for Karbaft's own surfaces (its dashboard look, karbaft.ir and the Bale bot). Spec: `docs/superpowers/specs/2026-12-09-brand-identity-v1-design.md`. This folder sits outside every engine crate. The engine `karb` is Karbaft-branded since FD-33, but these assets stay here, applied as configuration, not built into a crate.

## Palette (final)

| Name | Hex | Use |
|---|---|---|
| Deep turquoise | `#006B70` | primary buttons, brand text and focus ring on light |
| Bright turquoise | `#38C8BE` | brand text and inverse surfaces on dark |
| Saffron | `#F2B84B` | call-to-action fill with ink text; never text or a thin line on light (1.70:1) |
| Ivory | `#FFF8ED` | light page |
| Charcoal teal (ink) | `#11262D` | text on light, raised surface on dark, the icon tile |
| Emerald | `#159A80` | symbol arm; marks only, not text |
| Coral | `#E76F51` | marks only, not text |
| Lapis | `#2855A6` | info state |

The dashboard's roles live in `design/tokens/` (neutral names: `ink`, `ivory`, `teal`, `saffron`, `lapis`) and pass the contrast gate in `crates/server/src/tokens.rs`.

## Files

| File | What |
|---|---|
| `symbol-light.svg`, `symbol-dark.svg`, `symbol-mono.svg` | the symbol, 120 x 120 grid |
| `lockup-light.svg`, `lockup-dark.svg` | symbol, Latin and Persian wordmarks |
| `app-icon.svg` | the symbol on a rounded ink tile, 512 x 512 |
| `avatar-512.png` | the bot avatar (square ink tile; Bale crops it to a circle) |

The script also writes the dashboard's `web/dashboard/static/favicon.svg` and `static/icons/*.png`.

Every word is outlined (no `<text>`, no font reference): «کاربافت» from the vendored Vazirmatn at weight 700, "Karbaft" from Vazirmatn at 800. To use other Latin outlines, replace the Latin face in `build.py` and rebuild.

## Rebuild

From the repo root (Python through `uv`; cairosvg needs the cairo library, e.g. `brew install cairo`):

```sh
uv run --with fonttools --with brotli --with uharfbuzz --with cairosvg \
    python -I brand/karbaft/build.py
```

The output is deterministic; `web/dashboard/src/lib/brand-assets.test.ts` checks it.

## Manual steps (not automated)

- **Bale bot photo:** set the `@KarBaftBot` photo by hand in Bale from `avatar-512.png`. An API for it is unverified.
- **Trademark check:** similarity to existing marks is unchecked; that search is the founder's.
- Business-card and e-mail signature templates are out of scope for v1.0; nothing personal lives in this folder.
