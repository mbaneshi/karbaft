# New definition of Karbaft: where it goes, what it touches (preparation, 28 December 2026)

**Status.** Preparation only. The new definition itself has **not** been given (the founder's message of about 10:48 says only "[text above]"), and session 3 does not write one, not even as a suggestion. Nothing here changes a file that holds the definition. Where the text goes in, this file marks `[NEW DEFINITION: the founder's text goes here, unchanged; not written by session 3]`. The final text is shown to the founder once, whole, before it is merged. The sales texts of karbaft.ir are not part of this; they come after the founder's yes.

Base: `dev` 67052936f.

## 1. The places that hold the old definition (list first, change after the text is here)

| File and line | What it says today | What to do when the text is here |
|---|---|---|
| `.claude/CLAUDE.md` line 3 | "Open-source platform for Iran on Rust + Svelte. Horizon 1 = an Iranian WordPress in one binary; business ERP and public systems come later." | Replace with the new definition. **Not edited from a peer's word:** needs the founder's own words in the editing session's window. The proposal is in the file beside it (section 3). |
| `.claude/CLAUDE.md` "Hard constraints", first four bullets | The Iranian rules, phrased for the whole product | Move under a heading "خطِ ایران" (the Iran lane), word for word (section 3). |
| `VISION.md` line 3 | "An open-source system, built in Rust and Svelte on Iranian infrastructure, that helps make Iran digital, modern and transparent." | Replace with the new definition. |
| `VISION.md` line 5 (heading) and 7 | "Horizon 1 (now): an Iranian WordPress in one binary"; "replaces WordPress for Iranian sites" | Decide with the text: the heading and the paragraph restate the definition; the founder's text says whether Horizon 1 stays a horizon. |
| `VISION.md` line 9 | "proved first on a real small business, a real surveying office in Shiraz" | History of the proof; keep unless the text contradicts it. |
| `README.md` line 3 | "One program that runs a business's website and the work behind it: Persian-first, on Iranian services, in the cloud or on a small machine in your own office." | Replace with the new definition; "on Iranian services" is a lane fact, not a definition of the product. |
| `README.md` line 59 | "Sites outside Iran follow their own rules ... ADR 0029" | Stays true; may be reworded to name the two lanes by their new headings. |
| `KERNEL.md` lines 3 to 5 (the introduction) | "The kernel is the small, stable core that every site, plugin and business package builds on. It knows nothing about any one industry." No "Iran" in it. | Check against the new text; probably a sentence at most. |
| `docs/adr/0029-foreign-lane.md` | Status and Context speak of "the Iran lane" and of the `.claude/CLAUDE.md` constraints "unchanged: they apply to every `iran` site" | Must agree with the new heading "خطِ ایران" (section 4). |
| `docs/architecture/ARCHITECTURE_BASELINE.md` line 40 | "the `CLAUDE.md` hard constraints (Iranian providers only, no foreign runtime assets, Persian-first, one binary with two targets, licences). Those constraints remain in force unchanged." | Re-point to the heading; the sentence stays true if no rule is softened. |

## 2. What contradicts any definition wider than "for Iran"

These are not changed now. They are the lines that would be false or misleading if the product is defined wider than Iran, so that the text can be checked against them.

1. `.claude/CLAUDE.md` line 3, "platform for Iran" and "an Iranian WordPress": a wider definition removes both.
2. `.claude/CLAUDE.md` Hard constraints, "Iranian providers only at runtime" and "No foreign runtime dependencies": written for the whole product, true only for an Iran-lane site. ADR 0029 already says they apply to every `iran` site and that a foreign lane has its own rules.
3. `.claude/CLAUDE.md` "Persian-first: RTL UI and Jalali dates everywhere. Commerce must integrate with the national e-invoicing system": "everywhere" and the e-invoicing duty are Iranian. **Question for the founder, not decided here:** does this bullet go under "خطِ ایران", or stay general with only the e-invoicing part under it? (A Portuguese site, ADR 0609 and `docs/superpowers/specs/2026-12-19-multi-brand-multi-market-model.md`, already works in euro and Portuguese.)
4. `.claude/CLAUDE.md` "Standing facts" and the line "Iranian providers" in "Capability lanes": mention Iranian services as facts of today's sites; check once the text is here.
5. `VISION.md` line 3 and line 5, as above. Horizons 2 and 3 of `VISION.md` ("business platform", "public systems") are worded for Iran; check.
6. `README.md` line 3 and the "what it does today" lists that say Persian-first and Jalali as the product; they stay true as features.
7. `docs/KARBAFT_MASTER_REFERENCE.md` rows 44 to 53 ("Iran AI/infra", "Iran" and "Global" competitor rows): research; not a definition.

## 3. The Iranian rules under their own heading

The proposal for `.claude/CLAUDE.md` is in `docs/operations/2026-12-28-new-definition-claude-md-proposal.md`: old and new side by side, with the text of each Iranian rule **identical**, so that one sees no rule was lost or softened. It is a proposal file; `.claude/CLAUDE.md` is not edited here.

## 4. ADR 0029 must agree

- The first sentence of its Status says the two constraints "are unchanged: they apply to every `iran` site". That stays true. It names `.claude/CLAUDE.md`'s "Hard constraints" as the place; when the rules move under "خطِ ایران" its wording must name that heading.
- Its Context calls the constraints "right for the Iran lane". No change.
- Nothing in 0029 defines the product; it defines a second lane. A line "old definition" is not needed there; one pointer line to the new heading is.

## 5. Historical documents: one line "old definition" each (list first)

These hold the old definition as history and are not rewritten. Each takes one line, when the text is here: "old definition: the text above is the definition of before 28 December 2026."

- `docs/architecture/AUDIT.md` line 17 ("a Persian-first website/CMS platform for Iranian small businesses").
- `docs/architecture/reviews/2026-12-07-fable/PASS_A.md` (its summary line 39, and line 24 where it quotes the old `CLAUDE.md`).
- `docs/research/chatgpt-prompts.md` (holds "for Iran" phrases; check before the line is added).
- The Iran-lane and foreign-lane specs (`docs/superpowers/specs/2026-12-17-foreign-lane-on-ger-rfc.md` and the four like it) are about lanes, not the definition: **no line needed**, listed so nobody edits them by mistake.
- `docs/old-prs/*` and `docs/releases/*` are records of what was; no line.

## 6. Not part of this

The sales texts of karbaft.ir, the landing pages and the dashboard wording. They come later, after the founder's yes.
