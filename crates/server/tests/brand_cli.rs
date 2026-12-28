//! What a command writes into a site's database uses that site's brand: a
//! partner's site and a neutral one never get our name stored. Runs the
//! program itself, so the order it starts things in is what is tested.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

#[path = "common/packs_here.rs"]
mod packs_here;

use sqlx::{Row, sqlite::SqliteConnectOptions};
use std::path::Path;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Every text stored in any table that names us.
async fn ours_in(data: &Path) -> Vec<String> {
    let pool =
        sqlx::SqlitePool::connect_with(SqliteConnectOptions::new().filename(data.join("karb.db")))
            .await
            .unwrap();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
         AND name NOT LIKE '_sqlx%'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let mut found = vec![];
    for table in tables {
        let columns: Vec<String> = sqlx::query(sqlx::AssertSqlSafe(format!(
            "PRAGMA table_info(\"{table}\")"
        )))
        .fetch_all(&pool)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get::<String, _>("name"))
        .collect();
        for column in columns {
            let sql = format!(
                "SELECT CAST(\"{column}\" AS TEXT) FROM \"{table}\" WHERE
                 lower(CAST(\"{column}\" AS TEXT)) LIKE '%karbaft%'
                 OR CAST(\"{column}\" AS TEXT) LIKE '%کاربافت%'
                 OR lower(CAST(\"{column}\" AS TEXT)) LIKE '%mbaneshi%' LIMIT 2"
            );
            let hits: Vec<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .fetch_all(&pool)
                .await
                .unwrap_or_default();
            found.extend(
                hits.into_iter()
                    .flatten()
                    .map(|t| format!("{table}.{column}: {t:.200}")),
            );
        }
    }
    found
}

async fn apply_packs(lane: &str, brand: Option<&str>) {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    if let Some(toml) = brand {
        std::fs::create_dir(data.join("brand")).unwrap();
        std::fs::write(data.join("brand/brand.toml"), toml).unwrap();
    }
    let config = root.path().join("site.toml");
    std::fs::write(
        &config,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\nlane = \"{lane}\"\n",
            data.to_str().unwrap()
        ),
    )
    .unwrap();
    // Copied out of the repository, so no stored path holds our name.
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (i, pack) in ["packs/showcase", "sites/first-contact", "professional"]
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.contains('/') || packs_here::for_this_build(&repository.join(p)))
    {
        let at = if pack.contains('/') {
            let at = root.path().join(format!("pack{i}"));
            copy(&repository.join(pack), &at);
            at.to_string_lossy().into_owned()
        } else {
            (*pack).to_owned()
        };
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_karb"))
            .args(["pack", "apply", "--demo", "--config"])
            .arg(&config)
            .args(["--pack", &at])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{pack}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let found = ours_in(&data).await;
    assert!(found.is_empty(), "{lane}: {}", found.join("\n"));
}

#[tokio::test]
async fn a_partners_database_never_holds_our_name() {
    apply_packs("iran", Some("name = \"Encadeiateia\"\n")).await;
}

#[tokio::test]
async fn a_neutral_database_never_holds_our_name() {
    apply_packs("foreign", None).await;
}
