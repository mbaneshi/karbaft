//! What waits for the owner here: open tasks due today, and late ones.

use karb_core::sdk::{Db, WaitingCount, WaitingCounts, anyhow, async_trait, sqlx};

pub(crate) struct Tasks {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for Tasks {
    fn rights(&self) -> &[&'static str] {
        &["work_task:read"]
    }

    async fn counts(&self, day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let (count, late): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE json_extract(data, '$.due') = ?1),
                    COUNT(*) FILTER (WHERE json_extract(data, '$.due') < ?1)
             FROM work_work_task WHERE json_extract(data, '$.state') = 'open'",
        )
        .bind(day)
        .fetch_one(read.conn())
        .await?;
        Ok(vec![WaitingCount {
            count,
            late,
            oldest: None,
            noun: "work.owner.today",
            short: "work.owner.tasks",
            late_word: "work.owner.late",
            optional: true,
            href: "admin/e/work_task",
            read: "work_task:read",
        }])
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[
            ("work.owner.today", "کار امروز"),
            ("work.owner.tasks", "کار"),
            ("work.owner.late", "عقب‌افتاده"),
        ],
    ),
    (
        "en",
        &[
            ("work.owner.today", "tasks today"),
            ("work.owner.tasks", "tasks"),
            ("work.owner.late", "late"),
        ],
    ),
    (
        "pt",
        &[
            ("work.owner.today", "tarefas de hoje"),
            ("work.owner.tasks", "tarefas"),
            ("work.owner.late", "em atraso"),
        ],
    ),
];
