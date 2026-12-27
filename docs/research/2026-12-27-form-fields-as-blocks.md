# Form fields as blocks: stopped before building, one choice to make

**Date:** 2026-12-27. **Status:** nothing is built. This is the half page asked for if the work needs a new kernel concept. It does, if each field is a block of its own. A smaller shape needs none.

**Earlier work.** No attempt at field blocks was found among the branches and the open issues and pull requests with "form" in the title. The owner's own questions (#1325, `feat/form-questions`) are in `dev`: up to four, written or multiple choice. #450 (multi-step form with uploads) is open and asks for a spec first. #830 and #844 name the wish: "`field` nodes as children of `form`".

## A. Each field is a block inside the form

Four things are missing in the kernel:

1. **A rule that reaches past the direct parent.** `page_accepts` (`site/node.rs`) looks only at the parent. A field inside a grid inside a form needs "somewhere under a form", and no form inside a form.
2. **A rule about the whole form.** Exactly one name and one phone, consent present, no field twice. Moving or deleting a block, and saved pieces, must respect it too.
3. **Posted fields read from the tree.** `BlockAct.posts` is a fixed list, and it is exported through `sdk.rs`, so changing it changes the sdk.
4. **The form's state handed down.** Errors, typed values and first focus must reach blocks that are drawn on their own.

Together these are a new concept: a block that owns what stands below it. The form is its only consumer today, and `KERNEL.md` asks for two.

## B. The form stays one block and lists its fields

A new variant of `form` with a `fields` list: name, phone, message, or one of the owner's questions, each with a width (full, half, third). The page decides which, in what order, and how they share a row.

- No new kernel concept and no sdk change. The list is checked beside `question_list_errors`, and the submit still goes through `action::run`.
- The variant joins `consent_variants`, so consent is always asked. The template always writes the consent tick and the trap field, and neither can be listed.
- Forms without the list keep their template path, so their bytes should not change. The byte comparison would have to show it.
- **What it cannot do:** put other blocks (a picture, a heading) between the fields, or place fields in a free grid.

## Recommendation: B

The one sketch described in detail (counter 8) wants its fields as one horizontal bar, which B gives. The other five are recorded only as "form fields". **I do not have the sketches, so I cannot say that B makes all five sections whole that wait for this alone.** Session 2 can check: karbaft 8, stage 8, film 12, showcase 8 and counter 8. If one needs something between the fields, A is the honest answer for it.

B does not block A later, but its list would stay in stored pages and have to be supported.

**To decide:** A or B. The shape is stored in customers' pages, which is why it was not chosen here.
