//! Every query of the visitor numbers. The tables are the program's own; the
//! kernel only deletes old sessions (`retention`).

pub(crate) mod reports;
pub(crate) mod views;
pub(crate) mod visits;
