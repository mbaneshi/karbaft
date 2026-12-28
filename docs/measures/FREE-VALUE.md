# The free value's type: what to build on (2026-12-28)

`karb_core::theme::free`. A style key that opens becomes `StepOr<ItsStep>`, inside `Responsive<…>` when it changes by
screen. Reading tests: `crates/core/tests/free_value.rs`.

**Not there yet.** No style key takes it. Until one does, the page reader drops such a value and keeps the block
(`node::read_style`). Whoever adds the first key adds with it: the gate in `stored_shapes.rs` (this release reads, a
later one writes), the CSS in Rust, the key's own floor and ceiling (the type only refuses the absurd), and its
measure. A JSON schema for the editor and the assistant is not written either.

## Choices made, for F to confirm (cheap now, nothing writes it)
1. **Colour precision:** `l`, `c`, `a` thousandths, `h` tenths. Hundredths change 97% of hex colours (by up to 43
   levels of 255). Thousandths still move 4% by more than one level (up to 7). `l`, `c` in ten-thousandths with `h`
   in hundredths would keep every hex within one level, if an owner's exact colour must survive.
2. **A colour has two spellings that mean one thing:** bare `{"l":…}` / `{"role":…}`, and `{"light":…}` with no
   `dark`. Point 5 writes the second; the dispatch list names the first. One should go.
3. **Not said in point 5, so chosen:** all of `l c h a` required; `angle` is `{"deg":n}`, required when linear, refused
   when radial; a stop is `{"color":…,"at":0..100}`, in order; roles are `surface.page|raised|sunken|inverse`,
   `text.default|muted|brand`, `accent.default`.
4. **Nothing makes the missing `dark` yet.** So a colour without one cannot be measured in dark mode.
