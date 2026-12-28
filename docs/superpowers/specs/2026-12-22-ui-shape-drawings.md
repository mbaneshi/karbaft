# Shape: drawings that draw themselves (the `drawing` block)

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): built. The block `drawing` has `start` and `pace` as written here.

Date: 2026-12-22. Part of #670 (the UI primitives program). Package 2 (the small drawing vocabulary), beside the `icon` block. A builder holds the pull request against this note; a reviewer checks it against the same note. Every path is relative to the repository root. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply, all twelve, unchanged.

## What it is

A `drawing` is a small picture made of strokes and shapes that draws itself (a line draws a tooth, a route draws to a pin, a thread draws down between sections) and then rests, complete: with `start: load` it plays once, within five seconds, and rests (the founder's hero A, what a first screen uses); with `start: view` it follows the scroll as it comes into view and un-draws on the way back. It is written once, as a source file, and the engine writes it into the page with the site's own colour tokens, so dark mode, brand colours and the site's motion settings all work. The same source also produces the standalone file used by the first step (a picture shipped under `themes/default/static/drawings/`, shown as an ordinary image, for the hero only).

No script. No kernel line: it follows the `icon` block's route (a leaf block in `crates/modules/blocks`, a template function in `crates/server/src/render.rs`, a generated data file), so there is no `core-change` label.

## Where it lives

- Sources: `design/drawings/<name>.svg`, one per drawing, in a strict dialect (below). Generated, like the icon sprite: `themes/default/static/drawings.json` (the inline fragments and their timelines, read by the server) and `themes/default/static/drawings/<name>.svg` (the standalone files). A test fails if a generated file is not what the generator makes from the sources.
- Block: an entry `drawing` in `crates/modules/blocks/src/layout.rs` (group `layout`), props in `layout_props.rs`, template `themes/default/blocks/drawing.html`, a fixture in `fixtures.json`.
- Template function: `drawing(name, label=, start=)` in `crates/server/src/render.rs`, next to `icon`.
- Rules: emitted once on a page that holds a drawing, by `crates/server/src/style.rs`, in the page's own style, only for the classes the page uses.

## The block

| Prop | Allowed | Default |
|---|---|---|
| `name` | one of the generated drawings' names | required |
| `label` | text, at most 120 characters, translatable: what the drawing shows | none: the drawing is decoration (hidden from assistive technology) |
| `start` | `load` (plays once when the page loads, then rests: use it for the first screen), `view` (follows the scroll as it comes into view and un-draws on the way back; used for the sections below the first screen) | `view` |
| `pace` | `brisk`, `calm` | `calm` |

Style keys: those every block takes today (room after, hidden under a screen size, `enter`, `hover`, and the Part A `size` is not offered). A drawing's size comes from its column (`inline-size: 100%`, the aspect ratio from its view box, never taller than the screen). No raw value anywhere.

## The source dialect (what an author may write)

- Elements: `svg` (with `viewBox`), `g`, `path`, `circle`, `ellipse`, `rect`, `line`, `polyline`, `polygon`. Nothing else: no `script`, no `style` element, no `foreignObject`, no `image`, no `use` of another file, no text, no filters, no gradients, no external `href`. Attributes: the geometry and `id`, plus the classes and `data-` attributes below. No `style` attribute, no event attributes.
- Colour by role, never by value: `class="line"` (stroke in `--color-border-strong`), `class="ink"` (fill and stroke `--color-text-default`), `class="accent"` (`--color-accent-edge`: the accent colour tuned for lines, because `--color-accent-default` is too faint for a line in some themes, for example the gold ones; a line needs 3 to 1), `class="soft"` (fill `--color-surface-raised`), `class="brand"` (`--color-text-brand`). A raw colour in a source file is refused by the generator.
- Movement by beats: an element may carry `data-do` (`draw`, `fade`, `rise`, `pop`, `swing`), `data-at` (the beat it starts, an integer from 0) and `data-for` (how many beats it lasts, 1 to 6). `draw` is a stroke drawn along its length (the generator sets `pathLength="1"`); `fade` is opacity; `rise` is a small move up into place (at most 12 view-box units); `pop` is a scale from the element's centre from 0.6 to 1; `swing` is a rotation of at most 8 degrees that returns. Nothing else animates. One beat is set by the block's `pace` (below), never by the source file.
- The end frame is the base state: every animation runs `from` the hidden or undrawn state `to` the drawn state with `animation-fill-mode: backwards`, so with no animation (reduced motion, a browser that does not play it, a site with motion off, a printed page) the picture is the whole drawing.

## The pace

A drawing's total time is its own beats times the length of one beat, and the length of a beat is the block's `pace`, a closed list: `brisk` is 200 ms a beat and `calm` is 400 ms a beat (the two lengths live in the same data file as the motion steps, not in the generator; the labels are the words the sequence step already uses). So a drawing of eight beats takes 1.6 seconds brisk and 3.2 seconds calm, and the default, `calm`, gives the unhurried drawing a page of this kind wants.

The pace is independent of the site's general motion speed (`motion.base`), but never of the site's motion setting: when the site's motion is off, or the visitor asks for reduced movement, the drawing does not play and shows its end frame, whatever its pace. The pace is read only inside that gate. A drawing's last beat times 400 ms must still be at most five seconds, so a source file has at most twelve beats; the generator refuses a longer one.

## Guarantees, each with the test that holds it

1. **Safe by construction.** The generator refuses any element, attribute or value outside the dialect, and a file over 8 KB; a test feeds it one file per forbidden thing (a script, an `href`, a raw colour, a `style`, text) and expects a refusal for each, and walks every shipped source.
2. **Five seconds, once.** The last beat any element ends on times the longest beat (`calm`, 400 ms) is at most 5 seconds (at most twelve beats); the generator computes it and refuses a longer drawing; the animation runs once (`animation-iteration-count: 1`); with the site's motion off or reduced movement asked for, nothing plays at either pace (a test holds both).
3. **End frame is the whole drawing.** A test renders every drawing with animations disabled and compares it with its own end state (the same elements, all drawn), so reduced motion, motion off and the standalone still file are one picture.
4. **Reduced motion and the site's motion setting.** The animation sits behind the same gate as `enter` (the device's reduced-motion setting and the site's own motion setting), tested by the existing motion checker in `crates/server/tests/common/motion.rs` over a page that holds one of each drawing.
5. **Two starts, each with its fallback.** `start: load` is a time-based animation that plays once and rests. `start: view` uses a scroll-driven timeline (`animation-timeline: view()`) only where the browser supports it (`@supports`), so it follows the scroll and un-draws on the way back; where it is not supported a `view` drawing shows its end frame (`@supports not (animation-timeline: view())` turns its animation off), never a drawing that finished unseen. A drawing in the first screen should use `load`: under `view` it would already be part-way along at page load. The field's hint says so. No script in either case.
6. **Tokens, so dark mode and brand colours follow.** The drawing's colours are the page's tokens, so they change with the site's mode switch and each look; a test checks the roles (`line` against the page and card surfaces at 3 to 1 in every brand and both modes, `ink` at 4.5 to 1), so no drawing can be unreadable on a dark page.
7. **Accessible.** A labelled drawing is exposed as one image named by `label`; without a label it is hidden; it holds no focusable content; right to left mirrors nothing unless the source marks `data-flip` (a drawing that must not mirror, such as a tooth, does not).
8. **Light.** One fragment is at most 6 KB after generation; the shared rules are about 700 bytes once per page; a page with no drawing carries nothing new, and every golden passes unrefreshed: the catalogue goldens (`catalogue.json`, `schemas.json`, `layout_catalogue.json`) gain one entry, named in the pull request.
9. **Same powers for a person and the assistant.** A catalogue entry with one description, so the block picker, the outline, pieces, packs and the assistant's page operations offer it; the `name` choices come from the generated list, like `icon`'s.

## What a new drawing costs its author

An SVG drawn in any editor, then three edits: remove what the dialect forbids (the generator lists each), give each element a colour class, and add `data-do`, `data-at` and `data-for` to what should move. The generator tells the total time, the size and anything refused; a drawing is usually 30 to 60 minutes once the first few exist. It is a pull request (a new file under `design/drawings/`), not a setting: owners choose from the shared set; an owner's own drawing is the vector asset kind, a separate and later piece with its own checks.

## What stays out

Text inside a drawing; gradients, filters and masks; an owner's own drawing; anything that loops or restarts; a drawing that answers a click; a script of any size; a drawing used as the only way to learn something (always with its meaning in the page).

## Back-out

Remove the block from a page, or switch the `drawing` entry off in the catalogue; a stored block of an unknown name renders nothing and the page still saves. The first step's standalone files can stay: they are ordinary static files.

## Size and cut

One pull request, about 300 lines of Rust and templates, the generator (about 150 lines), the shared rule block, three first drawings (the tooth, a route, a thread), tests and baselines (the gallery page of each drawing at its end frame, 360 and 1280, light and dark). Order: after the opening sequence (5-1), by the builder of `icon`. No build before the founder has chosen between the drawn hero and the always-moving one.

## Decisions (defaults)

| # | Question | Default | Other option |
|---|---|---|---|
| D1 | A block of its own or a variant of `icon` | A block: its props, sizing and lifecycle differ | A variant of `icon` |
| D2 | One source for both steps | Yes: generated twice (inline with tokens, standalone with fixed neutral colours) | Two hand-written sets |
| D3 | Colour | Roles over page tokens | Raw colours in the file |
| D4 | Movement | Five named moves in beats whose length is the block's `pace` | Free CSS keyframes in the source |
| D5 | Start | Two values: `load` plays once and rests (first screen); `view` follows the scroll where supported, else the end frame | One value, always at once |
| D6 | Who adds a drawing | A pull request to `design/drawings/` | An owner upload (the vector asset kind, later) |
