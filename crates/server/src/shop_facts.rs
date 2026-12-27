//! Every question the server asks of the shop module's own tables, in one
//! place (except `home_links.rs`, a named exception: a build without the shop
//! must still know which product addresses another build left unpublished).
//! The module answers (its functions in `karb_module_shop`); this file is the
//! only place the server names it for these questions.
//!
//! Two arms with the same function names: `with` calls the module, `without`
//! (a build that leaves the shop out) gives the empty answer. A caller
//! carries no `cfg` of its own for these. They are direct calls, not
//! commands, because a command is refused while its module is off and these
//! are asked then too; a hook the module declares (proposal B) would replace
//! this file. All of them only read.

use sqlx::SqlitePool;

#[cfg(feature = "shop")]
mod with {
    use super::*;

    pub async fn first_missing_step(pool: &SqlitePool) -> sqlx::Result<Option<&'static str>> {
        let mut conn = pool.acquire().await?;
        karb_module_shop::first_missing_step(&mut conn).await
    }

    pub async fn delivery_and_payment(pool: &SqlitePool) -> sqlx::Result<(bool, bool)> {
        let mut conn = pool.acquire().await?;
        karb_module_shop::delivery_and_payment(&mut conn).await
    }

    pub async fn has_own_product(pool: &SqlitePool) -> sqlx::Result<bool> {
        let mut conn = pool.acquire().await?;
        karb_module_shop::has_own_product(&mut conn).await
    }

    pub async fn new_requests(pool: &SqlitePool) -> sqlx::Result<(i64, Option<String>)> {
        let mut conn = pool.acquire().await?;
        karb_module_shop::new_requests(&mut conn).await
    }

    pub async fn sample_rows(pool: &SqlitePool) -> sqlx::Result<Vec<(&'static str, String)>> {
        let mut conn = pool.acquire().await?;
        karb_module_shop::sample_rows(&mut conn).await
    }
}

#[cfg(feature = "shop")]
pub use with::*;

/// A build without the shop: nothing to fill in, no delivery, no product, no
/// request.
#[cfg(not(feature = "shop"))]
mod without {
    use super::*;

    pub async fn first_missing_step(_: &SqlitePool) -> sqlx::Result<Option<&'static str>> {
        Ok(None)
    }

    pub async fn delivery_and_payment(_: &SqlitePool) -> sqlx::Result<(bool, bool)> {
        Ok((false, false))
    }

    pub async fn has_own_product(_: &SqlitePool) -> sqlx::Result<bool> {
        Ok(false)
    }

    pub async fn new_requests(_: &SqlitePool) -> sqlx::Result<(i64, Option<String>)> {
        Ok((0, None))
    }

    pub async fn sample_rows(_: &SqlitePool) -> sqlx::Result<Vec<(&'static str, String)>> {
        Ok(Vec::new())
    }
}

#[cfg(not(feature = "shop"))]
pub use without::*;

/// The build that leaves the shop out answers every question with "nothing",
/// for every function above.
#[cfg(all(test, not(feature = "shop")))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_build_without_the_shop_answers_nothing_to_every_question() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        assert_eq!(first_missing_step(&pool).await.unwrap(), None);
        assert_eq!(delivery_and_payment(&pool).await.unwrap(), (false, false));
        assert!(!has_own_product(&pool).await.unwrap());
        assert_eq!(new_requests(&pool).await.unwrap(), (0, None));
        assert!(sample_rows(&pool).await.unwrap().is_empty());
    }
}
