# A site's own theme package: an exact visual match for the first foreign client

**Date:** 2026-12-18 · **Status:** draft for the founder. Nothing is built. **Drives:** the foreign-lane RFC (`2026-12-17-foreign-lane-on-ger-rfc.md`), slices S3 and S4, and ADR 0029.
**Builds on:** `2026-12-17-theme-engine-design.md` (one engine, many looks), `2026-12-17-island-blocks-design.md`, ADR 0024 (kernel rules, F23), ADR 0026 (module public pages).

> This repository is public. The client is not named here, as in the RFC. Host details are left out on purpose.

## 1. Intent

The first foreign client's current site is live and carries real leads and ad spend. The founder decided on 2026-12-18 that the KarBaft version must **match the live site visually, exactly**, and that a change to the core is acceptable for it. The RFC so far promised only the same URLs, titles, hreflang, canonical and structured data (S3). This design adds the look, and says how to prove it.

## 2. Decision record

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The KarBaft site must match the client's live site visually, exactly. | the founder, in chat |
| 2026-12-18 | A core change is acceptable where needed. | the founder, in chat |
| 2026-12-18 | Approach 3 below: a per-site theme package first, then fold reusable parts into the engine. | the founder, in chat |

**The `core-change` label is not given by this document or by chat.** Under ADR 0024 (F23), CI fails a pull request that touches `crates/core/src` or `crates/core/migrations` unless the founder's login applied the label on that pull request. Each core change below is its own pull request and needs its own label.

## 3. Today (checked on dev at `b8c50431`)

| Fact | Source |
|---|---|
| The default theme is embedded in the binary. A directory `<data_dir>/themes/active` can **replace any template of the same name** and any static file under `static/` | `crates/server/src/render.rs` (module comment, `load_templates`, `static_file`), `crates/server/src/app.rs` (`Renderer::with_modules(Some(data_dir/themes/active), …)`) |
| Only template names that exist in the default theme are loaded: `load_templates` walks the embedded file list, so an override file with a **new name is never compiled** | `render.rs` `load_templates` |
| A module's templates are added after the theme's, and a file of the same name in the override directory wins (for example `shop/product.html`) | `render.rs` `with_modules`, ADR 0026 |
| Block types are defined in core (`BlockDef`); a theme cannot add one | `crates/core/src/site/blocks.rs` |
| Script on public pages is two inline blocks in the base template; a test caps inline script at 2048 bytes for the **default** theme's output. FD-51 sets page budgets per tier | island-blocks design §2, theme-engine design §5 |
| The language layer serves a non-base language under `/ar` and `/en` and gives the base language no prefix. The client's live URLs are `/en/...` and `/ar/...` | ADR 0028, RFC Q8 |
| A look is a set of token values and variants (approach B of the theme-engine design). It does not copy an existing site, and a free canvas is ruled out | theme-engine design §2 |

Unverified: whether the override directory is documented for operators, and whether any site uses it today.

## 4. Approaches

| | How | Exact match | Cost and risk |
|---|---|---|---|
| 1 | **A per-site theme package** in the site's own `themes/active`: templates, CSS, fonts and images that read KarBaft's data | Yes | Smallest. Templates are bespoke and can drift from the engine. New template names, block types and script accounting need small core changes |
| 2 | **Grow the generic engine** (looks, motifs, section variants) until it can express the client's design | Probably not exactly | Reusable but the largest, and the finish is uncertain |
| **3 (chosen)** | **Approach 1 now.** Fold a part into the engine as a block or variant only when a **second** real consumer needs it | Yes, then converges | Two steps. Matches the kernel rule "two to enter, three to freeze" |

**Why not 2 first:** the kernel admits a primitive at its second real consumer. With one consumer, a part stays in the theme package or its module. The package is that one consumer.

**No industry terms in the kernel (F21):** the package carries the client's look. The kernel only ever gains generic hooks.

## 5. Steps

