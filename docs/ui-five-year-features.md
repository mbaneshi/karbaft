# UI system: the five-year feature list

**Status:** notes, not a design. Recorded 2026-12-14 from a conversation with the founder: "all winning design, creativity, AI involved" features for the next five years. Nothing here is approved for building. To build one, pick it, run it through a design spec (`docs/superpowers/specs/`), and get the founder's go.

**Builds on:** UI catalog (FD-27, `docs/superpowers/specs/2026-12-08-ui-catalog-design.md`), Rangnameh and the Composer (FD-18, `2026-12-07-rangnameh-composer-design.md`), dashboard kit (FD-25, `2026-12-08-three-boxes-dashboard-kit-design.md`).

**Tags:** ✅ exists · 📝 in a spec · 🆕 new idea

## 1. Foundation (solid for five years)
- Design tokens as the single source of truth: colour, type, spacing, radius, motion. 📝 Rangnameh
- Derived themes: one brand colour → full light and dark palette, contrast-checked. 📝 derivation in Rust
- Machine-readable component contracts: props, variants, slots, data needs; read by people, the editor and the AI. 📝 FD-27
- Conformance suite: brands × modes × widths × motion, plus accessibility (axe) and visual regression. 📝 partial
- Container queries: components adapt to their box, not the screen. 📝
- Versioned catalog with codemods, so upgrades never break customer sites. 🆕

## 2. Modern UX
- Command palette (⌘K): navigate, create, search, run actions, ask the AI. 🆕
- Optimistic UI with undo everywhere instead of "are you sure?" dialogs. 🆕
- Inline editing on the real page. 📝 Composer
- View transitions (smooth page and panel morphs), respecting reduced motion. 🆕
- Skeletons and streaming instead of blank spinners. ✅ Skeleton
- Smart empty states that teach and offer a one-click starter. ✅ partial, lessons #232
- Bento layouts, depth and expressive type, as variants and used with restraint. 📝 bento variant
- Accessibility and RTL first-class: bidi text, Persian digits, Jalali dates, keyboard, screen readers. ✅ mostly
- Visitor preferences (dark mode, text size, reduced motion), stored only in the visitor's browser. 📝

## 3. Creativity (unique, not templated)
- Block variants with controlled variety, so two sites in one industry don't look like twins. 📝
- Brand kit from a logo or photo: colours, fonts, mood. 🆕
- Persian-native design language: Orosi motifs, Persian type scales, cultural pattern presets. 📝 Orosi preset
- Motion presets (calm / lively / playful) as one setting. 🆕
- Illustration and icon sets that recolour to the theme. 🆕
- Industry packs carrying both look and data. ✅ dental, 📝 more

## 4. AI involved
- Prompt to site: describe the business in Persian → full draft site in preview. 🆕 (`karb pack apply` is the seed)
- The AI composes from the catalog and never writes raw code or HTML. 📝 FD-27 rule
- Generative dashboards: a question → a view built from kit charts, then adjusted by hand. 📝 "agent-built views"
- AI design critique: contrast, hierarchy, text density, weak calls to action. 🆕
- AI copywriting per block: rewrite, shorten, change the tone, translate; personal data redacted first. 🆕
- AI image work: generate or clean hero and product images, remove backgrounds, Iranian providers only. 🆕
- Voice/chat editing from the dashboard or Bale ("make the header darker"). 🆕 conversational OS direction
- Catalog-gap detection: a missing component becomes an issue, not a hack. 📝
- Visitor personalisation within the owner's rules. 🆕 later, privacy-gated
- A/B testing with AI-proposed variants the owner approves. 🆕

## 5. Ownership and control
- Three layers of control: platform guarantees → owner within ranges → visitor preferences. 📝
- Drafts, preview, history and one-click restore for every change, human or AI. 📝 changesets
- Approval gates on AI changes: the AI proposes, the owner approves. ✅ engine approvals
- Extension by developers: new components and blocks as compile-time crates, same contract, same tests. ✅ plugin model

## Claude's take (not decided)
About half is already designed. The new AI rows in section 4 are where karbaft could jump ahead of WordPress and Wix; prompt-to-site and generative dashboards are the two biggest. Next step: the founder picks 3–5 for a design spec.
