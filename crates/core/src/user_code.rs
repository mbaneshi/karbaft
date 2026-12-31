//! Ending a dashboard user's codes, for [`crate::auth`] and
//! [`crate::phone_signin`].

use sqlx::SqliteConnection;

/// Ends every live code of `user_id`, for signing in and for verifying, on
/// the caller's transaction.
pub(crate) async fn drop_codes(tx: &mut SqliteConnection, user_id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM user_code WHERE user_id = ?")
        .bind(user_id)
        .execute(tx)
        .await?;
    Ok(())
}
