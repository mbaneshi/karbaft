# Long-form content: series and old addresses (port gaps NC-17 and NC-19, epic #421)

Status: **draft for the founder**, 2026-12-20. Docs only. Author: the `port` session.

## 1. Why

Three of the founder's own sites are long documents, not brochures:

| Site | Shape (read from the originals' public sitemaps, 2026-12-20) |
|---|---|
| sample-customer-1.example | 479 URLs: 393 course chapters at `/library/c/<course>/001.html` (6 courses, 177 chapters in the first count), 84 `atlas-*.html` pages |
| sample-customer-7.example | 5,089 URLs: 4,902 `/licenses/*` (already a module), 150 `/articles/<section>/<persian-slug>`, 19 `/sectors/*` |
| aiautobiz | an 11-chapter book (`/blog/n8n/ch01-mindset.html`) |
| Sample customer 4 (a clinic) | 3 blog posts with Persian slugs at the site root |

Karbaft's blog cannot express these today. Two facts in `dev`:

- **Addresses.** A page or post slug must match `^[a-z0-9-]{1,60}$`: no Persian letters, no `/`, no `.`. Posts live at `/blog/<slug>`, pages at `/<slug>`.
- **No series.** A post has no chapter, order, previous or next.

The native-coverage rule says a site we cannot reproduce natively is our gap, so both are built as **general** capabilities (a course, a handbook, a documentation site, a law firm's article library all need them).

## 2. Goals, non-goals, anti-goals

Goals: keep every old address answering (resolve or redirect once, the acceptance bar), keep the old canonical where the owner wants it, give a series an index, ordering and previous/next/progress, and make an import repeatable.

Non-goals: a learning-management system (quizzes, progress per user, certificates), comments, paid courses (a later use of the plans module).

Anti-goals: loosening the kernel slug rule so far that a page can shadow `/admin` or `/v1`; a second renderer for posts; per-request database scans that slow every 404.

## 3. Decision A: serving an old address

| | Option | Trade-off |
|---|---|---|
| **A (recommended)** | **Redirect only (exists since #587).** The content gets a normal ASCII slug (`/blog/chapter-001`), and the old address answers `301` to it. | No new code and no kernel change. The address the visitor and search engines see **changes**, so the old URL's ranking has to transfer through the 301. It meets "every URL resolves or redirects once" but not "identical canonical". |
| B | **An address module** (`aliases`): a row `{path, target}` makes a page or post answer **at the old path with 200**, with the old path as its canonical. Consulted only on a 404 (like redirects, so a live page always wins). | Identical addresses and canonicals, which matters for ranking on the 5,000 licence and 150 article pages and for sample customer 1. A module, no kernel change; the server hook exists (`old_address_or`). Needs a render-at-path entry point and a size check (thousands of rows, one indexed lookup). |
| C | **Relax the kernel slug rule** (allow `/`, dots and Unicode). | The most direct, but every router and `RESERVED` check in `crates/core` and the server changes at once, and a slug can then shadow reserved prefixes. A kernel change with the widest blast radius. Rejected for now. |

Recommendation: **A for the clinic and any site where a 301 is fine; B for the sites where the founder wants identical addresses** (sample customer 7 articles and sample customer 1 chapters). B is the one new module this document asks for.

Matching rule for B reuses the redirects module's key (percent-decode, NFC, ASCII lowercase, trailing slashes stripped, no Arabic/Persian letter folding). Two consumers (redirects, seo) already duplicate that helper under the F22 rule (modules may not depend on each other), so B would be a third copy: this is the moment to move it into a shared kernel helper, which needs the `core-change` label and a budget decision.

## 4. Decision B: series

| | Option | Trade-off |
|---|---|---|
| **A (recommended for now)** | **A convention the importer writes.** A series is an index page plus chapters; the importer generates the "previous / next / chapter 3 of 11" links into each chapter's markdown and the index page's list. | Zero kernel and zero module code, works with the rich markdown already merged. The owner cannot reorder chapters in the dashboard: a change means re-running the importer (or editing links by hand). Acceptable while the series are imports of finished books and courses. |
| B | **A `series` module:** entities `series` and `series_chapter` (series, post slug, order, optional title), a public index page at `/series/<slug>`, and previous/next/progress shown on the post page by the same outgoing-HTML approach the SEO module uses. | Editable in the dashboard; the right answer once owners write their own courses. More code (two entities, a page, an injector) and the post page shows more than the post, so tests must pin the injection. |
| C | **Kernel fields on `Post`** (`series`, `order`). | Smallest to render, but it grows the kernel for a feature only some sites use, and the kernel budget is nearly spent. Rejected. |

Recommendation: **A now, B when a second owner wants to write a series themselves.** Two consumers (aiautobiz, sample customer 1) exist but both are **imports**; the module is justified by an owner who edits, not by an importer.

## 5. What this needs from the importer (#444)

An importer that reads a site's pages and emits a **pack** (pages, posts, redirects or aliases, SEO rows). For long documents it must:

1. map each source URL to a slug and, per Decision A, a redirect or an alias row;
2. write the series links (Decision B-A);
3. convert content to markdown, keeping tables, callouts, footnotes and LTR runs (merged in the rich-markdown slice) and **flagging math** (sample customer 1 has about 250 formulas on one page: MathML needs its own sanitising design before it can be passed through);
4. stay deterministic, so a second run changes nothing (`karb pack apply` only adds what is missing);
5. produce a **dry-run report**: counts per family, URLs with no target, text coverage against the original (the parity script's 95% rule).

## 6. Plan and sizes

1. **Rich markdown, slice 1**: heading ids, `[TOC]`, footnotes, callouts, LTR runs, size cap. Merged or open as #681.
2. **MathML**: its own design and a sanitising pass (allow-list of elements and attributes, no links, no `style`, no event attributes). Size S to M. Needs a security read.
3. **Aliases module (Decision A-B)**: size M, no kernel. Optionally the shared address helper (kernel, `core-change`).
4. **Importer, generic with a site adapter per family** (licences already exist): size L, built per site: sample customer 7 articles first (150 pages, simplest), then sample customer 1.
5. **Series module** only on demand.

## 7. Questions for the founder (short options, default first)

1. **Old addresses:** serve them at the same address with 200 (aliases module, default **yes** for sample customer 7 and sample customer 1) or redirect to new ASCII slugs?
2. **Series:** importer-written links now, the module later (default), or build the module first?
3. **Shared address helper in the kernel** (a third copy otherwise): yes, with a budget line, or keep copying (default: keep copying until the aliases module lands, then move it once).
4. **Math on sample customer 1:** pass sanitised MathML (default, needs the security read), render formulas as images, or leave them out of the first import?
