//! What the licences module lacks before its pages open: licences of its own,
//! not only a demo's samples. No panel screen loads them: the operator does.

use karb_core::sdk::{Db, Missing, Read, Readiness, anyhow, async_trait, sqlx};

/// Whether there is any licence, and any real one: a demo's made-up licences
/// have ids starting `nemooneh-`.
async fn held(read: &mut Read) -> anyhow::Result<(bool, bool)> {
    Ok(sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM licenses_license),
                EXISTS(SELECT 1 FROM licenses_license WHERE id NOT LIKE 'nemooneh-%')",
    )
    .fetch_one(read.conn())
    .await?)
}

pub(crate) struct Licences {
    pub(crate) db: Db,
}

#[async_trait]
impl Readiness for Licences {
    async fn missing(&self) -> anyhow::Result<Missing> {
        let mut read = self.db.read().await?;
        let (_, real) = held(&mut read).await?;
        Ok(if real {
            Missing::Nothing
        } else {
            Missing::NotOnPanel("licenses.not_loaded")
        })
    }

    async fn only_samples(&self) -> anyhow::Result<bool> {
        let mut read = self.db.read().await?;
        let (any, real) = held(&mut read).await?;
        Ok(any && !real)
    }
}

/// What a sale is refused with while the licences are not loaded.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[(
            "licenses.not_loaded",
            "فهرست مجوزها هنوز روی این سایت بارگذاری نشده و از پنل وارد نمی‌شود؛ تا مدیر فنی آن را بارگذاری نکند، فعال‌سازی ممکن نیست.",
        )],
    ),
    (
        "en",
        &[(
            "licenses.not_loaded",
            "The licence list has not been loaded on this site yet and cannot be entered from the panel; until the technical administrator loads it, it cannot be switched on.",
        )],
    ),
    (
        "pt",
        &[(
            "licenses.not_loaded",
            "A lista de licenças ainda não foi carregada neste site e não pode ser introduzida a partir do painel; enquanto o administrador técnico não a carregar, não é possível ativá-la.",
        )],
    ),
];
