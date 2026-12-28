//! Restore proof: a backup put into an empty data directory gives the same
//! site, and the tests name what it does not bring back.
//!
//! The backup here is `karb backup` (`karb_core::backup::backup_into`, one
//! `VACUUM INTO` file), and the restore is the database step of
//! `deploy/karb-ctl restore`: the backup file becomes `<data_dir>/karb.db`
//! and the site starts on it. On a host, the files of the data directory
//! travel in a second archive that the backup unit writes and `karb-ctl`
//! restores; that half is shell, tested by `deploy/test-ctl.sh`. The tests
//! here on uploaded files, the engine's config and the theme override show
//! what the database alone holds.
//! The operator's checklist is `docs/runbooks/restore-proof.md`.
//!
//! Every name, mobile number and text here is made up.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use chrono::{TimeZone, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    backup,
    clock::to_db,
    config::Config,
    ctx::Ctx,
    db, eventlog,
};
use karb_server::app::{AppState, build_app};
use karb_server::maintenance;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

/// The dashboard user every site here has.
const OWNER: &str = "owner";
/// What the uploaded file holds.
const FILE_BYTES: &[u8] = b"restore-proof: the bytes of an uploaded file\n";
/// The site name the owner sets after the pack.
const CHANGED_NAME: &str = "نام تغییرکردهٔ آزمون";

// ---------------------------------------------------------------- requests

struct Resp {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: Vec<u8>,
) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp {
        status,
        headers,
        body,
    }
}

/// A JSON call as a signed-in dashboard user.
async fn api(app: &Router, method: &str, uri: &str, cookie: &str, body: Option<Value>) -> Resp {
    let mut headers = vec![("cookie", cookie)];
    let bytes = match &body {
        Some(b) => {
            headers.push(("content-type", "application/json"));
            b.to_string().into_bytes()
        }
        None => Vec::new(),
    };
    send(app, method, uri, &headers, bytes).await
}

/// A public page, as a visitor without a cookie gets it.
async fn page(app: &Router, uri: &str) -> (StatusCode, String) {
    let r = send(app, "GET", uri, &[], vec![]).await;
    (r.status, r.text())
}

/// A password made at run time: no secret is written into a test.
fn fresh_password() -> String {
    format!("pw-{:016x}", rand::random::<u64>())
}

/// Signs in with a password; the session cookie on success.
async fn sign_in(app: &Router, username: &str, password: &str) -> Result<String, StatusCode> {
    let r = send(
        app,
        "POST",
        "/v1/auth/login",
        &[("content-type", "application/json")],
        json!({"username": username, "password": password})
            .to_string()
            .into_bytes(),
    )
    .await;
    if r.status != StatusCode::NO_CONTENT {
        return Err(r.status);
    }
    Ok(r.headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned())
}

/// Creates one record through the API and returns its id.
async fn create(app: &Router, cookie: &str, type_: &str, data: Value) -> String {
    let r = api(
        app,
        "POST",
        &format!("/v1/entities/{type_}"),
        cookie,
        Some(json!({ "data": data })),
    )
    .await;
    assert!(
        r.status.is_success(),
        "create {type_}: {} {}",
        r.status,
        r.text()
    );
    r.json()["id"]
        .as_str()
        .unwrap_or_else(|| panic!("create {type_} answered no id: {}", r.text()))
        .to_owned()
}

/// The path and query of an absolute URL on this site.
fn local(url: &str) -> String {
    let u = url::Url::parse(url).unwrap();
    format!("{}?{}", u.path(), u.query().unwrap_or(""))
}

/// Downloads a stored file as its owner does: the API hands out a signed
/// URL, the URL serves the bytes. Returns the status of each step and the
/// body of the second.
async fn download(app: &Router, cookie: &str, id: &str) -> (StatusCode, Option<Resp>) {
    let link = api(
        app,
        "GET",
        &format!("/v1/storage/files/{id}/download"),
        cookie,
        None,
    )
    .await;
    let Some(url) = link.json()["url"].as_str().map(local) else {
        return (link.status, None);
    };
    (link.status, Some(send(app, "GET", &url, &[], vec![]).await))
}

/// A public site image by id: the redirect to its signed address, followed.
/// Returns the status of the last answer.
async fn media(app: &Router, id: &str) -> StatusCode {
    let r = send(app, "GET", &format!("/media/{id}?w=320"), &[], vec![]).await;
    if r.status != StatusCode::FOUND {
        return r.status;
    }
    let to = local(r.headers[header::LOCATION].to_str().unwrap());
    send(app, "GET", &to, &[], vec![]).await.status
}

