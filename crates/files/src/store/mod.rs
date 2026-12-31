//! All SQL of the files service, one file for each of its four tables, every
//! text fixed. The tables are the kernel's old ones (migration 0018) and keep
//! their shape; a shared program may write its own old tables from one folder,
//! counted (`debt_guard`). Each write says why it stands here.
//!
//! Six writes stand in one transaction with their event (a file ready or
//! deleted with its links, a link made or closed, a limit set). Ten have none:
//! the steps before a file is ready, a picture's sizes, the count of downloads
//! and the sweep of old marks. `docs/architecture/files-writes.md` lists all.

pub mod object;
pub mod quota;
pub mod share;
pub mod variant;
