//! The client loop, slice 1, across its two halves: the file the finder
//! writes (`tools/lead-scout`, `bun run prospects`; the finder's own test
//! pins this same fixture) goes through `karb data import --command
//! crm.import`, and the site ends with deals, audits and first messages that
//! wait for a person. Nothing is queued to be sent, and a second run of the
//! same file changes nothing.

use assert_cmd::Command;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::build_app;
use serde_json::json;
use std::path::{Path, PathBuf};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/client-loop/prospects.jsonl"
);

fn write_config(dir: &Path) -> PathBuf {
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.join("data")
        ),
    )
    .unwrap();
    path
}

fn karb() -> Command {
    Command::cargo_bin("karb").unwrap()
}

/// The finder's file as if it had looked yesterday: the site believes a look
/// for 30 days only, and the file's own dates stand still.
fn fresh_file(cfg: &Path) -> PathBuf {
    let text = std::fs::read_to_string(FIXTURE).unwrap();
    let mut out = text.clone();
    for (day, ago) in [("2026-12-21T", 1), ("2026-12-20T", 2)] {
        assert!(text.contains(day), "the fixture's dates changed: {day}");
        let now = chrono::Utc::now() - chrono::Duration::days(ago);
        out = out.replace(day, &now.format("%Y-%m-%dT").to_string());
    }
    let path = cfg.with_file_name("prospects.jsonl");
    // Written once: the second run reads the very same file.
    if !path.exists() {
        std::fs::write(&path, out).unwrap();
    }
    path
}

fn import(cfg: &Path) -> String {
    let out = karb()
        .args(["data", "import", "--config"])
        .arg(cfg)
        .args(["--command", "crm.import", "--input"])
        .arg(fresh_file(cfg))
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

async fn counts(cfg: &Path) -> (i64, i64, i64, i64, i64) {
    let (_app, state) = build_app(Config::load(cfg).unwrap()).await.unwrap();
    let n = |sql: &'static str| {
        let pool = state.pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let out = (
        n("SELECT count(*) FROM crm_crm_business").await,
        n("SELECT count(*) FROM crm_crm_opportunity").await,
        n("SELECT count(*) FROM crm_crm_site_audit").await,
        n("SELECT count(*) FROM crm_crm_outreach_draft WHERE json_extract(data, '$.state') = 'draft'")
            .await,
        n("SELECT count(*) FROM outbox").await,
    );
    release(state).await;
    out
}

/// Lets go of the database, so the next console command can write to it.
async fn release(state: karb_server::app::AppState) {
    state.pool.close().await;
    state.read_pool.close().await;
}

#[tokio::test]
async fn the_finders_file_becomes_deals_and_waiting_drafts_and_sends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    {
        // The owner approves the first message's wording once.
        let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
        let owner = Actor {
            sub: "u-owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        };
        state
            .commands
            .run(
                &Ctx::system(owner),
                "crm_growth_asset.create",
                json!({"data": {"kind": "message", "title": "پیام اول", "tag": "first-contact",
                       "status": "approved", "body": "سلام {business}، {finding}."}}),
            )
            .await
            .unwrap();
        release(state).await;
    }

    let stdout = import(&cfg);
    assert!(stdout.contains("imported 1 batches"), "{stdout}");
    // Three found: one with a weak site, one with no site, one whose site
    // does everything. Each is a deal; two have something to say.
    assert_eq!(counts(&cfg).await, (3, 3, 3, 2, 0));

    // The next scheduled run reads the same businesses again.
    import(&cfg);
    assert_eq!(counts(&cfg).await, (3, 3, 3, 2, 0));
}
