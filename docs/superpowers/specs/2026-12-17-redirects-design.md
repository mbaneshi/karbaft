# Redirects for old addresses (NC-14, #438)

**Date:** 2026-12-17 · **Status:** draft for the founder · **Workstream:** native coverage (`2026-12-17-native-coverage-design.md`, row NC-14; blocks every cut-over, #429)
**Builds on:** ADR 0022 (a module owns its `<id>_` tables), ADR 0026 (module public pages; reserved prefixes), ADR 0024 (F20 line budget, F23 `core-change` label), ADR 0028 / language-layer design (`/en/<slug>`, canonical, hreflang).

> **Changed since (2026-12-27):** built as the `redirects` module (`crates/modules/redirects`, #587).

**Double-work check (done 2026-12-17):** no open PR, branch or issue other than #438 covers this. `gh issue list --search redirect` shows only NC items (#423, #429, #449 mention it as a need). The specs that mention it (native-coverage NC-14 and NC-19, sample customer 7) only list it as missing. Nothing to reuse; this draft is the first design.

## 1. Intent
When a site moves onto KarBaft its old addresses must keep answering, so search rankings and shared links survive. The owner (or the agent) lists "old address -> new address" or "old address is gone for good"; a visitor on an old address gets a 301 or a 410, never a blank 404. Every cut-over needs it.

## 2. Today (verified on `dev`, worktree `native-drafts`)
- No table or entity for old page addresses. Redirects in the server are fixed code: booking (`booking.rs:470,741`), app mounts (`app_mounts.rs:56`, 308 and 303), `/admin` (`admin.rs:19`), storage share links, and the language layer (`public.rs:735-770`: a retired language 301s to the base page).
- Routes (`public.rs:26-41`): `/`, `/blog`, `/blog/{slug}`, `/{slug}`, `/{lang}/{slug}`. Anything deeper, or `/{lang}/{slug}` with an unknown `lang`, reaches `fallback` (`public.rs:53`, wired at `app.rs:514`). That fallback already 301s a trailing slash (`public.rs:83`, #214) and otherwise renders `not_found.html`. It skips `/v1`, `/admin`, `/static`, and non-GET/HEAD.
- Single-segment misses never reach the fallback: `page_by_slug` (`public.rs:703`) calls `not_found` itself; so does `blog_post_inner` (`public.rs:854`, shape unread beyond its signature) and `lang_inner`.
- Page slugs are `[a-z0-9-]{1,60}` (`site/mod.rs:23`), not in `RESERVED` (`site/page.rs:10`) and not a module prefix. So a Persian slug, a dot, or a nested path can never be a page address. Every WordPress-era Persian address needs a redirect.
- Slug lookup is `json_extract(data,'$.slug') = ?` on `site_page` (`public.rs:398`); the sitemap lists published pages, posts and module sitemap entries (`seo.rs:50`). A redirect source is in neither, so it is never listed.
- Module tables need no kernel migration: the kernel's migrations may not create a table under a module's prefix (`core/src/module.rs:73`).
- Unverified: whether `percent-encoding` or a Unicode-normalisation crate is already in the dependency tree (grep of the workspace `Cargo.toml` files found neither as a direct dependency).

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | Kernel entity `site_redirect` in the site module | Same pattern as `site_page`; but it is a kernel change (`core-change`, F20 budget, a kernel migration) for one consumer, and KERNEL.md wants two consumers to enter the kernel |
| **B (recommended)** | A small module `redirects` (entity `redirects_rule`, commands, import) plus one generic lookup call in the server's not-found path | No kernel line, no `core-change` label, own table by ADR 0022, switchable off; the server edit is about 60 lines in `public.rs`; the module is compiled into `modules/all` like the others |
| C | A `redirects.csv` in the site pack, read at boot | Smallest; but the owner cannot edit it in the dashboard, no audit, no loop check at save; the issue asks for "editable" |

Recommendation: B. The lookup happens only where we would otherwise answer 404, so a real page, a post or a module page always wins and a redirect can never hide content.

## 4. Design (B)
**Data.** Entity `redirects_rule`: `from` (path, see below), `to` (a site path, or empty), `kind` (`moved` = 301, `gone` = 410), `note` (free text, optional), `hits` (counter) and `last_hit_at` (so the owner can retire dead rules). Commands `redirects_rule.create/update/delete` and `redirects_rule.import` follow ADR 0006 (permission `redirects:write`, agent autonomy Ask), so every change is audited and previewable. `to` is a path on this site only (starts with one `/`, never `//`, no scheme): an external target is refused, as `without_trailing_slash` already refuses it (`public.rs:83-108`).

**Matching (the key, applied to both the stored `from` and the request path).**
1. Percent-decode as UTF-8 (a bad sequence means no match, never a panic), then normalise to NFC, so an Arabic yeh/kaf from an old CMS equals the Persian one.
2. Lowercase ASCII letters only; Persian has no case. (WordPress addresses are case-sensitive in theory, in practice case-insensitive; open question 2.)
3. Strip trailing slashes (the fallback already does) and ignore a `.html` only if the rule says so (no magic: the rule lists the exact address).
4. Exact match only in v1. A single trailing wildcard `from = /articles/*` with `to = /blog/*` (prefix swap, the star copied) is the one pattern needed by sample customer 5 and is in v1; no regex.
5. The query string is dropped for matching and not forwarded, except `?lang=`-style tracking is not special-cased. Rule: `from` may not contain `?`; the import refuses it with the line number.
6. Language prefixes: `/en/...` is just a path. A rule's `from` may start with `/en/`, so sample customer 1's paired pages can be listed one by one; a missing pair is a normal rule, not a language-layer feature.

**Precedence (first hit wins).** 1. API, admin, static, `/f/`: untouched. 2. Real published page, post, module page, language page: always served; a rule whose `from` is now a live page is flagged "shadowed" in the dashboard and ignored. 3. Redirect rule: 301 with `Location` = the stored `to` (percent-encoded on output) or 410 with the site's not-found page and `Cache-Control: public, max-age=3600`. 4. The existing trailing-slash 301. 5. 404. The rule lookup sits in one function `redirects::lookup(state, path)` called from `public::fallback` and from the three single-segment not-found branches.

**301 vs 410.** 301 = moved for good (browsers and search engines cache it; there is no 302 in v1, to avoid a "temporary" that stays for years). 410 = removed on purpose, so search engines drop it faster than a 404. Only GET and HEAD are matched.

**Loops and chains (checked at save and at import, on the whole set).** Refused: `from == to`; a cycle of any length; a target that is itself a source (a chain) unless chains are collapsed: on save the module rewrites `to` to the final target (A->B, B->C becomes A->C) and tells the owner. A `to` that does not resolve to a live page, post, module page, or another rule's final target is a warning, not an error (the page may come later), and shows in the list as "target missing". A hop cap of 5 at serve time is a belt-and-braces guard against a rule edited around the check.

**Bulk import.** `karb redirects import <file.csv>` (same shape as `karb translations import`, `docs/guides/translations-file.md`) and the same command from the dashboard and the agent. UTF-8 CSV, header `from,to,kind,note`, `kind` defaults to `moved` (`gone` needs an empty `to`), `#` comment lines allowed, Persian addresses may be written raw or percent-encoded. `--dry-run` prints per line: new, updated, unchanged, refused (reason, line number), shadowed, chain-collapsed. Apply is all-or-nothing when any line is refused; re-running a file is idempotent (key = normalised `from`). Limit 5,000 rules per site (sample customer 1 needs about 300; unverified count for WordPress-era sites).

**Where it lives and the gates.** New crate `crates/modules/redirects` plus a lookup call in `crates/server/src/public.rs` and one line in `modules/all`. No file under `crates/core/src`, so no `core-change` label and no F20 line. If the founder prefers A, it becomes a kernel change: label plus F20 raised again (it was last raised to 26,650, ADR 0028). The lookup must be added to `REVIEWED_PUBLIC_PAGES` thinking (ADR 0026 point 5): it adds no public page, only a read; to be confirmed in `h0_safety.rs`.

**Dashboard.** A "Redirects" screen under Site: table (from, to, kind, hits, last hit, status chips: shadowed, loop, target missing), add/edit row, import with preview, CSV export. A pack can seed rules through the existing pack mechanism (`pack.rs`; format owner decides), so a port ships its redirects with the site. Not-found hits are not logged in v1.

**Sitemap and canonical.** Sources never appear in `sitemap.xml`. A redirect target is a normal page and keeps its own canonical (NC-15, language layer). A 301 response carries no HTML body requirement. `hreflang` pairs never point at a redirect source.

## 5. Goals, non-goals, anti-goals
- Goals: every old address on the cut-over list answers 301 or 410 in one hop; the owner can edit and import without a developer; a loop or chain cannot be saved.
- Non-goals (v1): regex or host rules; query-string-aware rules; redirecting whole domains (a DNS or CDN job); temporary (302/307) rules; logging every 404; automatic rules from a changed slug (worth a follow-up: renaming a page offers to add the rule).
- Anti-goals: a redirect never hides a live page; no open redirect (target is always this site); no secrets or personal data in rules; no foreign runtime dependency.

## 6. Constraints
Iranian hosting and both deploy targets unaffected (one table, SQLite). Lookup cost must stay small: rules cached in memory per site, rebuilt on a write event (unverified: the existing cache pattern to copy). Persian-first: the dashboard shows addresses decoded (readable Persian), stores them decoded and NFC.

## 7. Acceptance (each is a test)
1. Rule `/articles/*` -> `/blog/*`: `GET /articles/foo` is 301 to `/blog/foo`; `HEAD` the same; `POST` is untouched.
2. A rule stored as raw Persian and a request in percent-encoded form (and the reverse) match; an invalid UTF-8 sequence yields the normal 404, no panic.
3. `/blog/n8n/ch01-mindset.html` -> `/blog/n8n-ch01-mindset`; `.../ch01-mindset.html/` (trailing slash) lands on the same rule in one hop.
4. A `gone` rule answers 410 with the not-found page; a path that is a live page answers 200 even with a rule on it, and the dashboard shows "shadowed".
5. Saving A->B then B->A is refused with both addresses named; A->B then B->C stores A->C.
6. Import: dry-run reports counts and refusals with line numbers and writes nothing; a refused line stops the apply; a second run changes nothing; a `to` of `https://elsewhere` or `//x` is refused.
7. `sitemap.xml` has no rule source; the golden test of a site with zero rules is byte-identical to today.
8. A site with the module off behaves exactly as today (404 / trailing-slash 301).
9. `/en/old` with a rule redirects; a retired language still 301s to the base page first (`public.rs:735`).
10. Every `change` is in the event log with the actor; `redirects_rule.import` as agent returns `needs_approval`.

## 8. Risks and reversal
- Chain collapse rewrites an owner's `to`; mitigated by saying so in the result. A cached 301 outlives a wrong rule (browsers hold it for long); mitigated by the dry-run preview and by shipping new rules first to a preview site (#429 flow).
- Normalisation mismatch (NFC, Arabic vs Persian letters, ZWNJ) can miss a real old address; mitigated by the parity checker (below) listing misses.
- The server edit touches the 404 path of every public request; keep the lookup behind the module-enabled check.
- Reversal: the module is additive. Remove the crate and the call sites; the table is dropped with the module; no kernel or page data changes.

## 9. Open questions for the founder
1. Module (B, recommended) or kernel entity (A, needs the `core-change` label and F20)?
2. Case: treat `/Foo` and `/foo` as the same old address? (Proposed yes.)
3. Should a changed page or post slug offer to add a rule automatically? (Proposed: yes, as a later slice.)
4. Do we want a cut-over check that crawls the old sitemap and reports every address that does not answer in one hop (needed by "every old sitemap address answers", sample customer 7 spec)? Proposed as a script in the private operations folder, not in the server.
5. A hit counter writes on a public GET; acceptable, or keep reads write-free (ADR 0026 point 4) and drop `hits`?

## 10. Not verified
Rule counts per site; whether WordPress-era sites for sample customer 4 and sample customer 3 used Arabic letter variants; the exact shape of `blog_post_inner` not-found; the in-memory cache pattern to follow; whether `modules/all` features can host a module with no public pages and no templates; whether `h0_safety.rs` needs a reviewed entry; the dependency tree for percent-decoding and NFC; how packs would carry rules.
