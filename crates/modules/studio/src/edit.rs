//! Edits: the small changes people and the agent make to a composition.
//!
//! A change is a list of ops applied as a whole. Either every op applies and
//! the result passes validation, or the caller gets an error and the
//! composition it started from is untouched.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Canvas, Composition, Content, FORMAT, FrameRate, Issue, Item, Kind, Placement, Time, Track,
    TrackKind, limits,
};

/// One change. The JSON form is `{"op": "place_item", "id": "...", ...}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    SetCanvas {
        canvas: Option<Canvas>,
    },
    SetFrameRate {
        frame_rate: Option<FrameRate>,
    },
    /// Adds an empty track at `index` (0 is the bottom layer), or on top.
    AddTrack {
        id: String,
        kind: TrackKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Removes a track and every item on it.
    RemoveTrack {
        id: String,
    },
    MoveTrack {
        id: String,
        index: usize,
    },
    AddItem {
        track: String,
        item: Item,
    },
    RemoveItem {
        id: String,
    },
    /// Moves an item: a new page or a new start and duration, and optionally
    /// another track.
    PlaceItem {
        id: String,
        at: Placement,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        track: Option<String>,
    },
    /// Cuts a timed item in two at `at`. The first part keeps the id; the
    /// second gets `new_id`, and for media it starts later inside the file.
    SplitItem {
        id: String,
        at: Time,
        new_id: String,
    },
    SetContent {
        id: String,
        content: Content,
    },
    /// Removes the keys in `remove`, then writes the keys in `set`.
    SetProps {
        id: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        set: BTreeMap<String, serde_json::Value>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        remove: Vec<String>,
    },
}

