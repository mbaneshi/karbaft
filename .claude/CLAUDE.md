# karbaft

Open-source platform for Iran on Rust + Svelte. Horizon 1 = an Iranian WordPress in one binary; business ERP and public systems come later. Vision: `VISION.md`. Kernel ledger: `KERNEL.md`. Architecture: `docs/architecture/ARCHITECTURE_BASELINE.md`. Ideas not being built: `PARKING.md`.

## Hard constraints
- **Iranian providers only** at runtime: AvalAI (LLM online) plus a local model through the same OpenAI-compatible contract (target: first-class for cutoffs, meaning a tested local server, documented config and failover; not yet verified — H1), ArvanCloud (hosting/CDN/storage), Kavenegar + a second SMS gateway (SMS), Zibal (payments). Wrap each behind an adapter so a second provider can be added for failover. Foreign providers (e.g. OpenRouter via a server abroad) only as optional, metered, server-side extras with an Iranian fallback; the critical path stays Iranian (FD-21).
- **No foreign runtime dependencies** in what users load: no Google Fonts, foreign CDNs or analytics. Vendor assets instead, because they may be filtered in Iran.
- **Persian-first:** RTL UI and Jalali dates everywhere. Commerce must integrate with the national e-invoicing system (سامانه مودیان).
- **Two deploy targets from one binary:** `cloud` (ArvanCloud) and `onprem` (mini PC in the business). Every feature works in both.
- **One phase at a time** (platform spec `docs/superpowers/specs/2026-12-06-platform-design.md`, build order): **E** engine (exit: the `faq` module touches no core/server/dashboard file) → **S** thin slice through every layer (acceptance: the north-star demo) → **W** widen. Timeboxed; what misses the date moves to W, cut from the bottom of the spec's cut list. First starter pack: professional services. Own sites move as each is fully covered (ADR 0018, amended). Don't start the next phase until the current one's exit test passes. New ideas → `PARKING.md`.
- **Current phase (Baseline v1.0, 2026-12-07):** Phase S items 4–7 moved to W. Next is **H0 safety** (baseline §14), in its stated order; no real lead data on a public host before H0-3, and no customer before H0's exit test. The site move and control plane wait until after the first paying customer. The design system and Composer (FD-18, spec `docs/superpowers/specs/2026-12-07-rangnameh-composer-design.md`) are built after H0-4.
- **Capability work in parallel with H0 (FD-23):** one lane per worktree, shared seams land first; no real money or customer data before H0's exit test. Billing is a prepaid wallet per business (FD-20); industry feature sets are composed from shared capabilities (FD-22).
- **Three boxes (FD-24, FD-33):** engine (`karb`, Karbaft-branded per FD-33; formerly the neutral `ground`) · control room (Karbaft operator; central Postgres later) · customer space (one SQLite per business; karbaft.ir is one). The control room talks to sites only through their API. Every feature names its box. Dashboard kit and the two power dashboards come before Rangnameh R2 (FD-25; spec `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`).
- **UI catalog (FD-27):** everything visible is a catalog entry with one description; people, the agent and modules compose, developers add entries that pass the conformance suite (brands × modes × widths × motion, behaviour parity). Preview is faithful and side-effect-free; theme derivation lives once in Rust; ≤ 2 KiB gzipped decorative JS per public page. Spec `docs/superpowers/specs/2026-12-08-ui-catalog-design.md`.
- **Primitives from real consumers:** two consumers to enter the kernel, three to freeze it (`KERNEL.md`). Don't build row 2 before row 1 runs a real business. RAM per site stays a measured metric (`docs/metrics.md`); the owner's own infra bill is cut by server migration outside karb (ADR 0018).
- **Platform services are ours:** data, SMS, AI, payments, Bale and social are built on karb and configured per site on the Connections page (deferred to Phase W); provider accounts are ours by default (metered, capped), bring-your-own optional (ADR 0019).
- **Plugins are compile-time crates** (WASM is parked). External tools (e.g. the Houshkar lead engine) stay userland and talk to the kernel via its API.
- **Lead and customer data is personal data:** retention rule, audit on export, redaction before any AI call.
- **Manifests seed, the dashboard owns:** `karb pack apply` adds only what is missing, with a `--dry-run` preview; an export that writes state back is planned for H1 and does not exist yet.
- **License:** kernel/server AGPL-3.0; plugin SDK/API and themes Apache-2.0.

## Stack
SvelteKit frontend, Rust backend. Designs live in `docs/superpowers/specs/`.

## Repo layout
- `dev` = default branch; `main` moves only via `scripts/promote vX.Y.Z`.
- `gh-pages` = the public website (plain static HTML, deployed by GitHub Pages).