| Step | What | Core change? |
|---|---|---|
| **T0** | The package for the home page, the About page and the blog: brand tokens, fonts served from the site, templates that replace the default ones, the header, footer, mobile menu and language toggle. The pixel check (§6) runs on these pages | **No.** Replaces existing template names only |
| **T1** | The boards and accessories pages through the shop module's template overrides: board grid by tier and series, the board page with its spec table, the hull table, accessory lines | **No core change**, but T1 **depends on a module step first**: the shop's price field is required (whole rials) and the client has no prices, so the board and list pages would show a price of 0. The shop module needs a "no price" state (a module change, not core). Order it before T1. Whether the module's templates cover the rest needs checking against the catalogue the export holds |
| **T2** | Behaviour: hero video, consent banner, the cookie settings link. Tags stay off until slice S5 | **Probably.** Script accounting for an override theme; a declared tier (FD-51) |
| **T3** | Anything T0 to T2 cannot express because a **new template name** or a **new block type** is needed | **Yes.** One small generic hook per pull request: for example "an override may add templates that a page or a module names", and "a site may declare its own block types" |
| **T4** | The language prefix (RFC Q8): keep `/en/...` and `/ar/...` with English as the base | **Yes.** Already flagged in the RFC. Settled in slice 3 |
| **T5** | Fold the parts that a second consumer needs into the engine | Per part, each with its own label |

Order: T0 and T1 first, because they need no core change and give the founder something to look at on the foreign host.

## 6. How "exact" is proved

Two checks, both must pass before the client's old app is retired (RFC section 11.3):

1. **Visual:** screenshots of the same page on the live site and on KarBaft, at phone, tablet and desktop widths, in English and Arabic, compared with a pixel-difference threshold **per page**. The founder sets the threshold; this design proposes 0.5% of pixels differing after fonts and images have loaded, for the pages listed in §7.
2. **Facts:** the existing parity baseline (status, title, description, canonical, robots, language, direction, hreflang, H1, structured data, Open Graph) with **0 differences**.

The screenshot tool is generic (two hosts, a list of paths, three widths, a threshold). It belongs in `tools/` as an operator tool. Dynamic parts (a video frame, a date) are masked, and the mask list is reviewed with the founder.

## 7. Pages and order

1. Home (English), then Arabic.
2. Boards list, one board page, accessories.
3. Blog list, one post.
4. About, wholesale enquiry, contact, privacy, terms.

The founder may widen "exact" to every page or narrow it to these. Default: these pages exact, the long tail (other boards and posts) exact by construction because the templates are shared.

## 8. Constraints that hold

- **No foreign assets at runtime on Iran-lane sites.** The foreign lane's page-script rules are in ADR 0029: tags off by default, behind consent. Fonts and images are served by the site itself.
- **Price and checkout stay dormant** (RFC Q6). The shop's price field is required and in rials today; the client has no prices. This design assumes the shop module gains a "no price" state. That is a **module** change, not a core change.
- **No data crosses lanes.**
- **A theme package never edits content.** Switching it back to the default look changes nothing in the database.

## 9. Risks

| Risk | Mitigation |
|---|---|
| The package drifts from the engine and breaks on an upgrade | Pin the package to a KarBaft version; the pixel check runs after each upgrade on the foreign host |
| "Exact" eats the schedule because of one behaviour | T2 is separate; the founder can accept a stated difference for a behaviour |
| A core hook is built for one client and generalises badly | Each hook is its own pull request and waits for a second consumer to fold in (T5) |
| The default theme's own tests fail because the override changes output | The override lives in the data directory, not in `themes/default`; CI keeps testing the default |
| Fonts or images are missing or differ | The export's `assets.json` lists every image with a hash; the fonts are listed in the site's stylesheet |

## 10. Open items for the founder