// ------------------------------------------------------------ whole tables

/// A database as text: every object of `sqlite_master` with its SQL, and
/// every row of every table in rowid order (the rowid included where the
/// table has one), each value written with SQLite's `quote()`.
#[derive(Debug, PartialEq, Eq, Clone)]
struct Dump {
    /// `type name` to its `CREATE` statement.
    schema: BTreeMap<String, String>,
    /// Table to its rows.
    rows: BTreeMap<String, Vec<String>>,
}

async fn dump(pool: &SqlitePool) -> Dump {
    let objects: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT type, name, sql FROM sqlite_master ORDER BY type, name")
            .fetch_all(pool)
            .await
            .unwrap();
    let mut schema = BTreeMap::new();
    let mut rows = BTreeMap::new();
    for (kind, name, sql) in objects {
        schema.insert(format!("{kind} {name}"), sql.unwrap_or_default());
        if kind != "table" {
            continue;
        }
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
            .bind(&name)
            .fetch_all(pool)
            .await
            .unwrap();
        let quoted: Vec<String> = columns
            .iter()
            .map(|c| format!("quote(\"{}\")", c.replace('"', "\"\"")))
            .collect();
        let table = format!("\"{}\"", name.replace('"', "\"\""));
        let values = quoted.join(" || ',' || ");
        // A WITHOUT ROWID table has no rowid: it is read in primary-key
        // order, which is how SQLite stores it.
        let with_rowid =
            format!("SELECT quote(rowid) || ':' || {values} FROM {table} ORDER BY rowid");
        let without = format!("SELECT {values} FROM {table}");
        let found: Vec<String> = match sqlx::query_scalar(sqlx::AssertSqlSafe(with_rowid))
            .fetch_all(pool)
            .await
        {
            Ok(found) => found,
            Err(_) => sqlx::query_scalar(sqlx::AssertSqlSafe(without))
                .fetch_all(pool)
                .await
                .unwrap_or_else(|e| panic!("reading table {name}: {e}")),
        };
        rows.insert(name, found);
    }
    Dump { schema, rows }
}

/// Opens a database file read-only: nothing here can change a backup.
async fn open_read_only(file: &Path) -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::new().filename(file).read_only(true))
        .await
        .unwrap()
}

/// The tables whose rows differ between two dumps, each with what the
/// second has more and less than the first.
fn changed_tables(before: &Dump, after: &Dump) -> BTreeMap<String, (Vec<String>, Vec<String>)> {
    let names: BTreeSet<&String> = before.rows.keys().chain(after.rows.keys()).collect();
    let empty = Vec::new();
    let mut out = BTreeMap::new();
    for name in names {
        let b = before.rows.get(name).unwrap_or(&empty);
        let a = after.rows.get(name).unwrap_or(&empty);
        if a != b {
            let added = a.iter().filter(|r| !b.contains(r)).cloned().collect();
            let removed = b.iter().filter(|r| !a.contains(r)).cloned().collect();
            out.insert(name.clone(), (added, removed));
        }
    }
    out
}

// ------------------------------------------------------------------- files

/// Every file under `dir`, relative path to bytes.
fn read_all(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    if dir.is_dir() {
        walk(dir, dir, &mut out);
    }
    out
}

/// Copies a directory tree, replacing files of the same name.
fn copy_tree(from: &Path, to: &Path) {
    for (rel, bytes) in read_all(from) {
        let target = to.join(&rel);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, bytes).unwrap();
    }
}

/// The names directly under a data directory, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn write(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A valid engine config in `<data_dir>/engine` (as `engine_boot.rs` has it).
fn engine_config(data_dir: &Path) {
    let dir = data_dir.join("engine");
    write(&dir, "budgets.toml", "per_run_usd = 0.3\n");
    write(
        &dir,
        "routing.toml",
        "[classes.writer]\nhub = [\"avalai\"]\n",
    );
    write(
        &dir,
        "nodes.toml",
        "this_node = \"hub\"\n[roles]\nhub = [\"drafter\"]\n",
    );
    write(
        &dir,
        "policy.toml",
        "[tiers]\n\"knowledge.search\" = \"R3\"\n",
    );
    write(
        &dir,
        "agents/drafter.toml",
        "role = \"drafter\"\nmodel_class = \"writer\"\ntools = [\"knowledge.search\"]\n\
         max_turns = 20\nper_run_usd = 0.2\nnode = \"hub\"\n\
         reads_untrusted = false\nreads_sensitive = false\n",
    );
}

