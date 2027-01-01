//! Studio: a composition as typed data.
//!
//! One document describes a carousel, a poster, a short video or an audio
//! clip: tracks hold items, and each item is placed either on a page or on
//! the time line. People and the agent will edit it through the same
//! changes, and a renderer turns it into files. This crate is the document
//! and its edits (issue #617): types, validation, a JSON Schema and [`Op`],
//! a change applied as a whole.
//!
//! On top of that sits the first medium end to end, a carousel: the karb
//! module ([`Studio`], record `studio_composition`, command
//! `studio_composition.change`), the presentation values a page is drawn
//! from ([`present`]), and the renderer port ([`PageRenderer`]) with its
//! in-process adapter ([`TakumiRenderer`], cargo feature `takumi`).
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it).

#[cfg(feature = "takumi")]
mod addresses;
mod brand;
mod edit;
#[cfg(feature = "takumi")]
mod export;
mod logo;
mod module;
pub mod present;
#[cfg(feature = "takumi")]
mod queue;
mod render;
mod starter;
#[cfg(feature = "takumi")]
mod takumi;
pub mod template;
mod time;
mod validate;

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use brand::{Brand, Face, Ground, Plate, SiteLook};
pub use edit::{EditError, Op};
#[cfg(feature = "takumi")]
pub use export::{ExportError, Kept, Shelf, export};
pub use logo::{LOGO_BYTES, small_logo};
pub use module::{Change, ChangeInput, StoredComposition, Studio, TYPE, starter_carousel};
#[cfg(feature = "takumi")]
pub use queue::{DRAW_TIME, DRAW_WAIT, DrawError, DrawQueue, draw};
pub use render::{PageRenderer, RENDER_REVISION, RenderError, render_all};
pub use starter::{TRADES, starter_for, starter_tip, trade_of_pack};
#[cfg(feature = "takumi")]
pub use takumi::TakumiRenderer;
pub use time::{FrameRate, TICKS_PER_SECOND, Time};
pub use validate::{Issue, limits};

/// The document format this crate reads and writes.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Composition {
    /// Format version; always [`FORMAT`] for now.
    pub format: u32,
    pub kind: Kind,
    /// Pixel size of the picture. Required when there is a visual track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Canvas>,
    /// Required for a timed composition with a visual track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_rate: Option<FrameRate>,
    /// Layers, bottom first. The order of items inside a track carries no
    /// meaning.
    pub tracks: Vec<Track>,
}

/// How items are placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Still pages: a poster is one page, a carousel is several.
    Paged,
    /// A time line: video, motion graphics, audio.
    Timed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub id: String,
    pub kind: TrackKind,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    Visual,
    Audio,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub at: Placement,
    pub content: Content,
    /// Free-form presentation values (position, style). Their meaning belongs
    /// to the renderer and the template, not to this document.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub props: BTreeMap<String, serde_json::Value>,
}

/// Where an item sits: on a page, or on the time line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Placement {
    Page { page: u32 },
    Span { start: Time, duration: Time },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Content {
    /// A stored file (image, video, audio), named by its storage object id.
    Media {
        asset: String,
        /// Where playback starts inside the file.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trim_start: Option<Time>,
    },
    Text {
        text: String,
    },
    /// A versioned template shipped as data, filled by named text slots.
    Template {
        template: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        slots: BTreeMap<String, String>,
    },
}

impl Composition {
    /// A JSON Schema of the document, for forms, tools and the agent.
    pub fn schema() -> serde_json::Value {
        serde_json::to_value(schemars::schema_for!(Composition)).expect("schema serialises")
    }

    /// Every item with the track it sits on.
    pub fn items(&self) -> impl Iterator<Item = (&Track, &Item)> {
        self.tracks
            .iter()
            .flat_map(|t| t.items.iter().map(move |i| (t, i)))
    }

    /// The end of the last timed item; zero for a paged composition.
    pub fn duration(&self) -> Time {
        self.items()
            .filter_map(|(_, i)| match i.at {
                Placement::Span { start, duration } => start.0.checked_add(duration.0).map(Time),
                Placement::Page { .. } => None,
            })
            .max()
            .unwrap_or(Time::ZERO)
    }

    /// Pages used, counting from page 0; zero for a timed composition.
    pub fn page_count(&self) -> u32 {
        self.items()
            .filter_map(|(_, i)| match i.at {
                Placement::Page { page } => Some(page.saturating_add(1)),
                Placement::Span { .. } => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Frames a renderer must draw, when the composition has a frame rate and
    /// its duration sits on the frame grid.
    pub fn frame_count(&self) -> Option<i64> {
        self.frame_rate?.frame_of(self.duration())
    }
}
