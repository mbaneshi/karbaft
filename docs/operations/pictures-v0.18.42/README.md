# Pictures for v0.18.42 (branch train/v0.18.41, ef22e55a7)

**They wait for the founder's yes.** The before/after pictures were shown to them in this session's window at 06:49 UTC (10:19 Tehran).

The commit with the reference pictures: `af8e5573cf969ff2b3c489720ab831e2f4c2b6f3`, one commit on ef22e55a7, 18 files, nothing else. Take it with

```bash
git fetch origin claude/trusting-cray-sgnwz2 && git cherry-pick af8e5573cf969ff2b3c489720ab831e2f4c2b6f3
```

Do not merge this branch itself: it holds reports only.

Both suites were run to the end on this version (browser-site 153 tests on e1e360c32, which differs only in two release notes; browser-dashboard 989 in the
project `chromium` on ef22e55a7) with `--update-snapshots=changed`. **Exactly 18 pictures differ beyond the tolerance, and each is explained.**
The project `chromium-tree` was not run on them.

| cause | reference pictures | piece | before / after |
|---|---|---|---|
| 1. the search hint's words | content: faq-empty, posts; fleet-demos-list; 360, light and dark (6) | e1e360c32 | 1-search-hint.png |
| 3. an undated post shows no invented day | catalogue: karbaft, law, light-accent; light and dark; 360 and 1280 (12) | f8c58fd25 | 3-invented-date.png |
| 4. the header in line with the page column | the six of these 12 at 1280 | 4a1be89d9, b0aedf1fa, 55aa917ad (27 December, in v0.18.36) | 4-header.png |

faq-empty and posts also get the step numbers in Persian digits; the page had them before, the reference did not.

## 2. Inbox and failed sends on a phone (71d4fab1d, a51c0648b): no reference picture changes

Made for the founder with invented data at 360 px, before = v0.18.40 (28717d29d), after = ef22e55a7.

- `2b`, `2c`: after a decision by keyboard the focus was on the page (`BODY`); now it is on the next card, with its ring. Works as described.
- `2a`: **better and worse.** Columns before 58/33/195 px, now 95/95/95. "Before" is no longer squeezed, but a long "after" gets half the width: the card grows
  from 643 to 929 px, and with a link of 67 characters from 520 to 608. The field's name keeps 95 px it doesn't need. A share such as 25/30/45
  would serve both; that is for contract-file, not done here.
- No test covers this table at 360 px; the reference pictures of the inbox hold no proposal with a before and after.

## 5. The inbox table with columns 25/30/45: prepared, waits for the founder

One commit on e8fe6fc59 (today's head of train/v0.18.41), one file, ten lines more: `4a0fe26662fd922e63c16b0eb0d8270d2be2917f`. Not on the version. Pictures: `5-inbox-columns.png`.

| height of the card at 360, px | before (v0.18.40) | now, equal thirds | 25/30/45 |
|---|---|---|---|
| long new value, short old one | 643 | 929 | **775** |
| both long | 819 | 929 | **1039** |
| a link of 67 characters | 520 | 608 | **542** |
| a long field name | 423 | 445 | 467 |

- At 1280 all three give the same bytes in all four cases: the rule holds up to 40rem only. Nothing runs out of its column anywhere.
- **Better for a short old value, worse than now when both are long.** Both long is the ordinary case when somebody edits an existing text.
- A field without a label shows its raw name, and at 25% `question` breaks into `questio/n`.
- The real cause is three columns side by side in 286 px. On a phone the old value above the new one, each at full width, would serve all four cases;
  not built, since only the columns were asked for.
- No reference picture was changed. The dashboard suite was not run on this commit.

## A finding of its own: why v0.18.39 was green with an old header

`maxDiffPixelRatio: 0.002` in `playwright.site.config.ts` and `playwright.config.ts` counts against the whole picture. The catalogue at 1280 is 14,374 px high,
18.4 million pixels, so **36,797 may differ**. The whole header moving by 192 px changes about 2,950. Nothing in a header can turn such a picture red.
At 360 the limit is 11,599. The longer a page, the blinder its picture. 55aa917ad renewed 28 pictures but not these, because they were green.

Possible repair, not begun: an absolute limit (`maxDiffPixels`) beside the ratio, or a picture of the header alone. Either will show every
other reference that has silently grown old, so it needs a round of renewals and its own yes.
