//! The one shape of a measure a page does not meet (FD-84): a finding refuses
//! the save or only warns. Data only; whoever asks a measure decides what
//! follows, and writes the words a person reads.

use crate::free::Role;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Refuse,
    Warn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Contrast,
    PageWeight,
    GlassSurfaces,
}

/// A file an owner chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Font,
    Picture,
    Video,
}

/// The nearest thing that would pass: a value to take, or the file to make
/// smaller or remove.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Nearest {
    Veil(&'static str),
    Text(Role),
    File {
        kind: FileKind,
        name: String,
        bytes: u64,
        /// The most it may be; `None` when no size of this file alone passes.
        most: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub measure: Measure,
    pub level: Level,
    /// What was measured, in the measure's own unit: a ratio, bytes, a count.
    pub found: f64,
    /// What it had to reach (contrast) or stay under (weight, glass).
    pub limit: f64,
    /// A pointer into the record's data; empty when it is the page as a whole.
    pub at: String,
    pub nearest: Option<Nearest>,
}
