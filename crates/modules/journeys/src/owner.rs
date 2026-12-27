//! What journeys lack before their pages open: the licences they are made
//! of, asked of the licences module (journeys read its rows).

use karb_core::sdk::{Db, OwnerWork, anyhow, async_trait};

pub(crate) struct Journeys {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Journeys {
    async fn first_missing(&self) -> anyhow::Result<Option<Option<&'static str>>> {
        let mut read = self.db.read().await?;
        let loaded = karb_module_licenses::owner::loaded(read.conn()).await?;
        Ok((!loaded).then_some(None))
    }
}