1. Pixel threshold (this design proposes 0.5% per page) and the list of masked regions.
2. "Exact" on the pages in §7 only, or on every page.
3. Whether T2's behaviours (hero video, consent banner) must match to the pixel, or only in behaviour.
4. Who applies the `core-change` label: the founder, on each core pull request, when T2 to T4 start.
5. Where the package source lives. It holds the client's fonts, images and templates, so it must not land in this public repository: a private repository, or the foreign host only.

## 11. Roles

| Role | Holder | Does |
|---|---|---|
| Approver | the founder | approves this design, sets the threshold, applies the `core-change` label |
| Coordinator | the lead session | proposes the order for the founder to approve (report-only; the founder assigns all work) |
| Builder | a worker, assigned by the founder | builds one step per pull request |
| Single merger | the release-agent session | merges, tags, and tests the first foreign build on the foreign host |
| Live site owner | the session that owns the client's live site (this author) | supplies the live pages for comparison and the export; never merges here |

## 12. Status, 2026-12-20: the package layout and a core limit

Built and checked locally; nothing is on a host. This section records what exists and what it showed.

### 12.1 Layout: a generic package plus one overlay per site

| Part | Where | Holds |
|---|---|---|
| Generic package `storefront` | `themes/storefront/` (this repository) | templates (`blocks/`, `shop/`, `blog.html`), `css/look.css` with neutral default tokens, `theme.toml` (name, version, engine range, token list), a stub `site/data.html`, `tools/build.py` |
| Site overlay (private, one per site) | outside this repository | `site/data.html` (contact, copy per language, photo map, hero video), `css/tokens.css`, `static/`, `pack/`, `leakcheck.txt` |
| Build | `themes/storefront/tools/build.py` | composes package + overlay into `active/` (a ready `themes/active`), `pack/`, `MANIFEST.json` (sha256 per file) and a `.tar.gz` |

The build fails if the generic package contains any term from the overlay's `leakcheck.txt`, or if the engine's `base.html` no longer has the one injection point (`</style>` before `theme.look`). It builds from the engine's own default `base.html`, so the package carries no copy of it.

### 12.2 Evidence it is reusable

A second, throwaway site (different colours, copy, contact data, one product) was built on the same package and served locally: home, catalogue and product pages return 200 with no server errors and no text from the first site. The first site's pages are unchanged by the split (same HTML apart from renamed classes and the token order) and the pixel check gives identical numbers before and after.

### 12.3 Core limit found (T3)

The renderer registers only template names the embedded default theme already has (`load_templates` in `crates/server/src/render.rs`). A theme therefore cannot ship its own partial or data template. The build works around it by inlining the overlay's `{% set d = {…} %}` where each template carries the marker `{#@site-data#}`. The hook already named in T3, "an override may add templates that a page or a module names", would let the package `import` the file instead; the package source would not change. This is a core change and needs the founder's `core-change` label on its own pull request.

### 12.4 Pixel check (§6) on the first site, EN and AR, 375/768/1280 px

0 of 36 pass at 0.5%. Home and About are 70 to 87% different (the live pages are 1,000 to 1,500 px taller or shorter: web font, spacing, extra sections). The legal pages are 14 to 23% different with near-equal heights. Next work, parked: a web font served from the site, spacing, then a re-run. The tool is `tools/pixel-check/`.

### 12.5 Not covered by the package (each needs core or module work)

A second hero button, links inside cards, Arabic for shop pages and blog posts, Safari range requests for the hero video, `/en/...` URL compatibility (T4), script accounting for tags and the consent banner (T2).

### 12.6 Not yet built: install by API or MCP

Today a theme is installed by copying `active/` into `<data_dir>/themes/active` and applying the pack with `karb pack apply` (or `karb-ctl pack-apply`). An "install theme" command (archive in, manifest verified, files written, previous version kept for rollback) is a later core step, after a second site has used the package. `crates/server/src/api/commands.rs` is the seed of the command list; the MCP server is planned (ADR 0016) and not built.
