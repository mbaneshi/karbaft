# svelte-rust-stack

ERP for small businesses in Iran, built on Iranian infrastructure only. Vision and scope: `README.md`.

## Hard constraints
- **Iranian providers only** at runtime: AvalAI (LLM), ArvanCloud (hosting/CDN/storage), Kavenegar + a second SMS gateway (SMS), Zibal (payments). Wrap each behind an adapter so a second provider can be added for failover.
- **No foreign runtime dependencies** in what users load: no Google Fonts, foreign CDNs or analytics. Vendor assets instead, because they may be filtered in Iran.
- **Persian-first:** RTL UI and Jalali dates everywhere. Must integrate with the national e-invoicing system (سامانه مودیان).

## Stack
SvelteKit frontend, Rust backend. Architecture not decided yet; it goes through a spec in `docs/superpowers/specs/`.

## Repo layout
- `dev` = default branch; `main` moves only via `scripts/promote vX.Y.Z`.
- `gh-pages` = the public website (plain static HTML, deployed by GitHub Pages).
