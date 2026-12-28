# Page SEO and structured data (NC-15, #439)

**Date:** 2026-12-20 · **Status:** draft for review · **Workstream:** native coverage (`2026-12-17-native-coverage-design.md`, row NC-15; part of #421)
**Founder ruling (2026-12-20):** every gap is a general capability for any industry, never site-specific code. Acceptance bar for the sample customer 4 trio: identical titles, descriptions, canonicals and JSON-LD to the old site, plus reviewed screenshots at 390 and 1280 px.
**Builds on:** ADR 0022 (a module owns its `<id>_` tables), ADR 0026 (module public pages; reads stay write-free), the redirects module (#587, same keying by address), the language layer (ADR 0028: `canonical`, `hreflang` already emitted when a second language is on).

> **Changed since (2026-12-27):** built as the `seo` module (`crates/modules/seo`, #643, #657).

**Double-work check (2026-12-20):** no open PR or branch mentions SEO, canonical, Open Graph or JSON-LD (`git branch -r`, `gh pr list --search`). Only the language layer emits `canonical` and `hreflang`, and only when `site.hreflangs` is non-empty.

## 1. Intent
A site moved onto Karbaft must keep what search engines and link previews see: the same title and description per address, a canonical address, Open Graph for shares, and structured data (JSON-LD). The owner sets these per address without a developer; sensible defaults cover every page that has no setting, so a new site is never bare.

## 2. Today (verified on `dev` 1507b648)
- `<title>` comes from each template's `title` block (`page.title · site.name`); `description` is `site.tagline` on every page (`themes/default/base.html:25`).
- `canonical` and `hreflang` appear only when the language layer has paired pages (`base.html:17`). A single-language site has no canonical.
- No Open Graph, no JSON-LD, no head verification tags, no trust-seal slot.
- `Page`, `Post` and `SiteSettings` live in `crates/core` (`site/page.rs:129`, `site/post.rs`, `settings/site.rs:12`). Adding a field to any of them is a kernel change (`core-change` label, F20 budget).
- `seo::url(state, path)` builds absolute addresses from `config.base_url` (`seo.rs:124`).

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | New fields on `Page`, `Post` and `SiteSettings` (title, description, image, noindex, organization, verification tags) | Most direct and visible in the existing forms; but it is a kernel change for three types (label, F20 line, migration of stored data) and covers only pages and posts, not shop or licence pages |
| **B (recommended)** | A module `seo`: entity `seo_meta` keyed by address (title, description, image, noindex, canonical override, JSON-LD type), entity `seo_head_tag` (verification meta tags), and a server-side head builder with defaults | No kernel change, no label; works for any address (pages, posts, module pages, home); switchable off; same pattern as redirects; the head builder is about 150 lines in the server plus one theme block |
| C | Defaults only, no owner fields | Smallest; cannot meet "identical titles and descriptions" for ported sites |

Recommendation: B with the defaults of C. A can be revisited if a third consumer wants SEO inside the page form.

## 4. Design (B)
**Data.**
- `seo_meta`: `address` (path, same key rules as redirects: percent-decoded, NFC, lowercase ASCII, no trailing slash, `/` for home), `title`, `description` (max 320), `image` (id of a stored `media` file), `noindex` (bool), `canonical` (optional site path, for pages that must point at another address), `type` (`auto`, `article`, `service`, `faq`, `none`) for JSON-LD. One row per address; a second row for the same key is refused.
- `seo_head_tag`: `name` and `content` for a `<meta>` verification tag (Google, Bing, Yandex, Pinterest style), limited to `name` matching `^[a-z0-9:_.-]{1,60}$` and `content` up to 200 characters, no markup. No scripts or arbitrary HTML in v1 (a verification tag never needs it, and ADR 0029 rules for page scripts stay untouched).
- `seo_site` (one row): organization name, logo (media id), phone, address text, social profile links (https only), trust-seal image (media id) and link. Used for Organization JSON-LD and the footer seal slot. Kept as an entity with a "one row" check, not a settings group, to avoid a kernel settings change.

**Defaults (no row for the address).** Title: the template's own title. Description: the page's first text block, plain text, 160 characters; else the tagline. Canonical: `base_url` + the request path. Open Graph: `og:title`, `og:description`, `og:url`, `og:type` (`article` for a post, else `website`), `og:site_name`, `og:image` only when a row or the site logo gives one, `og:locale` from the page language. `twitter:card` is `summary_large_image` with an image, else `summary`.

**JSON-LD (built, never typed by the owner, so no injection).** `Organization` on the home address from `seo_site` (or site name and logo when `seo_site` is empty); `Article` for a post (headline, datePublished, dateModified, author from the signer line when present, image); `FAQPage` when the address's page uses the FAQ block (questions and answers from the block's items); `Service` when `type = service` (name and description from the row, provider = Organization). All values are escaped by serde_json; output is one `<script type="application/ld+json">`. A page with `type = none` emits none.

**Where it renders.** One function `seo::head(state, request) -> SafeString` in the server builds the meta, link and JSON-LD tags; `base_ctx_in` passes it as `site.seo_head`, and `themes/default/base.html` and `themes/storefront/base.html` print it once, after the existing `<title>` and before the description block. The existing `description` block is replaced by the head builder when the module is on. With the module off (or a build without it) the output is byte for byte as today.

**hreflang.** Unchanged: the language layer keeps owning `canonical` and `hreflang` when it has paired pages; the head builder skips its own canonical in that case so there is exactly one.

**Sitemap.** Pages with `noindex` leave `sitemap.xml`. Redirect sources are already absent.

**Dashboard.** The generic entity screens ("SEO of an address", "Verification tags", "Organization") are enough for v1. Later slice: a "SEO" panel inside the page editor that creates the row for the open page.

**Import.** `seo_meta` rows are plain data: packs and the importer (#444) can seed them; a parity run compares title, description, canonical and JSON-LD of each address against the old site.

## 5. Goals, non-goals, anti-goals
- Goals: per-address title, description, canonical, OG, JSON-LD set by the owner; defaults on every public address; verification tags and a trust seal slot; identical output to the old site when the rows match it.
- Non-goals (v1): custom JSON-LD typed by hand, scripts in the head, per-language SEO rows (a row's address already includes `/en/...`), analytics tags, an SEO score.
- Anti-goals: no external request at render time; no foreign script or tracker; no hit counting; a noindex row can never hide a page from its owner.

## 6. Acceptance (each is a test)
1. A site with no rows and the module on has one canonical, OG tags and the default description; the golden test of the Persian site is refreshed once, deliberately, and the diff shows only added head tags.
2. A `seo_meta` row for `/about` replaces title, description and OG for that address and nothing else; a row for `/` does the same for the home page.
3. The address key matches raw Persian and percent-encoded forms, and a trailing slash.
4. A post emits `Article` JSON-LD with `datePublished`; the home emits `Organization`; a page with the FAQ block emits `FAQPage` with every question; `type = none` emits nothing.
5. JSON-LD strings containing `</script>`, quotes or Persian text are escaped and parse as JSON.
6. A verification tag is rendered as `<meta name content>` with both values escaped; a `name` outside the pattern or a `content` with `<` is refused at save.
7. `noindex` adds `<meta name="robots" content="noindex">` and removes the address from `sitemap.xml`.
8. With a second language on, there is exactly one canonical and the hreflang set is unchanged.
9. The module off, or a build without it: the page head equals today's, byte for byte.
10. `seo_site.social` accepts only `https://` links; the trust-seal link accepts only `https://`.

## 7. Risks and reversal
- Defaults change every page's head once: mitigated by the refreshed golden test and by the module switch.
- A wrong canonical override can drop a page from search: the dashboard shows the final canonical next to the row, and the override must be a site path (never off-site).
- Reversal: additive. Remove the module and the one theme line; rows are dropped with the module.

## 8. Open questions for the founder
1. Module (B, recommended) or fields on the page and post types (A, needs the `core-change` label)?
2. Should the defaults be on for every existing site at upgrade, or only after the owner switches the module on? (Proposed: on only when the module is enabled, so a release never changes a live site's head without notice.)
3. The enamad trust seal is bound to a domain: keep it as an image plus link slot in the footer (proposed), or does the seal need its own script?
