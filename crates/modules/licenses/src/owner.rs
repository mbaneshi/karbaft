//! What the licences module lacks before its pages open: licences of its own,
//! not only a demo's samples. No panel screen loads them: the operator does.

use karb_core::sdk::{Db, OwnerWork, Setup, SqliteConnection, anyhow, async_trait, sqlx};

/// A demo's made-up licences have ids starting `nemooneh-`; they do not count.
pub async fn loaded(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM licenses_license WHERE id NOT LIKE 'nemooneh-%')",
    )
    .fetch_one(conn)
    .await?)
}

pub(crate) struct Licences {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Licences {
    async fn first_missing(&self) -> anyhow::Result<Setup> {
        let mut read = self.db.read().await?;
        Ok(if loaded(read.conn()).await? {
            Setup::Ready
        } else {
            Setup::NotOnPanel("licenses.not_loaded")
        })
    }
}

/// What a sale is refused with while the licences are not loaded.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[(
    "licenses.not_loaded",
    &[
        (
            "fa",
            "فهرست مجوزها هنوز روی این سایت بارگذاری نشده و از پنل وارد نمی‌شود؛ تا مدیر فنی آن را بارگذاری نکند، فعال‌سازی ممکن نیست.",
        ),
        (
            "en",
            "The licence list has not been loaded on this site yet and cannot be entered from the panel; until the technical administrator loads it, it cannot be switched on.",
        ),
        (
            "pt",
            "A lista de licenças ainda não foi carregada neste site e não pode ser introduzida a partir do painel; enquanto o administrador técnico não a carregar, não é possível ativá-la.",
        ),
    ],
)];
