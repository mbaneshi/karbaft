# Prompts for ChatGPT deep research (UI system)

> old definition: the text above is the definition of before 28 December 2026; see `VISION.md` for the definition now.

Paste the **shared context** first, then one prompt. Use ChatGPT's *Deep research* mode. Bring the answer back here; Claude checks the sources and files it on GitHub (RFC in `docs/superpowers/specs/`, Discussion, or issues).

---

## Shared context (paste before every prompt)

```
Context: I'm building karbaft, an open-source platform for Iranian small businesses (clinics, shops, law offices). One Rust binary serves a public website plus an owner dashboard (SvelteKit). Hard constraints:
- Persian-first: RTL UI, Jalali dates, Persian digits, mixed RTL/LTR text.
- No foreign runtime dependencies in what users load (no Google Fonts, foreign CDNs, analytics) — everything self-hosted, because foreign services may be filtered in Iran.
- AI runs through Iranian OpenAI-compatible providers or a local model; no foreign AI on the critical path.
- UI is a catalog: every visible thing (component, dashboard pattern, site block, industry pack) has one machine-readable description (props schema, variants, slots, data contract, fixtures). People and the AI agent only COMPOSE catalog entries; the AI never writes HTML or code. Developers add entries that pass a conformance suite (brands × light/dark × widths × reduced motion).
- Three layers of control: platform guarantees > site owner (within token ranges) > visitor preferences.
- Public pages: ≤ 2 KiB gzipped decorative JS.
Rules for your answer: cite a URL for every factual claim; prefer primary sources (official docs, specs, papers, the designers themselves); mark anything older than 2023; say clearly when something is your inference; say what you could not verify.
```

---

## Prompt 1 — RFC: state of the art in AI-generated UI

```
Research the state of the art (2023–2026) in AI-generated / generative user interfaces, where a model produces a UI description that a trusted renderer turns into real components.

Cover at least: Vercel AI SDK generative UI and v0, Google A2UI and Material 3 Expressive, MCP-UI / MCP Apps, OpenAI Apps SDK, Thesys C1, json-render or similar JSON-to-UI schemes, Builder.io, Figma Make/AI, Microsoft Adaptive Cards, Apple's App Intents/Foundation Models approach, and research papers on generative UI.

For each: the description format (schema, JSON, DSL), how components are constrained, how data and actions are bound, safety model (what the model can't do), streaming/partial rendering, theming, accessibility, how humans edit the result afterwards, and maturity/adoption.

Then compare them against my "catalog + compose-only" design and recommend:
1. a description format for karbaft's view descriptions,
2. how the agent should discover what the catalog offers,
3. how to keep AI-generated pages from all looking the same,
4. how a human refines an AI-generated view without calling the AI again,
5. evaluation: how to measure that generated UIs are good.

Format the whole answer as a GitHub RFC in Markdown with these sections: Summary, Motivation, Prior art (a comparison table), Proposed design, Alternatives considered, Risks and open questions, References.
```

## Prompt 2 — Discussion: Persian/RTL design language that could win internationally

```
Research what a world-class, culturally rooted Persian (Farsi) digital design language could look like for websites and business dashboards, 2021–2026.

Cover: Persian/Arabic-script typography for screens (Vazirmatn, Estedad, Shabnam, IRANSans, Peyda, Kalameh and others — licensing, variable-font support, hinting, Persian digits); typographic scale and line-height for Persian vs Latin; mixed RTL/LTR (bidi) pitfalls; Jalali date and number UX; RTL mirroring rules for icons, charts, progress and motion; Persian visual heritage usable in UI (girih, Orosi stained glass, tilework, miniature painting, calligraphy) without cliché; and examples of Arabic-script or Middle-East digital work that won international recognition (D&AD, Cannes, TDC, Granshan, Webby, Awwwards) and why.

Output as a GitHub Discussion post in Markdown: an opening framing paragraph, then sections with bullet lists (Typography, Layout & bidi, Dates & numbers, Motion & icons, Heritage motifs, Winning examples), each ending with "Questions for the team". Finish with a "Proposed principles" list of 8–12 short rules.
```

## Prompt 3 — RFC: modern UX patterns for a business dashboard (2026)

```
Research the best current (2024–2026) UX patterns for a small-business owner dashboard used mostly on phones by non-technical owners: command palette, optimistic UI with undo, inline editing, view transitions, skeletons/streaming, empty states and onboarding, data tables on mobile, charts on mobile, notifications, AI assistant placement (side panel vs inline vs chat), and accessibility.

Use primary sources: Linear, Stripe, Vercel, Shopify Polaris, Atlassian, Material 3, Apple HIG, GOV.UK Design System, Nielsen Norman Group research, and Awwwards/UX Design Awards winners in the dashboard/SaaS space.

For each pattern: what it is, evidence it works (studies, metrics), when NOT to use it, accessibility and RTL concerns, and implementation cost. Then rank the patterns by value-for-effort for my product.

Format as a GitHub RFC in Markdown: Summary, Motivation, Patterns (one subsection each), Ranking table, Proposed adoption order, Risks, References.
```

## Prompt 4 — Issues: turn the five-year feature list into work

```
Below is my five-year feature list for the UI system [paste docs/ui-five-year-features.md].

For each item marked 🆕, research how leading products implement it today (with sources), estimate the effort (S/M/L) and the dependencies between items, and flag any item that conflicts with my constraints (self-hosted only, Iranian AI providers, compose-only AI, ≤ 2 KiB JS on public pages).

Output a list of GitHub issues, one per item, each in this exact format:
### <imperative title, ≤ 70 chars>
**Labels:** ui, <area>, <size>
**Why:** one or two sentences.
**Acceptance criteria:** 3–5 checkboxes.
**Prior art:** 2–3 links.
**Depends on:** issue titles or "none".
```

## Prompt 5 — Discussion: fill the gaps in our award research

```
I already researched design awards (Awwwards, FWA, CSSDA, Webby, iF, Red Dot, Apple Design Awards, D&AD, Cannes Lions, One Show, Clio). Fill these specific gaps, with primary sources only:
1. The FWA and CSS Design Awards official judging rules and scoring (from thefwa.com and cssdesignawards.com).
2. Official Awwwards Site of the Year winners 2022 and 2025, with jury commentary.
3. Cannes Lions Digital Craft and Design Lions judging criteria and weights (2025–2026 entry kits).
4. First-hand accounts (talks, interviews, case studies) of how Active Theory, Immersive Garden, Locomotive, Resn, Work & Co use generative AI tools in award-winning work.
5. Any Persian-language or Iranian digital product or website recognised by an international award 2018–2026.

Output as a GitHub Discussion post in Markdown, one section per gap, each with: Finding, Sources, Confidence (high/medium/low).
```
