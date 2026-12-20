//! The rules a composition must meet before anything stores or renders it.

use std::collections::BTreeSet;

use crate::{Composition, Content, FORMAT, Kind, Placement, Time, TrackKind};

/// Hard limits. They bound what a visitor-sized request or a model can make
/// the renderer do.
pub mod limits {
    use crate::Time;

    pub const TRACKS: usize = 64;
    pub const ITEMS: usize = 10_000;
    pub const PAGES: u32 = 100;
    pub const CANVAS_SIDE: u32 = 8192;
    pub const ID_LEN: usize = 64;
    pub const TEXT_LEN: usize = 10_000;
    pub const SLOTS: usize = 64;
    pub const PROPS: usize = 64;
    /// Ops in one change.
    pub const OPS: usize = 500;
    /// Six hours; also keeps every tick value exact in JavaScript.
    pub const DURATION: Time = Time::from_secs(6 * 3600);
}

/// One broken rule: a stable code, where it is, and plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub code: &'static str,
    /// A path into the document, such as `tracks[1].items[0]`.
    pub at: String,
    pub message: String,
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}: {}", self.code, self.at, self.message)
    }
}

fn id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= limits::ID_LEN
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Composition {
    /// Checks every rule and returns all the broken ones, not only the first.
    pub fn validate(&self) -> Result<(), Vec<Issue>> {
        let mut out = Vec::new();
        let mut push = |code: &'static str, at: String, message: String| {
            out.push(Issue { code, at, message });
        };

        if self.format != FORMAT {
            push(
                "studio.format.unknown",
                "format".into(),
                format!(
                    "format {} is not supported; this build reads {FORMAT}",
                    self.format
                ),
            );
        }

        let has_visual = self.tracks.iter().any(|t| t.kind == TrackKind::Visual);
        match self.canvas {
            Some(c) => {
                let side = 1..=limits::CANVAS_SIDE;
                if !side.contains(&c.width) || !side.contains(&c.height) {
                    push(
                        "studio.canvas.size",
                        "canvas".into(),
                        format!("each side must be 1 to {} pixels", limits::CANVAS_SIDE),
                    );
                }
            }
            None if has_visual => push(
                "studio.canvas.missing",
                "canvas".into(),
                "a composition with a visual track needs a canvas".into(),
            ),
            None => {}
        }

        let frame = match (self.kind, self.frame_rate) {
            (Kind::Paged, Some(_)) => {
                push(
                    "studio.frame_rate.unexpected",
                    "frame_rate".into(),
                    "a paged composition has no frame rate".into(),
                );
                None
            }
            (Kind::Timed, Some(rate)) => {
                let ticks = rate.frame_ticks();
                if ticks.is_none() {
                    push(
                        "studio.frame_rate.unsupported",
                        "frame_rate".into(),
                        "the rate must be above 0, at most 240 fps, and divide the tick base"
                            .into(),
                    );
                }
                ticks
            }
            (Kind::Timed, None) if has_visual => {
                push(
                    "studio.frame_rate.missing",
                    "frame_rate".into(),
                    "a timed composition with a visual track needs a frame rate".into(),
                );
                None
            }
            _ => None,
        };

        if self.tracks.len() > limits::TRACKS {
            push(
                "studio.tracks.too_many",
                "tracks".into(),
                format!("at most {} tracks", limits::TRACKS),
            );
        }
        if self.items().count() > limits::ITEMS {
            push(
                "studio.items.too_many",
                "tracks".into(),
                format!("at most {} items in one composition", limits::ITEMS),
            );
        }

        let mut ids = BTreeSet::new();
        for (ti, track) in self.tracks.iter().enumerate() {
            let t_at = format!("tracks[{ti}]");
            if !id_ok(&track.id) {
                push("studio.id.invalid", format!("{t_at}.id"), id_rule());
            } else if !ids.insert(track.id.as_str()) {
                push("studio.id.duplicate", format!("{t_at}.id"), dup(&track.id));
            }
            if self.kind == Kind::Paged && track.kind == TrackKind::Audio {
                push(
                    "studio.track.audio_in_paged",
                    t_at.clone(),
                    "a paged composition has no audio tracks".into(),
                );
            }

            let mut spans: Vec<(i64, i64, usize)> = Vec::new();
            let mut pages = BTreeSet::new();
            for (ii, item) in track.items.iter().enumerate() {
                let at = format!("{t_at}.items[{ii}]");
                if !id_ok(&item.id) {
                    push("studio.id.invalid", format!("{at}.id"), id_rule());
                } else if !ids.insert(item.id.as_str()) {
                    push("studio.id.duplicate", format!("{at}.id"), dup(&item.id));
                }
                if item.props.len() > limits::PROPS {
                    push(
                        "studio.props.too_many",
                        format!("{at}.props"),
                        format!("at most {} props", limits::PROPS),
                    );
                }

                match (self.kind, item.at) {
                    (Kind::Paged, Placement::Page { page }) => {
                        if page >= limits::PAGES {
                            push(
                                "studio.page.out_of_range",
                                format!("{at}.at"),
                                format!("pages run from 0 to {}", limits::PAGES - 1),
                            );
                        } else if !pages.insert(page) {
                            push(
                                "studio.page.overlap",
                                format!("{at}.at"),
                                format!("page {page} already holds an item on this track"),
                            );
                        }
                    }
                    (Kind::Timed, Placement::Span { start, duration }) => {
                        let end = start.0.checked_add(duration.0);
                        if start.0 < 0 || duration.0 <= 0 {
                            push(
                                "studio.span.invalid",
                                format!("{at}.at"),
                                "start must be 0 or later and duration above 0".into(),
                            );
                        } else if end.is_none_or(|e| e > limits::DURATION.0) {
                            push(
                                "studio.span.too_long",
                                format!("{at}.at"),
                                "a composition is at most six hours".into(),
                            );
                        } else {
                            if track.kind == TrackKind::Visual
                                && frame.is_some_and(|f| start.0 % f != 0 || duration.0 % f != 0)
                            {
                                push(
                                    "studio.span.off_grid",
                                    format!("{at}.at"),
                                    "on a visual track, start and duration are whole frames".into(),
                                );
                            }
                            spans.push((start.0, end.unwrap_or(i64::MAX), ii));
                        }
                    }
                    (Kind::Paged, Placement::Span { .. }) => push(
                        "studio.placement.mismatch",
                        format!("{at}.at"),
                        "a paged composition places items by page".into(),
                    ),
                    (Kind::Timed, Placement::Page { .. }) => push(
                        "studio.placement.mismatch",
                        format!("{at}.at"),
                        "a timed composition places items by start and duration".into(),
                    ),
                }

                match &item.content {
                    Content::Media { asset, trim_start } => {
                        if !id_ok(asset) {
                            push(
                                "studio.asset.invalid",
                                format!("{at}.content.asset"),
                                id_rule(),
                            );
                        }
                        if trim_start.is_some_and(|t| t < Time::ZERO) {
                            push(
                                "studio.trim.negative",
                                format!("{at}.content.trim_start"),
                                "trim_start must be 0 or later".into(),
                            );
                        }
                    }
                    Content::Text { text } => {
                        visual_only(track.kind, &at, &mut push);
                        if text.chars().count() > limits::TEXT_LEN {
                            push(
                                "studio.text.too_long",
                                format!("{at}.content.text"),
                                format!("at most {} characters", limits::TEXT_LEN),
                            );
                        }
                    }
                    Content::Template { template, slots } => {
                        visual_only(track.kind, &at, &mut push);
                        if template.is_empty() || template.len() > limits::ID_LEN * 2 {
                            push(
                                "studio.template.invalid",
                                format!("{at}.content.template"),
                                "a template id is 1 to 128 bytes".into(),
                            );
                        }
                        if slots.len() > limits::SLOTS {
                            push(
                                "studio.slots.too_many",
                                format!("{at}.content.slots"),
                                format!("at most {} slots", limits::SLOTS),
                            );
                        }
                        if slots.values().any(|v| v.chars().count() > limits::TEXT_LEN) {
                            push(
                                "studio.text.too_long",
                                format!("{at}.content.slots"),
                                format!("a slot holds at most {} characters", limits::TEXT_LEN),
                            );
                        }
                    }
                }
            }

            // Items on one track never overlap in time; touching ends are fine.
            spans.sort_unstable();
            for pair in spans.windows(2) {
                if pair[1].0 < pair[0].1 {
                    push(
                        "studio.span.overlap",
                        format!("{t_at}.items[{}]", pair[1].2),
                        format!("overlaps items[{}] on the same track", pair[0].2),
                    );
                }
            }
        }

        if out.is_empty() { Ok(()) } else { Err(out) }
    }
}

fn visual_only(kind: TrackKind, at: &str, push: &mut impl FnMut(&'static str, String, String)) {
    if kind == TrackKind::Audio {
        push(
            "studio.content.not_audio",
            format!("{at}.content"),
            "an audio track holds media only".into(),
        );
    }
}

fn id_rule() -> String {
    format!(
        "an id is 1 to {} ASCII letters, digits, '-' or '_'",
        limits::ID_LEN
    )
}

fn dup(id: &str) -> String {
    format!("id {id:?} is used more than once in this composition")
}
