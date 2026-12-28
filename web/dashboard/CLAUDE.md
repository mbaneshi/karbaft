# web/dashboard: the owner's screens (SvelteKit)
Only rules a script or test checks are written here; the check is named beside each. Run from `web/dashboard` with `pnpm`.
- No hard-coded colour, size or radius (FD-27): `pnpm lint:styles` (`scripts/style-lint.mjs`).
- The generated design tokens are up to date: `pnpm tokens:check` (`scripts/tokens.mjs --check`).
- Types and Svelte are sound: `pnpm check`. Unit tests: `pnpm test`.
- Screens look as approved in every brand, mode and width: `pnpm e2e` (Playwright snapshots; `pnpm e2e:docker` is the one CI runs).
- Tokens, style lint, check and unit tests run in CI's `web` job: `.github/workflows/ci.yml` ("dashboard install" to "dashboard test").
