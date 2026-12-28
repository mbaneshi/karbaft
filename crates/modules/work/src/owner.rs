//! What waits for the owner here: open tasks due today, and late ones.

use karb_core::sdk::{Db, Find, WaitingCount, WaitingCounts, anyhow, async_trait};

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
        let open = || Find::all().eq("state", "open");
        let today = open().eq("due", day);
        let count = read.records().count("work_task", &today).await?;
        let before = open().lt("due", day);
        let late = read.records().count("work_task", &before).await?;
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
