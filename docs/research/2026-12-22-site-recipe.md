# Site recipe: what it can choose, and what it cannot yet

**Date:** 2026-12-22 · **Status:** research note with the first recipe (`karb pack apply --recipe`, `docs/guides/site-recipe.md`). Read from `dev` at `ff1e516`. Box: engine for the recipe; control room for the form; the host for the job runner.

## What a recipe chooses today

Everything `pack apply` could already take, plus the theme keys the settings already hold:

- the industry: one of the nine packs under `packs/` or a built-in pack;
- the pack's direction (a whole theme and some block variants; `dental`, `dental-leads` and `engineering` ship two each beside `default`);
- the look (the ids of `design/tokens/looks.json`), two brand colours, the pair of typefaces and the roundness;
- the base language, which sets the reading direction, and the extra languages;
- the nine business fields of a vars file.

## What it cannot choose yet

| Choice | What exists | What would make it possible |
|---|---|---|
| Page skeleton (which sections a page has) | Each pack writes its pages in full | Skeletons as data that a pack or a recipe names by id; a recipe key `skeleton` per page. Two are being built as data now by another session |
| Section order | Fixed by the pack's page documents | With skeletons as data: an ordered list of section ids in the recipe, checked against the skeleton |
| Which block variant | Only through a pack's direction | A recipe key `variants` (page → block → variant) through the same check `directed` uses |
| Typeface outside the pairs | `type_pair` picks from the theme's fixed pairs; `heading_face` and `body_face` exist in the theme | Add the two face keys to the recipe's theme part once their allowed values are settled |
| Density, motion, scales | Theme keys, not in the recipe | Add the keys; no engine work |
| Which modules a tier switches on | A pack's `modules` list is all or nothing | A recipe key `tier` that maps to a module list held as data beside the plans |
| Words in another language | The base language only sets direction and normalising | Packs with translated text, or a translation step after apply (`karb translations import`) |
| Pictures of the business | Packs ship sample pictures | A recipe key that names uploaded files; needs the file module |
| Directions for six of the nine packs | Only three packs ship directions | Either write directions for the rest, or derive them: with the recipe's theme part, a "direction" can already be composed from a look and two colours without the pack shipping one |

## From the form to the site

Today the control room's demo form and the host carry very little:

- `ProvisionRequest` (`crates/fleet-proto/src/types.rs`) holds `site`, `pack`, `release`, `business_name` and `city`.
- The job runner (`deploy/karb-job-runner`) copies a vars file byte for byte, never parses it, and runs `karb pack apply` with the pack directory and that file. It passes no direction.

For a recipe to travel that path:

1. **The form** offers the choices: direction (from `karb pack directions --json`), look, colours, and the remaining business fields. It builds a recipe and checks it against `packs/recipe.schema.json`.
2. **The request** carries the recipe as one bounded JSON value in place of the two free-text fields, or beside them for one release so old hosts keep working. The signed envelope and the job id stay as they are.
3. **The job runner** copies the recipe file as it copies the vars file today (bounded size, never parsed) and passes `--recipe` in place of `--vars`. The recipe's `pack` must be forced to the pack the request names, or the runner must refuse a recipe whose `pack` is a path: a recipe from the form must not point at a directory of its own choosing.
4. **The host's size limit** for the file rises from 2048 bytes (vars) to the recipe's 8 KiB.

None of this is changed by the pull request that adds the recipe: the form, the request and the job runner are another lane's.

## Not verified

- Whether every look reads well with every pack; only that each applies and renders.
- The English reading direction was checked on the home page of one pack.
- The control room's form code was read only for the fields it sends.
