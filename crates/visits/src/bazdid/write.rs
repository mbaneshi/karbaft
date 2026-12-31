//! How a write of the numbers begins and ends: in the site's one write queue,
//! which the server hands in, so nothing here names it.

use sqlx::{SqliteConnection, SqlitePool};
use std::pin::Pin;

/// A write that has begun. Dropped without a commit it is rolled back.
#[async_trait::async_trait]
pub trait Write: Send {
    fn conn(&mut self) -> &mut SqliteConnection;
    async fn commit(self: Box<Self>) -> Result<(), sqlx::Error>;
}

pub type Begun<'a> = dyn Future<Output = Result<Box<dyn Write>, sqlx::Error>> + Send + 'a;

/// Takes the turn and begins.
pub type Begins = for<'a> fn(&'a SqlitePool) -> Pin<Box<Begun<'a>>>;

/// For tests that write nothing.
#[cfg(test)]
pub(crate) fn never(_: &SqlitePool) -> Pin<Box<Begun<'_>>> {
    unreachable!("this test writes nothing")
}
