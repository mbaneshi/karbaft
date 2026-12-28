# Before-and-after pictures of the #670 looks

For the person who chooses which looks go in. Nothing here is a client's: the site is the shipped **dental pack**
(`packs/dental`, a sample clinic: the page says so itself), the pages are made by the script from invented text, and the
network is closed (every request that leaves the site is aborted).

**Run** (a program built from this branch, then, from `web/dashboard`):

    KARB_BIN=/path/to/karb node e2e-site/look-pics.mjs <feature> <port> <outdir>

The script starts the pack with `e2e-site/serve-proof.mjs dental <port>` (a fresh data folder, an admin `admin` with the
fixed test password the suite uses), makes two pages, `p-before` and `p-after`, through the API, and photographs each in Chrome.

| feature | what is switched on in `p-after` (nothing in `p-before`) |
|---|---|
| `shadow` | boxes with `shadow` soft, deep, hard; `hover` grow, underline and bar (one picture with the pointer on the deep box) |
| `connector` | a stack of four steps and a grid of three, each with `connector: line` |
| `badge` | number badges 1-2-3 on three cards, a sticker, an outline badge (before: plain numbers and text) |
| `textfill` | theme blend `blend-1` (tone-4 to tone-5); a display heading with `text_fill`; a `palettes` block of three swatches |
| `mode` | `theme.mode` dark, then light; same page, browser in light (and in dark for the pinned light) |
| `footer` | the `footer` settings group: address, phone, hours, two link groups, Instagram |

**Width:** phone 390 px and desktop 1280 px, full page. Chrome, light scheme, reduced motion, Persian (`fa-IR`).
**Order the founder sees most:** footer, shadow, textfill (with palettes), mode, badge, connector.
**Output:** `<outdir>/before-*.png` and `after-*.png` (`phone` and `desktop`); mode and shadow add a few more, named in the file.
Look at them before they go to the founder: is the difference visible at a glance, and is the sentence true?
