# pixel-check

Compares a live site with a Karbaft preview, page by page, at several widths. Headless Chrome over CDP; `sharp` does the diff.

    cd tools/pixel-check && bun install
    bun run pixel-check.ts --config pixel.json [--only home-en,about-en] [--widths 375,768,1280] [--out ./pixel-out]

`pixel.example.json` shows the config. A real config names a client's host, so keep it with the site's private overlay, not here.
A pixel counts as different when any channel differs by more than 24/255; a height mismatch counts as different.
Masked: `video`, consent banners, dialogs, `time`; animations are off. A page passes under `threshold` percent (default 0.5).
Output: `<page>-<width>-{live,local,diff}.png` and `report.json`.
