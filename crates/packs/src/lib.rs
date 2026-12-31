//! Packs and samples: what `karb pack` and `karb home` do to a site. The
//! `karb` binary keeps the commands and opens the site; this holds the work.
//! It never depends on the server.

pub mod opening;
pub mod sample_text;
