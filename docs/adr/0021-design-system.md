# 0021 — One token structure, separate theme manifests (Rangnameh) · two-way

**Decision (approved 2026-12-07, FD-10).** One design-token source in the Design Tokens Community Group format (primitive, semantic and component tiers, plus a decorative layer never used for text, controls or state), compiled to CSS custom properties, TypeScript and Rust. Theme manifests map semantic tokens per mode and are versioned like packs: Karbaft's dresses the marketing site and dashboard, each customer's dresses its public site. Shared primitives come from a headless, accessible Svelte library, adopted only after an RTL keyboard and Persian-calendar check. Orosi light and dark first. Gates: contrast script, axe, screenshots, Lighthouse budget.
**Timing.** Built **after the first paying customer**.
**Why.** Five surfaces (marketing site, dashboard, public themes, docs, demos) would otherwise drift; sharing the structure while keeping manifests separate lets each brand differ without forking components.
**Supersedes** `docs/architecture/REVIEW_ROUND_2.md` §G ("do not unify admin and public tokens"). Details: `docs/architecture/ARCHITECTURE_BASELINE.md` §20.
