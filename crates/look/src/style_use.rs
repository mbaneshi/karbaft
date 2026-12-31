//! Which style keys a page uses, between the walk that reads the page and the
//! writing of their CSS. Names only; never stored.
//! `R` is the free space around a drifting block, which the server reckons.

/// One use of a style key on a page: where it sits and the step it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleUse<'a, R> {
    Section {
        key: &'static str,
        step: &'static str,
    },
    Block {
        id: &'a str,
        key: &'static str,
        step: &'static str,
    },
    /// A block inside a container (stage 5b): `.l>.block[id="<id>"]`, so it
    /// wins over the shared `.l>.block` reset.
    Nested {
        id: &'a str,
        key: &'static str,
        step: &'static str,
    },
    /// A block's place (kind `place`) at a screen: `decl` holds the
    /// declarations. Written for the block's id under both of its possible
    /// parents, so the one rule serves a block in a section and one in a container.
    Place {
        id: &'a str,
        screen: &'static str,
        decl: &'static str,
    },
    /// A container's `sequence`: one set of rules per step and form, `open`
    /// for a container in the page's first section.
    Sequence { step: &'static str, open: bool },
    /// The free space a drifting block has above and below it.
    Drift {
        id: &'a str,
        nested: bool,
        up: R,
        down: R,
    },
    /// An entering block of a sequence in the page's first section: the same
    /// entrance on the clock, which every browser can run.
    Opening { id: &'a str, step: &'static str },
    /// A container with a connector: which way its rail runs from a screen
    /// on ("" for the base): across when the blocks are side by side.
    Rail { screen: &'static str, across: bool },
    /// A `line` connector on a sequencing container: it is drawn.
    DrawnRail { open: bool },
    /// A container's layout key at a screen ("" for the base): one rule
    /// shared by every node of the page that uses it.
    Layout {
        type_: &'static str,
        key: &'static str,
        screen: &'static str,
        step: &'static str,
    },
    /// The base rule of a primitive the page uses (`backdrop`: a box's
    /// background image), once.
    Primitive { type_: &'static str },
    /// A block with both `hover: glow` and a shadow: the ring is added to
    /// the shadow, not put in its place.
    Glow {
        id: &'a str,
        shadow: &'static str,
        nested: bool,
    },
    /// A compact form standing inside a container, once per page.
    CompactFormInColumn,
}