impl Op {
    /// A JSON Schema of one op, for tools and the agent.
    pub fn schema() -> serde_json::Value {
        serde_json::to_value(schemars::schema_for!(Op)).expect("schema serialises")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// The op at `index` could not be applied.
    Op {
        index: usize,
        code: &'static str,
        message: String,
    },
    /// Every op applied, but the result breaks the document's rules.
    Invalid(Vec<Issue>),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EditError::Op {
                index,
                code,
                message,
            } => write!(f, "{code} in op {index}: {message}"),
            EditError::Invalid(issues) => {
                write!(f, "the result breaks {} rule(s)", issues.len())?;
                for issue in issues {
                    write!(f, "; {issue}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for EditError {}

type Fail = (&'static str, String);

impl Composition {
    /// An empty composition of the given kind.
    pub fn new(kind: Kind) -> Composition {
        Composition {
            format: FORMAT,
            kind,
            canvas: None,
            frame_rate: None,
            tracks: Vec::new(),
        }
    }

    /// Applies `ops` in order and returns the new composition. `self` is
    /// never changed, so a refused change leaves nothing half done.
    pub fn apply(&self, ops: &[Op]) -> Result<Composition, EditError> {
        if ops.len() > limits::OPS {
            return Err(EditError::Op {
                index: limits::OPS,
                code: "studio.edit.too_many_ops",
                message: format!("at most {} ops in one change", limits::OPS),
            });
        }
        let mut next = self.clone();
        for (index, op) in ops.iter().enumerate() {
            next.apply_one(op)
                .map_err(|(code, message)| EditError::Op {
                    index,
                    code,
                    message,
                })?;
        }
        next.validate().map_err(EditError::Invalid)?;
        Ok(next)
    }

    fn track_index(&self, id: &str) -> Result<usize, Fail> {
        self.tracks.iter().position(|t| t.id == id).ok_or_else(|| {
            (
                "studio.edit.track_not_found",
                format!("no track has the id {id:?}"),
            )
        })
    }

    /// The track index and item index of an item.
    fn locate(&self, id: &str) -> Result<(usize, usize), Fail> {
        self.tracks
            .iter()
            .enumerate()
            .find_map(|(t, track)| track.items.iter().position(|i| i.id == id).map(|i| (t, i)))
            .ok_or_else(|| {
                (
                    "studio.edit.item_not_found",
                    format!("no item has the id {id:?}"),
                )
            })
    }

    fn id_free(&self, id: &str) -> Result<(), Fail> {
        let used = self
            .tracks
            .iter()
            .any(|t| t.id == id || t.items.iter().any(|i| i.id == id));
        if used {
            return Err((
                "studio.edit.id_taken",
                format!("the id {id:?} is already in use"),
            ));
        }
        Ok(())
    }

    fn apply_one(&mut self, op: &Op) -> Result<(), Fail> {
        match op {
            Op::SetCanvas { canvas } => self.canvas = *canvas,
            Op::SetFrameRate { frame_rate } => self.frame_rate = *frame_rate,
            Op::AddTrack { id, kind, index } => {
                self.id_free(id)?;
                let index = index.unwrap_or(self.tracks.len());
                if index > self.tracks.len() {
                    return Err(out_of_range(index, self.tracks.len()));
                }
                self.tracks.insert(
                    index,
                    Track {
                        id: id.clone(),
                        kind: *kind,
                        items: Vec::new(),
                    },
                );
            }
            Op::RemoveTrack { id } => {
                let t = self.track_index(id)?;
                self.tracks.remove(t);
            }
            Op::MoveTrack { id, index } => {
                let t = self.track_index(id)?;
                if *index >= self.tracks.len() {
                    return Err(out_of_range(*index, self.tracks.len() - 1));
                }
                let track = self.tracks.remove(t);
                self.tracks.insert(*index, track);
            }
            Op::AddItem { track, item } => {
                self.id_free(&item.id)?;
                let t = self.track_index(track)?;
                self.tracks[t].items.push(item.clone());
            }
            Op::RemoveItem { id } => {
                let (t, i) = self.locate(id)?;
                self.tracks[t].items.remove(i);
            }
            Op::PlaceItem { id, at, track } => {
                let (t, i) = self.locate(id)?;
                let dest = match track {
                    Some(to) => self.track_index(to)?,
                    None => t,
                };
                self.tracks[t].items[i].at = *at;
                if dest != t {
                    let item = self.tracks[t].items.remove(i);
                    self.tracks[dest].items.push(item);
                }
            }
            Op::SplitItem { id, at, new_id } => {
                let (t, i) = self.locate(id)?;
                let Placement::Span { start, duration } = self.tracks[t].items[i].at else {
                    return Err((
                        "studio.edit.not_timed",
                        "only an item on the time line can be split".into(),
                    ));
                };
                let end = start.0.checked_add(duration.0);
                if !end.is_some_and(|end| start.0 < at.0 && at.0 < end) {
                    return Err((
                        "studio.edit.split_outside",
                        "the cut must fall strictly inside the item".into(),
                    ));
                }
                let end = end.unwrap_or(at.0);
                self.id_free(new_id)?;
                let first = &mut self.tracks[t].items[i];
                first.at = Placement::Span {
                    start,
                    duration: Time(at.0 - start.0),
                };
                let mut second = first.clone();
                second.id = new_id.clone();
                second.at = Placement::Span {
                    start: *at,
                    duration: Time(end - at.0),
                };
                if let Content::Media { trim_start, .. } = &mut second.content {
                    let before = trim_start.map_or(0, |t| t.0);
                    *trim_start = Some(Time(before.saturating_add(at.0 - start.0)));
                }
                self.tracks[t].items.insert(i + 1, second);
            }
            Op::SetContent { id, content } => {
                let (t, i) = self.locate(id)?;
                self.tracks[t].items[i].content = content.clone();
            }
            Op::SetProps { id, set, remove } => {
                let (t, i) = self.locate(id)?;
                let props = &mut self.tracks[t].items[i].props;
                for key in remove {
                    props.remove(key);
                }
                for (key, value) in set {
                    props.insert(key.clone(), value.clone());
                }
            }
        }
        Ok(())
    }
}

fn out_of_range(index: usize, max: usize) -> Fail {
    (
        "studio.edit.index_out_of_range",
        format!("index {index} is past the last place, {max}"),
    )
}
