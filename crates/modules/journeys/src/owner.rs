//! What journeys lack before their pages open: the licences they are made
//! of, asked of the licences module (journeys read its rows).

use karb_core::sdk::{Db, Missing, Readiness, anyhow, async_trait};

pub(crate) struct Journeys {
    pub(crate) db: Db,
}

#[async_trait]
impl Readiness for Journeys {
    async fn missing(&self) -> anyhow::Result<Missing> {
        let mut read = self.db.read().await?;
        let loaded = karb_module_licenses::owner::loaded(read.conn()).await?;
        Ok(if loaded {
            Missing::Nothing
        } else {
            Missing::NotOnPanel("journeys.not_loaded")
        })
    }
}

/// What a sale is refused with while the licences journeys are made of are
/// not loaded.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[(
            "journeys.not_loaded",
            "فهرست مجوزها هنوز روی این سایت بارگذاری نشده و از پنل وارد نمی‌شود؛ تا مدیر فنی آن را بارگذاری نکند، فعال‌سازی ممکن نیست.",
        )],
    ),
    (
        "en",
        &[(
            "journeys.not_loaded",
            "The licence list has not been loaded on this site yet and cannot be entered from the panel; until the technical administrator loads it, it cannot be switched on.",
        )],
    ),
    (
        "pt",
        &[(
            "journeys.not_loaded",
            "A lista de licenças ainda não foi carregada neste site e não pode ser introduzida a partir do painel; enquanto o administrador técnico não a carregar, não é possível ativá-la.",
        )],
    ),
];
