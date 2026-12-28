# Proposal for `.claude/CLAUDE.md`: the Iranian rules under their own heading (28 December 2026)

**Status.** A proposed text, beside the file. `.claude/CLAUDE.md` is **not** edited: that needs the founder's own words in the editing session's window. The new definition is **not written here**; its place is marked. Showing old and new side by side is the point: the text of each Iranian rule is identical, so no rule is lost or softened.

## First line

**Old (line 3 of `.claude/CLAUDE.md`):**

> Open-source platform for Iran on Rust + Svelte. Horizon 1 = an Iranian WordPress in one binary; business ERP and public systems come later. Vision: `VISION.md`. Kernel ledger: `KERNEL.md`. Architecture: `docs/architecture/ARCHITECTURE_BASELINE.md`. Ideas not being built: `PARKING.md`.

**New:**

> [NEW DEFINITION: the founder's text goes here, unchanged; not written by session 3]

## Hard constraints: old

```
## Hard constraints
- **Iranian providers only** at runtime: AvalAI (LLM online) plus a local model through the same OpenAI-compatible contract (target: first-class for cutoffs, meaning a tested local server, documented config and failover; not yet verified — H1), ArvanCloud (hosting/CDN/storage), Kavenegar + a second SMS gateway (SMS), Zibal (payments). Wrap each behind an adapter so a second provider can be added for failover. Foreign providers (e.g. OpenRouter via a server abroad) only as optional, metered, server-side extras with an Iranian fallback; the critical path stays Iranian (FD-21).
- **No foreign runtime dependencies** in what users load: no Google Fonts, foreign CDNs or analytics. Vendor assets instead, because they may be filtered in Iran.
- **Two lanes (ADR 0029):** the two constraints above apply unchanged to every `iran` site. The foreign lane (aiautobiz, outside Iran; a foreign host such as ger) has its own provider and page-script rules in ADR 0029: read it before touching either lane's providers or page scripts.
- **Persian-first:** RTL UI and Jalali dates everywhere. Commerce must integrate with the national e-invoicing system (سامانه مودیان).
```

## Hard constraints: new (proposed)

```
## Hard constraints

### خطِ ایران (the Iran lane): binding for every Iranian site, exactly as hard as before
- **Iranian providers only** at runtime: AvalAI (LLM online) plus a local model through the same OpenAI-compatible contract (target: first-class for cutoffs, meaning a tested local server, documented config and failover; not yet verified — H1), ArvanCloud (hosting/CDN/storage), Kavenegar + a second SMS gateway (SMS), Zibal (payments). Wrap each behind an adapter so a second provider can be added for failover. Foreign providers (e.g. OpenRouter via a server abroad) only as optional, metered, server-side extras with an Iranian fallback; the critical path stays Iranian (FD-21).
- **No foreign runtime dependencies** in what users load: no Google Fonts, foreign CDNs or analytics. Vendor assets instead, because they may be filtered in Iran.
- **Two lanes (ADR 0029):** the two constraints above apply unchanged to every `iran` site. The foreign lane (aiautobiz, outside Iran; a foreign host such as ger) has its own provider and page-script rules in ADR 0029: read it before touching either lane's providers or page scripts.
- **Persian-first:** RTL UI and Jalali dates everywhere. Commerce must integrate with the national e-invoicing system (سامانه مودیان).   <- question for the founder: under this heading, or general with only the e-invoicing sentence under it?
```

The remaining bullets of "Hard constraints" (two deploy targets, start here, order of work, standing facts, lanes, boxes, catalogue, primitives, platform services, plugins, lead data, manifests, license) are not touched by this proposal. Where one of them says "Iranian" it is listed in `docs/operations/2026-12-28-new-definition-inventory.md`, section 2, point 4, and is checked once the founder's text is here.

## What was checked

- The three Iranian rules and the "Two lanes" bullet are copied from `.claude/CLAUDE.md` of `dev` 67052936f by program, not retyped, and are identical in "old" and "new" (the "new" block only adds the heading above them).
- "Persian-first" is copied too and stays identical; only its heading is the open question.
- Nothing is removed. Nothing is softened. The words "Iranian providers only", "no foreign runtime dependencies" and "every `iran` site" stay as written.
