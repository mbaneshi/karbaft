# Old pull requests: shop, packs, lessons (28 December)

Base `train/v0.18.36` `9ca369a13`.

| Pull request | Verdict |
|---|---|
| #1416 (a buyer in Portugal can order) | take; in the combined run |
| #1411 (a form in a proposal's preview sends nothing) | take; in the combined run |
| #1410 (test: a paid period lasts as long as it was bought for) | take; in the combined run |
| #1407 (five Rust library updates) | take; in the combined run |
| #1409 (six dashboard library updates) | take five; Playwright stays at 1.66.0 |
| #917 (sample home pages for five trades) | replaced by the trades' own openings already in the base: dentist `9bb942f1`, mobile shop `be9349ed`, salon #1309, surveyor and law office #1320 |
| #1082 (first-month guide to charges) | take its one commit `1799fce19`, ready 29th 12:00 |

## #917

Its parent #891 is merged; its own four commits (`753018caa`, `87cf798ee`, `a3137ce84`, `bba1d1150`) are not in the base.
The base later gave all five trades new openings (also `98935c21`, `8e8bb14b`, `af3ef530`, `39a07c07`). A trial merge conflicts
in all five `pack.json` files, and taking the pull request's files would undo later additions such as the packs' `phone` key.
Part of its wording is already in the base.

## #1082

Names no price or sum: only the unit (toman) and the hours reminders go out. Screen, tab and button names still match the code.
To do: cherry-pick `1799fce19` (the head commit is an unrelated test fix and is dropped), resolve the lesson lists and messages,
add Portuguese, check the guide is hidden on a site without rial, retake the pictures.

## Library notes

Nothing in #1407's notes changes behaviour we use beyond tokio's fixes. Of the dashboard five: bits-ui fixes touch components
we use; svelte 5.62 marks `class:` and `{@const}` as deprecated (warnings only).

Playwright 1.66.1 needs Chromium 1260; the `v1.66.0-noble` image in `ci.yml` holds 1259. The update and the image tag move
together on `claude/playwright-1-66-1`.
