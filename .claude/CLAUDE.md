# svelte-rust-stack

Open-source platform for Iran on Rust + Svelte. Horizon 1 = an Iranian WordPress in one binary; business ERP and public systems come later. Vision: `VISION.md`. Kernel ledger: `KERNEL.md`. Ideas not being built: `PARKING.md`.

## Hard constraints
- **Iranian providers only** at runtime: AvalAI (LLM online) plus a local model (first-class, for cutoffs), ArvanCloud (hosting/CDN/storage), Kavenegar + a second SMS gateway (SMS), Zibal (payments). Wrap each behind an adapter so a second provider can be added for failover.
- **No foreign runtime dependencies** in what users load: no Google Fonts, foreign CDNs or analytics. Vendor assets instead, because they may be filtered in Iran.
- **Persian-first:** RTL UI and Jalali dates everywhere. Commerce must integrate with the national e-invoicing system (سامانه مودیان).
- **Two deploy targets from one binary:** `cloud` (ArvanCloud) and `onprem` (mini PC in the business). Every feature works in both.
- **One rung at a time.** Don't start the next rung until the current rung's acceptance test passes. New ideas → `PARKING.md`.
- **License:** kernel/server AGPL-3.0; plugin SDK/API and themes Apache-2.0.

## Stack
SvelteKit frontend, Rust backend. Designs live in `docs/superpowers/specs/`.

## Repo layout
- `dev` = default branch; `main` moves only via `scripts/promote vX.Y.Z`.
- `gh-pages` = the public website (plain static HTML, deployed by GitHub Pages).
