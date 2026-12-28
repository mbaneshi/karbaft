# The free value's type: what to build on (2026-12-28)

`karb_core::theme::free`. A style key that opens becomes `StepOr<ItsStep>`, inside `Responsive<…>` when it changes by
screen. Reading tests: `crates/core/tests/free_value.rs`.

**Not there yet.** No style key takes it. Until one does, the page reader drops such a value and keeps the block
(`node::read_style`). Whoever adds the first key adds with it: the gate in `stored_shapes.rs` (this release reads, a
later one writes), the CSS in Rust, the key's own floor and ceiling (the type only refuses the absurd), and its
measure. A JSON schema for the editor and the assistant is not written either.

## The formats (F, 28 December; built)
- **Recognised by:** per screen `base` (with `tablet`, `desktop`); length `len`; angle `deg`; colour by role `role`;
  free colour `light` with `dark`; gradient `kind`. `base tablet desktop light dark` are reserved.
- **One order:** screen outside, mode inside. The reverse is refused.
- **One spelling:** `{"role":…}` bare; a free colour is `{"light":{l c h a},"dark":{l c h a}}`, both required. A bare
  `{"l":…}` is refused. Inside `light`/`dark` there is no role (that would be a second spelling), so one mode cannot
  be a role while the other is free.
- **Gradient:** `{"kind":…}` at the top; each stop's `color` is a role or `light` with `dark`. So a gradient has no
  second form for dark: same angle and places, other colours. Stops go out as hex (no CSS is written yet).
- **Precision:** `l`, `c` 1/100000 (F, after reading this page); `h` 1/100 and under 360 (360 is 0 written twice); `a` 1/1000. `angle` is `{"deg":n}`, required when linear, refused when
  radial; `at` 0..100 in order; roles are `surface.page|raised|sunken|inverse`, `text.default|muted|brand`,
  `accent.default`.

**The exact colour survives:** at these decimals none of 5.6 million sampled hex colours comes back changed (measured
once); `free_value.rs` keeps every preset colour and a sample of 140,000.

**Still to build, with the first key:** a test that a new key in a page's style turns red until it is written down as
read-only first (the look has one, `look_keys.rs`; the style has only the size counters); and the reading release (keeps the value, accepts it on save and restore, refuses
only adding or changing it).

## For sv: does the format need anything new in the site look? **No.**
Free values stand on a node's own style. A role names a colour the theme already derives. Nothing is added to
`palette`, `scales` or the theme's top level, so no tolerant reading inside colours is needed for this format.

## What a build that cannot read a free value does (run on `dev`, a value planted by hand in `space_after`)
| Action | Result |
|---|---|
| Visitor opens the page | drawn; that one key is ignored |
| Editor saves the page as stored | **refused, 422** |
| Another block is edited (`page.change`) | succeeds, and **the free value is deleted from the stored page** |
| A version holding it is restored | **refused** |

So "one unreadable key falls away alone" holds for drawing only. The **reading release** (FD-72) must do more than
draw: the style type has to hold the value (so a change keeps it), the stored-page schema has to accept it on save and
restore, and only *adding or changing* one is refused, as `stored_shapes.rs` does for `span`. No release before the
reading one may ever meet such a page.
