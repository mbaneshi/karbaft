# Native coverage: roadmap plan

**Spec:** `docs/superpowers/specs/2026-12-17-native-coverage-design.md` (read it first; item ids NC-n come from its §4). **Epic:** #421. This plan fixes the order, the dependencies and the check each item makes before it starts. It is not a task-by-task plan: when an item starts, it gets its own plan (`writing-plans`) in its own worktree.

## Before any item starts (the double-work check)
Run, and write the result in the item's issue:
1. `git fetch origin && git branch -a --sort=-committerdate | head -30`
2. `gh pr list --state open` and `gh issue list --search "<keyword>"`
3. `git ls-tree -r origin/dev --name-only | grep -E "specs|plans|adr"` plus the same on the open branches for the keyword.
4. Ask the owner of any in-flight piece it touches (WS2 section contract, WS3 theme looks, WS4 composer, LANG language layer, MOUNT app mounts, LIC licences).
If another branch already does it, the item becomes "use that", and nothing is built.

## Stage 0: authoring and measuring (now; no kernel change; no dependency)
**Status 2026-12-17:** the packs for all seven sites are built and measured locally (spec §3.1). What is left in stage 0: the founder's answers (spec §7, questions 6 and 7), the swap of each preview on the host, and the readiness line per site in the epic.

| Job | Site | Done when |
|---|---|---|
| Rebuild the home from existing blocks; add the works section; parity run | sample-customer-4 | coverage 95 % or each missing line explained; preview swapped on the founder's yes (#425) |
| Rebuild 4 pages, `nobat`, images | sample-customer-3 | same; consent for photos recorded |
| Rebuild 18 topic pages, FAQ, credits, article | sample-customer-5 | same; list of linked cards that lose their link |
| Home from hero, services, cards, text; import 3 posts; the book as 11 posts | sample-customer-8 | same |
| Landing as real hero and cards blocks (not one flattened text block) | sample-customer-9, sample-customer-10 | same |
| Home as hero and cards | sample-customer-1 | same (the library itself is NC-20) |
| A readiness line per site in the epic | all | each site lists the NC items it still needs |

## Stage 1: small blocks (starts when WS2 and WS3 are merged)
NC-10 video block · NC-11 gallery behaviours · NC-12 linked cards, anchors · NC-13 logo and favicon in packs · NC-14 redirects. New blocks go through the module seam. NC-14 is the first, because every cut-over needs it. Acceptance of NC-1 (the look) on sample-customer-4 runs alongside.

## Stage 2: content features
NC-15 page SEO and structured data · NC-16 rich content (callouts, TOC, footnotes, maths, code) · NC-17 post series · NC-18 provenance fields. Order inside the stage: NC-16 first (it unblocks sample-customer-8 and sample-customer-1), then NC-17, NC-15, NC-18.

## Stage 3: the knowledge library
NC-21 importer, then NC-20a documents, NC-20b concepts and relations, NC-20c faceted search. NC-22 island blocks last. Start when LANG slice 2 and LIC are merged. Needs its own spec and ADR before code (a new module with its own tables).

## Stage 4: products (after the founder's decisions)
NC-32 sign-in page, NC-30 member tool run, NC-31 large file sharing (own module and ADR). Not started until the founder has answered spec §7, questions 1 and 2.

## Gates
- **Kernel changes** carry the `core-change` label and a budget note (F20); the founder labels, then the agent merges on green CI.
- **Cut-over** per site: all its NC items done or accepted, parity report approved, redirects in, then the founder's go (#429). Never before.
- **Production steps** use the narrow ops wrappers; nothing here touches a live domain.

## Checks that prove an item is done
Each item ends with: its tests green; the parity tool run on the site that needed it, with the report attached; the guide `docs/guides/native-rebuild.md` updated if the path changed; the gap register in the spec updated (item struck, date, PR).

## Open
The spec's §7 questions. The look order for WS3 (which sites first). Whether stage 0 may swap previews on the host (it changes private noindex previews only).