// ------------------------------------------------------------------ site A

/// The pack this build can apply: every pack under `packs/` needs the
/// `leads` module and `dental` needs `appointments` too, so a build without
/// them gets a site made by hand only.
fn pack_for(state: &AppState) -> Option<&'static str> {
    let has = |module: &str| {
        state
            .modules
            .list()
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == module)
    };
    match (has("leads"), has("appointments")) {
        (true, true) => Some("dental"),
        (true, false) => Some("dental-leads"),
        _ => None,
    }
}

/// The original site, with what was read from it before the backup.
struct Original {
    app: Router,
    state: AppState,
    dir: tempfile::TempDir,
    /// The owner's session, opened before the backup.
    cookie: String,
    password: String,
    /// `(type, id)` of each record made by hand.
    records: Vec<(&'static str, String)>,
    file_id: String,
    /// The knowledge source, where the build has that module.
    knowledge_id: Option<String>,
}

/// A word only the knowledge source holds.
const KNOWLEDGE_WORD: &str = "زعفران";

/// Searches the knowledge base through its command (a `MATCH` on the index).
async fn search(app: &Router, cookie: &str) -> String {
    let r = api(
        app,
        "POST",
        "/v1/commands/knowledge.search",
        cookie,
        Some(json!({ "query": KNOWLEDGE_WORD })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "search: {}", r.text());
    r.text()
}

/// Site A: a pack where the build has one, then a published and an
/// unpublished post, a FAQ item, a lead where the build takes leads, a
/// changed setting, a dashboard user and an uploaded file.
async fn original() -> Original {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();

    if let Some(name) = pack_for(&state) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packs")
            .join(name);
        let pack = karb_server::pack::from_path(&path).unwrap();
        let vars = karb_server::pack::PackVars {
            business_name: Some("مطب نمونهٔ آزمون".into()),
            city: Some("شهر نمونه".into()),
            ..Default::default()
        };
        karb_server::pack::apply(&state, &pack, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("applying pack {name}: {e:#}"));
    }

    let password = fresh_password();
    create_user(&state.pool, OWNER, &password, "admin")
        .await
        .unwrap();
    let cookie = sign_in(&app, OWNER, &password).await.expect("sign-in on A");

    let mut records = Vec::new();
    let id = create(
        &app,
        &cookie,
        "post",
        json!({"slug": "restore-live", "title": "نوشتهٔ منتشرشدهٔ آزمون",
               "body": "متن نوشتهٔ منتشرشده", "published": true,
               "published_at": "2026-12-01T10:00:00Z"}),
    )
    .await;
    records.push(("post", id));
    let id = create(
        &app,
        &cookie,
        "post",
        json!({"slug": "restore-draft", "title": "پیش‌نویس آزمون",
               "body": "متن پیش‌نویس", "published": false}),
    )
    .await;
    records.push(("post", id));
    // A pack switches the modules to its own list, which leaves the FAQ
    // off: the owner switches it back on, one more thing a restore keeps.
    let r = api(
        &app,
        "POST",
        "/v1/commands/modules.set_enabled",
        &cookie,
        Some(json!({"module": "faq", "enabled": true})),
    )
    .await;
    assert!(r.status.is_success(), "faq on: {} {}", r.status, r.text());
    let id = create(
        &app,
        &cookie,
        "faq_item",
        json!({"question": "پرسش آزمون؟", "answer": "پاسخ آزمون",
               "position": 1, "published": true}),
    )
    .await;
    records.push(("faq_item", id));
    if state.modules.entity("lead").is_some() {
        let id = create(
            &app,
            &cookie,
            "lead",
            json!({"name": "نام ساختگی", "phone": "09120000000", "page": "home",
                   "message": "پیام ساختگی"}),
        )
        .await;
        records.push(("lead", id));
    }

    let mut knowledge_id = None;
    if state.modules.entity("kb_source").is_some() {
        let r = api(
            &app,
            "POST",
            "/v1/commands/modules.set_enabled",
            &cookie,
            Some(json!({"module": "knowledge", "enabled": true})),
        )
        .await;
        assert!(
            r.status.is_success(),
            "knowledge on: {} {}",
            r.status,
            r.text()
        );
        let id = create(
            &app,
            &cookie,
            "kb_source",
            json!({"title": "منبع آزمون",
                   "content": format!("متن ساختگی درباره {KNOWLEDGE_WORD}")}),
        )
        .await;
        assert!(
            search(&app, &cookie).await.contains(&id),
            "the source is not found on site A"
        );
        records.push(("kb_source", id.clone()));
        knowledge_id = Some(id);
    }

    let site = api(&app, "GET", "/v1/settings/site", &cookie, None)
        .await
        .json();
    let mut value = site["value"].clone();
    value["name"] = json!(CHANGED_NAME);
    let r = api(
        &app,
        "PUT",
        "/v1/settings/site",
        &cookie,
        Some(json!({"value": value, "version": site["version"]})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "saving settings: {}", r.text());

    let r = send(
        &app,
        "POST",
        "/v1/storage/small?filename=restore-proof.txt",
        &[("cookie", cookie.as_str()), ("content-type", "text/plain")],
        FILE_BYTES.to_vec(),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "upload: {}", r.text());
    let file_id = r.json()["id"].as_str().unwrap().to_owned();

    Original {
        app,
        state,
        dir,
        cookie,
        password,
        records,
        file_id,
        knowledge_id,
    }
}

/// A site, its backup file and what was read from the site just before the
/// backup was taken.
struct BackedUp {
    a: Original,
    /// The backup file, inside `_backups`.
    file: PathBuf,
    /// Site A's tables at backup time.
    at_backup: Dump,
    /// The head of site A's audit chain at backup time.
    head_at_backup: (i64, String),
    _backups: tempfile::TempDir,
}

/// Site A's tables without the mark a finished backup leaves on the site.
fn without_backup_mark(mut dump: Dump) -> Dump {
    dump.rows.insert("backup_mark".into(), Vec::new());
    dump
}

/// Waits until the site has done what follows from its own events. A running
/// site reads them every ten seconds and runs the jobs they schedule; a copy
/// taken in between goes on with the rest when it starts, as it should, but
/// then a start on the copy changes more than the start itself does.
async fn settle(state: &AppState) {
    let job = Ctx::system(Actor::job(&["subscription:system"]));
    for _ in 0..200 {
        state
            .commands
            .run(&job, "subscription.scan", json!({}))
            .await
            .unwrap();
        while state.jobs.run_due().await.unwrap() > 0 {}
        let left: i64 = sqlx::query_scalar(
            "SELECT (SELECT COUNT(*) FROM subscription_bookmark
                     WHERE seq < (SELECT COALESCE(MAX(seq), 0) FROM event_log))
                  + (SELECT COUNT(*) FROM job_once
                     WHERE status = 'running' OR (status = 'pending' AND run_at <= ?))",
        )
        .bind(to_db(Utc::now()))
        .fetch_one(&state.pool)
        .await
        .unwrap();
        if left == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("site A still had work of its own to do");
}

async fn backed_up() -> BackedUp {
    let a = original().await;

    // The site is closed for the backup, as an upgrade closes it: its jobs
    // wait, and on a slow machine there is a quiet moment too. The switch is
    // a file beside the database, so neither the site nor its backup holds it.
    let closed = a.dir.path().join(maintenance::FILE);
    std::fs::write(&closed, "").unwrap();

    // It still writes its heartbeat row every 30 seconds. The tables are read
    // before and after the backup: when both reads agree, the backup was
    // taken from exactly that state. A heartbeat in between means one more
    // try; a slow machine meets more of them.
    let backups = tempfile::tempdir().unwrap();
    for attempt in 0..30 {
        settle(&a.state).await;
        // A finished attempt marks itself on the site: cleared, so that no
        // attempt's file holds the mark of an earlier one.
        sqlx::query("DELETE FROM backup_mark")
            .execute(&a.state.pool)
            .await
            .unwrap();
        let before = dump(&a.state.pool).await;
        let now = Utc.with_ymd_and_hms(2026, 12, 22, 3, 30, attempt).unwrap();
        let file = backup::backup_into(&a.state.pool, backups.path(), now)
            .await
            .unwrap();
        let after = without_backup_mark(dump(&a.state.pool).await);
        if after == before {
            let head_at_backup = eventlog::verify(&a.state.pool)
                .await
                .unwrap()
                .head
                .expect("site A has events");
            std::fs::remove_file(&closed).unwrap();
            return BackedUp {
                a,
                file,
                at_backup: before,
                head_at_backup,
                _backups: backups,
            };
        }
    }
    panic!("site A kept changing while it was backed up: no quiet moment in thirty tries");
}

/// What `karb-ctl restore` does on a host (`put_database`): the backup file
/// becomes `karb.db` of the data directory. Only that file is copied.
fn put_database(backup: &Path, data_dir: &Path) {
    std::fs::copy(backup, data_dir.join(db::DB_FILE)).unwrap();
}

/// A site started on a data directory, as `karb-ctl` starts it after a
/// restore.
async fn start(data_dir: &Path) -> (Router, AppState) {
    build_app(Config::minimal(data_dir)).await.unwrap()
}

/// Restores `backup` into a new, empty data directory and starts site B on
/// it.
async fn restore(backup: &Path) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    put_database(backup, dir.path());
    let (app, state) = start(dir.path()).await;
    (app, state, dir)
}

/// The tables of a backup file, read without changing it.
async fn tables_of(backup: &Path) -> Dump {
    let pool = open_read_only(backup).await;
    let found = dump(&pool).await;
    pool.close().await;
    found
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

// ------------------------------------------------------------------- tests

/// Proof 1: the backup file is site A's database at backup time, table by
/// table and row by row. Read from the file itself, before any site starts
/// on it.
#[tokio::test]
async fn the_backup_file_holds_every_table_and_every_row_of_the_site() {
    let s = backed_up().await;
    let in_backup = tables_of(&s.file).await;

    let tables = |d: &Dump| d.rows.keys().cloned().collect::<Vec<_>>();
    assert_eq!(
        tables(&in_backup),
        tables(&s.at_backup),
        "the backup and the site do not have the same tables"
    );
    for (object, sql) in &s.at_backup.schema {
        assert_eq!(
            in_backup.schema.get(object),
            Some(sql),
            "`{object}` (table, index, trigger or view) differs in the backup"
        );
    }
    assert_eq!(in_backup.schema.len(), s.at_backup.schema.len());
    for (table, rows) in &s.at_backup.rows {
        let got = &in_backup.rows[table];
        assert_eq!(
            got.len(),
            rows.len(),
            "table {table}: the site has {} rows, the backup {}",
            rows.len(),
            got.len()
        );
        for (n, (want, have)) in rows.iter().zip(got).enumerate() {
            assert_eq!(have, want, "table {table}: row {n} differs in the backup");
        }
    }

    // The comparison is not of empty tables: what the site was given is in
    // the backup file.
    let rows = |table: &str| in_backup.rows[table].len();
    assert_eq!(rows("users"), 1, "the dashboard user");
    assert_eq!(rows("sessions"), 1, "the owner's open session");
    assert_eq!(rows("faq_faq_item"), 1, "the FAQ item");
    assert!(rows("site_post") >= 2, "the two posts made by hand");
    assert!(rows("storage_object") >= 1, "the uploaded file's row");
    assert!(rows("event_log") >= 5, "the audit chain");
    if s.a.state.modules.entity("lead").is_some() {
        assert_eq!(rows("leads_lead"), 1, "the lead");
    }
    if pack_for(&s.a.state).is_some() {
        assert!(rows("pack_seed") > 0 || rows("site_page") > 1, "the pack");
    }

    // A finished backup marks its time on the site it was taken from
    // (`backup_mark`, after the copy): the mark is the one thing site A has
    // that its own backup does not, so a restored site shows no backup time
    // until its next backup. Site A keeps running meanwhile: its heartbeat
    // and `job_state`, the jobs' own bookkeeping, may move on by themselves.
    let now = dump(&s.a.state.pool).await;
    let later: Vec<String> = changed_tables(&s.at_backup, &now)
        .into_keys()
        .filter(|t| t != "heartbeat" && t != "job_state")
        .collect();
    assert_eq!(later, ["backup_mark"], "what the backup changed on site A");
    assert_eq!(rows("backup_mark"), 0, "the backup holds its own mark");
}

/// Proof 2a: starting a site on the restored file runs no migration. The
/// start also runs the write probe (the heartbeat row), the jobs and the
/// retention and storage sweeps; on this site, where nothing is past its
/// retention date, they change no other row and append no event. A real
/// restore of older data can purge rows, and records that it did.
#[tokio::test]
async fn starting_on_the_restored_database_runs_no_migration_and_purges_nothing_here() {
    let s = backed_up().await;
    let in_backup = tables_of(&s.file).await;
    let (_app, state, _dir) = restore(&s.file).await;

    // The probe runs on its own task: wait until it has written.
    let mut probed = false;
    for _ in 0..200 {
        if dump(&state.pool).await.rows["heartbeat"] != in_backup.rows["heartbeat"] {
            probed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(probed, "the start did not rewrite the heartbeat");
    // The two sweeps also run on their own tasks: a pass of each here means
    // one has finished before the tables are read.
    karb_core::retention::sweep(
        &state.pool,
        &state.modules.retained_entities(),
        state.clock.clone(),
    )
    .await
    .unwrap();
    let mut swept_at = karb_core::sdk::Ctx::system(karb_core::sdk::Actor::system());
    swept_at.clock = state.clock.clone();
    state.files.storage.sweep(&swept_at).await.unwrap();
    let after_start = dump(&state.pool).await;

    assert_eq!(
        after_start.schema, in_backup.schema,
        "starting on the restored file changed the schema"
    );
    // `job_state` is the jobs' own bookkeeping: when each last ran.
    let changed = changed_tables(&in_backup, &after_start);
    let other: Vec<&String> = changed
        .keys()
        .filter(|t| *t != "heartbeat" && *t != "job_state")
        .collect();
    assert!(
        other.is_empty(),
        "starting on the restored file changed other tables: {other:?}"
    );
    assert_eq!(after_start.rows["heartbeat"].len(), 1);
    assert_eq!(
        backup::last_recorded(&state.pool).await.unwrap(),
        None,
        "the restored site knows of no backup yet"
    );
}

/// Proof 2b: on the restored site the audit chain verifies and ends where
/// site A's ended, the records and settings read back the same, the owner
/// signs in with the same password, and the public pages are the same HTML.
#[tokio::test]
async fn the_restored_site_verifies_reads_signs_in_and_renders_like_the_original() {
    let s = backed_up().await;
    let a = &s.a;
    let (app, state, _dir) = restore(&s.file).await;

    let chain = eventlog::verify(&state.pool).await.unwrap();
    assert_eq!(
        chain.first_bad_seq, None,
        "the audit chain is broken on the restored site"
    );
    assert_eq!(
        chain.head,
        Some(s.head_at_backup.clone()),
        "the audit chain does not end where site A's ended at backup time"
    );

    // Sign-in state comes back as of the backup: the sessions table is part
    // of it.
    let me = api(&app, "GET", "/v1/auth/me", &a.cookie, None).await;
    assert_eq!(me.status, StatusCode::OK, "site A's session on site B");

    for (type_, id) in &a.records {
        let uri = format!("/v1/entities/{type_}/{id}");
        let on_a = api(&a.app, "GET", &uri, &a.cookie, None).await;
        let on_b = api(&app, "GET", &uri, &a.cookie, None).await;
        assert_eq!(on_a.status, StatusCode::OK, "{type_} on site A");
        assert_eq!(on_b.status, StatusCode::OK, "{type_} on site B");
        assert_eq!(on_b.json(), on_a.json(), "{type_} reads back differently");
    }
    for group in ["site", "theme", "chrome"] {
        let uri = format!("/v1/settings/{group}");
        let on_a = api(&a.app, "GET", &uri, &a.cookie, None).await;
        let on_b = api(&app, "GET", &uri, &a.cookie, None).await;
        assert_eq!(on_b.status, StatusCode::OK, "settings {group} on site B");
        assert_eq!(on_b.json(), on_a.json(), "settings {group} differ");
    }
    let site = api(&app, "GET", "/v1/settings/site", &a.cookie, None).await;
    assert_eq!(site.json()["value"]["name"], CHANGED_NAME);

    if let Some(id) = &a.knowledge_id {
        assert!(
            search(&app, &a.cookie).await.contains(id),
            "the knowledge index does not find the source on site B"
        );
    }

    for uri in ["/", "/blog", "/blog/restore-live"] {
        let (status_a, html_a) = page(&a.app, uri).await;
        let (status_b, html_b) = page(&app, uri).await;
        assert_eq!(status_a, StatusCode::OK, "{uri} on site A");
        assert_eq!(status_b, StatusCode::OK, "{uri} on site B");
        assert!(html_a == html_b, "{uri} renders different HTML on site B");
    }
    let (_, home_page) = page(&app, "/").await;
    assert!(
        home_page.contains(CHANGED_NAME),
        "the changed site name is not on the restored home page"
    );
    let (_, post) = page(&app, "/blog/restore-live").await;
    assert!(post.contains("نوشتهٔ منتشرشدهٔ آزمون"));
    for site in [&a.app, &app] {
        let (status, _) = page(site, "/blog/restore-draft").await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "an unpublished post is served"
        );
    }

    // The password hash is in the backup: the same password signs in, and
    // another one does not.
    assert!(
        sign_in(&app, OWNER, &a.password).await.is_ok(),
        "the owner cannot sign in on the restored site"
    );
    assert_eq!(
        sign_in(&app, OWNER, &fresh_password()).await.err(),
        Some(StatusCode::UNAUTHORIZED)
    );
}

/// Proof 3: uploaded files are not in the backup. After a restore the
/// file's row is there and its bytes are not; copying the storage directory
/// brings them back.
#[tokio::test]
async fn uploaded_files_return_only_when_the_storage_directory_is_copied_too() {
    let s = backed_up().await;
    let a = &s.a;
    let (app, state, dir) = restore(&s.file).await;
    let storage_a = a.dir.path().join("storage");
    let storage_b = dir.path().join("storage");

    // On site A the file downloads.
    let (link, served) = download(&a.app, &a.cookie, &a.file_id).await;
    assert_eq!(link, StatusCode::OK);
    assert!(served.unwrap().body == FILE_BYTES, "site A serves the file");

    // On site B the row is listed, a download link is handed out, and the
    // link answers 404: the bytes are not there.
    let list = api(&app, "GET", "/v1/storage/files", &a.cookie, None)
        .await
        .json();
    let listed = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == a.file_id.as_str())
        .unwrap_or_else(|| panic!("the uploaded file is not listed on site B: {list}"));
    assert_eq!(listed["filename"], "restore-proof.txt");
    assert_eq!(listed["size_bytes"], FILE_BYTES.len());
    assert_eq!(listed["state"], "ready");
    let (link, served) = download(&app, &a.cookie, &a.file_id).await;
    assert_eq!(link, StatusCode::OK, "site B still hands out a link");
    assert_eq!(
        served.unwrap().status,
        StatusCode::NOT_FOUND,
        "site B served a file whose bytes were never copied"
    );
    // A site image (the pack's photos) answers the same way.
    let image = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["kind"] == "media")
        .and_then(|f| f["id"].as_str())
        .map(str::to_owned);
    // Every pack applied here ships photos.
    assert_eq!(
        image.is_some(),
        pack_for(&a.state).is_some(),
        "a site image goes with the pack: {list}"
    );
    if let Some(id) = &image {
        assert_eq!(media(&a.app, id).await, StatusCode::OK, "image on site A");
        assert_eq!(
            media(&app, id).await,
            StatusCode::NOT_FOUND,
            "image on site B before the copy"
        );
    }
    // All the new site's storage directory holds is a signing key of its
    // own, made at start.
    let on_disk: Vec<String> = read_all(&storage_b).into_keys().collect();
    assert_eq!(on_disk, ["signing.key"], "site B's storage directory");
    assert!(count(&state.pool, "storage_object").await >= 1);

    // The operator stops the site, copies the storage directory and starts
    // it again.
    state.pool.close().await;
    drop((app, state));
    copy_tree(&storage_a, &storage_b);
    let (app, _state) = start(dir.path()).await;
    let (link, served) = download(&app, &a.cookie, &a.file_id).await;
    assert_eq!(link, StatusCode::OK);
    let served = served.unwrap();
    assert_eq!(served.status, StatusCode::OK, "after the copy");
    assert!(
        served.body == FILE_BYTES,
        "site B serves other bytes than site A"
    );
    if let Some(id) = &image {
        assert_eq!(
            media(&app, id).await,
            StatusCode::OK,
            "image after the copy"
        );
    }
}

/// Proof 4: the engine's config (`<data_dir>/engine`) and the theme
/// override (`<data_dir>/themes/active`) are files beside the database. A
/// restored site starts without them, the engine off and the built-in
/// theme on, until the two directories are copied.
#[tokio::test]
async fn the_engine_config_and_the_theme_override_are_not_in_the_backup() {
    const MARK: &str = "restore-proof-theme-override";
    let dir = tempfile::tempdir().unwrap();
    engine_config(dir.path());
    write(
        &dir.path().join("themes/active"),
        "home.html",
        &format!("<!doctype html><title>{MARK}</title>"),
    );
    let (app_a, state_a) = start(dir.path()).await;
    assert!(state_a.tasks.is_started("engine-tick"), "engine on site A");
    assert_eq!(count(&state_a.pool, "engine_config_version").await, 1);
    let (status, home_a) = page(&app_a, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(home_a.contains(MARK), "site A renders its theme override");

    let backups = tempfile::tempdir().unwrap();
    let now = Utc.with_ymd_and_hms(2026, 12, 22, 3, 30, 0).unwrap();
    let file = backup::backup_into(&state_a.pool, backups.path(), now)
        .await
        .unwrap();
    let (app_b, state_b, dir_b) = restore(&file).await;

    let beside: Vec<String> = entries(dir_b.path())
        .into_iter()
        .filter(|name| !name.starts_with(db::DB_FILE))
        .collect();
    assert_eq!(
        beside,
        ["storage"],
        "a restored data directory holds the database and a new, empty storage directory"
    );
    // The database remembers the engine config it once ran with; the
    // config itself is not there, so the engine stays off.
    assert_eq!(count(&state_b.pool, "engine_config_version").await, 1);
    assert!(
        !state_b.tasks.is_started("engine-tick"),
        "the engine runs on site B without a config"
    );
    let (status, home_b) = page(&app_b, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !home_b.contains(MARK),
        "site B renders a theme override that was never copied"
    );

    // Copied by hand, both are back after a restart.
    state_b.pool.close().await;
    drop((app_b, state_b));
    for name in ["engine", "themes"] {
        copy_tree(&dir.path().join(name), &dir_b.path().join(name));
    }
    let (app_b, state_b) = start(dir_b.path()).await;
    assert!(
        state_b.tasks.is_started("engine-tick"),
        "engine after the copy"
    );
    let (_, home_b) = page(&app_b, "/").await;
    assert!(home_b == home_a, "the home page after the copy");
}

/// Proof 5, the recovery point: the restored site is the site as it was
/// when the backup was taken: a record made later is not there, and sign-in
/// state is that of the backup.
#[tokio::test]
async fn what_happened_after_the_backup_is_not_on_the_restored_site() {
    let s = backed_up().await;
    let a = &s.a;
    // A second session, so that ending the first leaves a way to work on A.
    let second = sign_in(&a.app, OWNER, &a.password).await.unwrap();
    let late = create(
        &a.app,
        &second,
        "post",
        json!({"slug": "restore-late", "title": "نوشتهٔ پس از پشتیبان",
               "body": "متن", "published": true,
               "published_at": "2026-12-22T04:00:00Z"}),
    )
    .await;
    let r = api(&a.app, "POST", "/v1/auth/logout", &a.cookie, None).await;
    assert!(r.status.is_success(), "sign-out on A: {}", r.status);
    let me = api(&a.app, "GET", "/v1/auth/me", &a.cookie, None).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED, "site A after sign-out");

    let (app, state, _dir) = restore(&s.file).await;

    assert_eq!(page(&a.app, "/blog/restore-late").await.0, StatusCode::OK);
    assert_eq!(
        page(&app, "/blog/restore-late").await.0,
        StatusCode::NOT_FOUND,
        "a post written after the backup is on the restored site"
    );
    let me = api(&app, "GET", "/v1/auth/me", &a.cookie, None).await;
    assert_eq!(
        me.status,
        StatusCode::OK,
        "sign-in state on the restored site is that of the backup"
    );
    let r = api(
        &app,
        "GET",
        &format!("/v1/entities/post/{late}"),
        &a.cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // A sign-in made after the backup is not there.
    let me = api(&app, "GET", "/v1/auth/me", &second, None).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);

    // The audit chain of site B ends at the backup; site A's went on.
    let head_b = eventlog::verify(&state.pool).await.unwrap().head.unwrap();
    let head_a = eventlog::verify(&a.state.pool).await.unwrap().head.unwrap();
    assert_eq!(head_b, s.head_at_backup);
    assert!(
        head_a.0 > head_b.0,
        "site A has {} events, site B {}",
        head_a.0,
        head_b.0
    );
}
