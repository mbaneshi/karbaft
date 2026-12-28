//! Which style keys a page uses, between the walk that reads the page and the
//! writing of their CSS. Names only; never stored.

/// One use of a style key on a page: where it sits and the step it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleUse<'a> {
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
    /// A compact form standing inside a container, once per page.
    CompactFormInColumn,
}
