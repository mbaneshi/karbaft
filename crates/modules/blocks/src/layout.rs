//! The six layout primitives (UI primitives stage 5b, #670): three containers
//! that hold any page block (`stack`, `grid`, `box`) and three small leaves
//! (`heading`, `button`, `divider`). A container's own style keys are named
//! steps of the site's scales; the kernel checks them and the server turns
//! them into CSS (only what a page uses).

use crate::layout_props::*;
use crate::schema_of;
use karb_core::sdk::{Accepts, BlockData, BlockDef, Layout, Slot, Variant};

fn one(tpl: &'static str, hint: &'static str, desc: &'static str) -> &'static [Variant] {
    Box::leak(Box::new([Variant {
        id: "default",
        label: "معمولی",
        hint,
        description: desc,
        template: tpl,
        deprecated: false,
    }]))
}

fn container(style: &'static [&'static str]) -> Layout {
    Layout {
        accepts: Accepts::PageBlocks,
        style,
    }
}

/// The six entries, in catalogue order, all in group `layout`.
pub(crate) fn defs() -> Vec<BlockDef> {
    let def = |type_, label, hint, icon, description, schema, variants, layout| BlockDef {
        type_,
        label,
        hint,
        icon,
        group: "layout",
        description,
        schema,
        variants,
        slot: Slot::Page,
        version: 1,
        data: BlockData::NONE,
        layout,
    };
    vec![
        def(
            "stack",
            "پشته",
            "بلوک‌ها زیر هم یا کنار هم.",
            "list-checks",
            "A container: its blocks one under another (direction column) or side by side, wrapping (direction row). Style: direction, gap, align, justify; direction, align and justify may change by screen ({base, tablet, desktop}).",
            schema_of::<NoProps>(),
            one(
                "blocks/stack.html",
                "بلوک‌ها پشت سر هم.",
                "Blocks in a row or a column.",
            ),
            container(&["direction", "gap", "align", "justify"]),
        ),
        def(
            "grid",
            "شبکه",
            "بلوک‌ها در چند ستون.",
            "columns",
            "A container: its blocks in equal columns (columns 1 to 6, may change by screen), or in two unequal columns from the tablet screen up (tracks start_wide or end_wide; not with columns). One column on phones unless columns says otherwise.",
            schema_of::<NoProps>(),
            one(
                "blocks/grid.html",
                "بلوک‌ها در ستون‌ها.",
                "Blocks in columns.",
            ),
            container(&["columns", "tracks", "gap", "align"]),
        ),
        def(
            "box",
            "کادر",
            "یک کادر با زمینه، فاصله و گوشهٔ گرد.",
            "squares",
            "A container drawn as a panel: a surface colour, inner room (pad, may change by screen), rounded corners, a least height (half, tall or the whole screen) and an optional decorative backdrop image from this site, which needs surface inverse and a scrim so its text stays readable.",
            schema_of::<BoxProps>(),
            one("blocks/box.html", "یک کادر.", "A panel holding blocks."),
            container(&[
                "surface", "pad", "radius", "height", "scrim", "gap", "align",
            ]),
        ),
        def(
            "heading",
            "تیتر",
            "یک تیتر کوتاه، برای آغاز یک بخش.",
            "article",
            "One heading line, level 1 to 4 (1 is the page's main heading, use it once when the page has no hero).",
            schema_of::<HeadingProps>(),
            one("blocks/heading.html", "یک تیتر.", "A heading."),
            Layout::LEAF,
        ),
        def(
            "button",
            "دکمه",
            "یک دکمه با یک پیوند.",
            "arrow-forward",
            "One button that links somewhere: a label, a link and its kind (primary or quiet).",
            schema_of::<ButtonProps>(),
            one(
                "blocks/button.html",
                "یک دکمه.",
                "A link drawn as a button.",
            ),
            Layout::LEAF,
        ),
        def(
            "divider",
            "خط جداکننده",
            "یک خط نازک میان دو تکه.",
            "menu",
            "A thin line that separates what comes before it from what comes after.",
            schema_of::<NoProps>(),
            one("blocks/divider.html", "یک خط.", "A thin rule."),
            Layout::LEAF,
        ),
    ]
}
