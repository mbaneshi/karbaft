# Karbaft Brand Identity v1.0 — design

Date: 2026-12-09 · Status: **approved (FD-28); built in #124** · Box: Karbaft's own surfaces (dashboard look, karbaft.ir, bot avatar); the engine stays brand-independent (FD-24; amended by FD-33: the engine is `karb`, Karbaft-branded)

Decided by the founder on 2026-12-09: the symbol and palette of `karbaft_complete_marketing_asset_kit.html` (plan B, "Modular Intelligence") are **final** and become Brand Identity v1.0; option 2, recolour the dashboard now, with a recorded limited exception to FD-18; reuse ADR 0021 and the DTCG tokens; WCAG contrast enforced; locally hosted Vazirmatn only; keep Ground brand-independent; preserve behaviour; regenerate visual baselines; keep business-card and signature details configurable; the Persian name is «کاربافت».

## 1. Intent and scope

One consistent identity across the dashboard, karbaft.ir, the PWA manifest, the favicon and the `@KarBaftBot` avatar, built on the existing token system rather than beside it. **In:** token values and manifests, karbaft.ir's own site-theme data, favicon and PWA assets, the logo files, the avatar, the contrast gate, baselines. **Out:** new components (one forced one-line edit aside, §2a.5), the catalog and Composer (FD-18/FD-27 work stays after H0-4), changing the engine's five presets, business-card and signature templates, trademark search (the founder's task).

## 2. Findings

| Question | Finding | Consequence |
|---|---|---|
| What are the presets? | `crates/core/src/theme/presets.rs`: `orosi` (16235a / c8553d), `firouzeh` (17323a / 006b70), `anar`, `zafaran` (1f3a5f / f5d547), `sang`. They are neutral names for *customer* sites and are gated at every released derivation version (`v1_snapshot.txt`) | Do **not** edit them. `firouzeh` is the nearest relative (its accent equals the kit's deep turquoise) but its primary differs; karbaft.ir's own site theme is a `custom` pair, which is data, not engine code |
| How is the dashboard themed? | `design/tokens/*.json` → `web/dashboard/scripts/tokens.mjs` → CSS; `crates/server/assets/tokens/dashboard.json` is read by the contrast gate (`tokens.rs`, `PAIRS` in `theme/derive.rs`) | Edit manifests, run `pnpm tokens`, let the existing gate decide |
| Fonts | Vazirmatn is vendored (variable, `wght` axis) and contains the Latin glyphs for "Karbaft" as well as the Persian for «کاربافت». The kit loads Google Fonts (a hard-constraint violation) | Drop all four external families |
| Favicon / PWA | Both HTML shells use `href="data:,"`; no web manifest exists | Add them to the dashboard; public sites get no Karbaft icon (engine rule) |

## 2a. Answers to the builder check (my calls unless marked)

1. **karbaft.ir's own site theme moves too** (you asked for the website). `sites/karbaft.ir/pack.json` and the `karbaft` entry of `web/dashboard/e2e-site/brands.json` change together; today both hold `#17323A` / `#006B70`. Proposed pair: primary ink `#11262D`, accent saffron `#F2B84B`. The site derivation decides: if it refuses the accent, the fallback is the current deep turquoise `#006B70`. This needs `pnpm e2e:site:update` (Docker) on top of the dashboard baselines. Data only, no engine code.
2. **The dashboard is embedded in every binary** (`rust_embed` of `web/dashboard/build/`, served at `/admin`), so every site's dashboard, on-prem included, carries the Karbaft name and icon. This matches the baseline ("dashboard with Karbaft's", fixed look), so it is recorded as deliberate. A white-label overlay is out of scope; operator-name copy already comes from `[operator]`.
3. **Card and signature templates are not built here.** The kit stays out of the repo (it loads Google Fonts and holds sample personal details). `brand/karbaft/` holds only the symbol, lockups, app icon and avatar. Nothing personal is baked in, which is how "keep configurable" is met for now.
4. **`PAIRS` (engine code, snapshot-gated) gets no new pair.** Extra checks live in the dashboard test in `crates/server/src/tokens.rs`.
5. **A component edit is forced.** `accent.default` is used by the bazdid tab underline (`routes/bazdid/+layout.svelte:77`) and by `ThemePreview.svelte`; saffron there would be 1.70:1 on ivory. The underline moves to `accent.edge`. So the FD-18 exception should read: *tokens and assets, plus the minimal component edits the contrast gate forces, each listed in the PR (today: this one)*. **This wording needs your approval.** Primary buttons keep `surface.inverse` (turquoise), which already passes.
6. **Roles the table omits** (muted text, sunken/hover/selected surfaces, borders, their dark twins) are derived from the ramps, and the gate decides. The existing red, green and amber stay; if one fails on the new surfaces the builder may move it one step along its own ramp and list it in the PR. A change of hue stops and asks.
7. **Wordmark: Vazirmatn 800 for the Latin letters**, because Plus Jakarta Sans is not in the repo and getting it means a CDN or an unchecked licence. **Your call to confirm**, or supply outlines; the asset build takes the outline file as input, so swapping it is a file replace.
8. **Manifest paths.** The dashboard base is `/admin`: `start_url` and `scope` are `/admin/`, icons live under `/admin/icons/…`, and the `<link>` hrefs match. `theme_color` `#006B70`, `background_color` `#FFF8ED`; `app.html` also gets `<meta name="theme-color">` tags for light (`#FFF8ED`) and dark (`#0A181D`) by media query.

## 3. Colour roles (measured, WCAG 2.x; the gate stays the authority)

The kit's palette is final; the rule is that **each colour gets only the roles it can pass**. Ratios computed this session.

| Role (dashboard, light) | Value | Check |
|---|---|---|
| `surface.page` | ivory `#FFF8ED` | text ink `#11262D` 14.86 |
| `surface.raised` | white | ink 15.68 |
| `surface.inverse` and primary buttons, `text.brand`, `focus.ring` | deep turquoise `#006B70` | white on it 6.29; on ivory 5.96; ring ≥ 3 |
| `accent.default` (calls to action) | saffron `#F2B84B` with **ink** text (`on-accent`) | 8.76 |
| `accent.edge` (a line or icon on light) | a darkened saffron, proposed `#9A6700` (named `saffron.700`) | ivory 4.61, white 4.87; plain saffron is 1.70 and fails |
| `state.info` | lapis `#2855A6` | white on it 7.14; on ivory 6.77 |
| `state.danger`, `success`, `warning` | **unchanged** existing red, green, amber | coral on ivory is 2.93 and emerald 3.34 (fine for marks, not text); they stay decorative and data-only |

Dark: page `#0A181D`, raised `#11262D`, text ivory (17.14), `text.brand` and `inverse` bright turquoise `#38C8BE` (8.76 and 7.60) with ink on-inverse, accent saffron (8.76), muted `#9CC2C7` (8.18). The data-series palette is **not** touched in this pass; the existing 3:1 data test decides whether it needs to move. Token names stay neutral (`teal`, `saffron`, `ink`, `ivory` primitives; no `karbaft-*` names, no brand string in the engine).

## 4. Assets

`brand/karbaft/` (outside every engine crate): the symbol (light, dark, mono), the bilingual lockups, the app icon, the avatar (512 × 512), all as SVG with **text converted to outlines**. Persian «کاربافت» outlined from the vendored Vazirmatn at weight 700; the Latin wordmark outlined from Vazirmatn at 800 (my call: it removes the dependency on Plus Jakarta Sans, whose outlines you could supply instead; the look shifts slightly). Dashboard: `static/favicon.svg` plus 16/32/180/192/512 PNGs, `manifest.webmanifest` (name «کاربافت», `lang: fa`, `dir: rtl`, theme and background colours from the tokens), `<link>` tags in `app.html`. **No service worker** (offline is out of scope); whether a given browser offers install without one is unverified. The kit file itself is not committed as is; the card and signature templates take name, title, email and city from a small config file, no real details in the repo.

## 5. Gates and process

Contrast gate green in both modes (the dashboard test in `tokens.rs` carries any extra pairs), axe, then `pnpm e2e:update` **and** `pnpm e2e:site:update` (both in Docker, per the 2026-12-09 handoff lessons) and review of the changed baselines by eye, not blind acceptance; `pnpm tokens:check`, unit and type checks; `cargo test` for `tokens.rs` and the theme gate. One issue, one worktree, one PR. FD rows to record: an **FD-18 limited exception** (tokens and assets only, no components or catalog, ends with H0-4), plus the brand adoption itself.

## 6. Risks

Every dashboard baseline changes at once (a large, reviewable diff). `#9A6700` is a proposal; the gate may need another amber step. Trademark similarity is unchecked. karbaft.ir's public site icon needs a site-identity place that does not exist yet (unverified how `sites/karbaft.ir` could carry one); it is deferred rather than hacked into the engine. Setting the Bale bot's photo is a manual step in Bale (an API for it is unverified); I produce the file.

## 7. Approaches

(1) Assets only: rejected by the founder. (2) **Dashboard recolour now: chosen.** (3) Wait for H0-4: rejected by the founder. Within (2): rewriting presets was rejected (released, gated, customer-facing).

## 8. Left to the builder

Exact ramp steps and names, whether `saffron.700` needs another step, the manifest field names, icon export tooling, PNG sizes beyond the listed ones, copy of any alt text.
