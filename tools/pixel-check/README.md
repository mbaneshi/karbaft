# pixel-check

Compares a live site with a Karbaft preview, page by page, at several widths. Headless Chrome over CDP; `sharp` does the diff.

    cd tools/pixel-check && bun install
    bun run pixel-check.ts --config pixel.json [--only home-en,about-en] [--widths 375,768,1280] [--out ./pixel-out]

`pixel.example.json` shows the config. A real config names a client's host, so keep it with the site's private overlay, not here.
A pixel counts as different when any channel differs by more than 24/255; a height mismatch counts as different.
Masked: `video`, consent banners, dialogs, `time`; animations are off. A page passes under `threshold` percent (default 0.5).
Output: `<page>-<width>-{live,local,diff}.png` and `report.json`.

## Two builds side by side (the proof site, UI primitives stage 5e)

    bash tools/pixel-check/proof.sh

Builds `themes/storefront` with the neutral overlay `crates/server/tests/fixtures/storefront-overlay`, starts four local servers
(today's storefront, the storefront proof pack with no theme package, houshkar.ir's pack version 1 and version 2), shoots the
pages of `proof.json` at 360 and 1280 px in light and dark, and writes `$TMPDIR/karb-proof/shots/index.html`: today beside data,
the diff on demand, the percent per page and what is known to differ. It takes the e2e lock and stops the servers it started;
nothing in the repository changes. The number is a report, never a gate.

Flags it uses: `--mode light|dark` (emulates `prefers-color-scheme`, puts the mode in file names, writes `report-<mode>.json`),
`--labels today,data` (names the two sides in the report), `--report-only` (no threshold, no pass). A page in the config may name
its own hosts (`live_base`, `local_base`). Without the new flags the tool behaves as before.
