//! The named reads a dashboard page may show (`NamedRead::screen`); nothing
//! names this file, so `named_read` lies in no circle.

use crate::command::CommandError;
use crate::module::ModuleRegistry;
use crate::module_db::Read;
use crate::view::{ReadDecl, Shape, register_read};
use anyhow::Context;
use serde_json::Value;

impl ModuleRegistry {
    /// Lists them among the reads a screen document may name.
    pub fn list_screen_reads(&self) -> anyhow::Result<()> {
        for (owner, r) in self.inner.reads.all.values() {
            let Some((label, permission)) = r.screen else {
                continue;
            };
            let mut fields = Vec::new();
            for (key, rows, gives) in &r.parts {
                fields.extend(if *rows { vec![*key] } else { gives.to_vec() });
            }
            let decl = ReadDecl {
                name: r.name,
                label,
                shape: Shape::Scalar,
                filters: r.narrow,
                fields: fields.leak(),
                route: "GET /v1/reads/{name}",
                permission,
            };
            register_read(owner, decl)?;
        }
        Ok(())
    }

    /// What a screen gets. The caller has asked the person's right.
    pub async fn load_screen_read(
        &self,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        let found = self.inner.reads.all.get(name);
        let (owner, r) = found
            .filter(|(_, r)| r.screen.is_some())
            .ok_or_else(|| CommandError::NotFound(name.to_owned()))?;
        let mut read = Read::begin(pool).await?;
        read.hand.0 = self.inner.reads.own(owner);
        let answer = r.load.expect("checked at the start")(&mut read, narrow).await?;
        Ok(r.given(&answer).context(r.name)?)
    }
}
