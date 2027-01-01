//! `db.sms()?.send_now(...)`: a message that holds a secret, sent at once and
//! kept nowhere. Its callers are listed here by file, so that a new one is
//! seen: the door asks no recipient's "no".

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, FakeSms, SmsProvider};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Files outside the kernel that send this way: the control room's follower
/// alone (F, 1 January 2027).
const CALLERS: [&str; 1] = ["modules/fleet/src/follow.rs"];

#[derive(Deserialize, JsonSchema)]
struct SendIn {
    to: String,
    text: String,
    code: Option<String>,
}

struct SendNow {
    db: Db,
}

#[async_trait]
impl Command for SendNow {
    const NAME: &'static str = "probe.send";
    const DESCRIPTION: &'static str = "Sends one message now.";
    const PERMISSION: &'static str = "probe:send";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendIn;
    type Output = Value;

    async fn execute(&self, _: &Ctx, input: SendIn) -> Result<Value, CommandError> {
        let code = input.code.as_deref();
        let sms = self.db.sms()?;
        sms.send_now(&input.to, &input.text, code).await?;
        Ok(json!({}))
    }
}

struct Probe;

impl Module for Probe {
    fn manifest(&self) -> &'static str {
        "id = \"probe\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command_with(|db| SendNow { db });
    }
}

/// A provider that repeats everything it was given in its error.
struct Echo;

#[async_trait]
impl SmsProvider for Echo {
    fn id(&self) -> &'static str {
        "echo"
    }

    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        Err(CapabilityError::Unavailable(format!("{to} {text}")))
    }
}

async fn send(caps: Capabilities, input: Value) -> Result<Value, CommandError> {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let password = format!("{:?}", std::time::SystemTime::now());
    let owner = karb_core::auth::create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Probe)],
        pool,
        &mut Registry::new(),
        &mut commands,
        &caps,
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    commands.run(&Ctx::system(owner), "probe.send", input).await
}

// Made up: no such number.
const TO: &str = "09120000000";

#[tokio::test]
async fn a_text_goes_out_by_the_route_its_code_asks_for() {
    let fake = Arc::new(FakeSms::default());
    let caps = Capabilities::default().with_sms(fake.clone());
    send(caps.clone(), json!({"to": TO, "text": "a link"}))
        .await
        .unwrap();
    assert!(fake.codes.lock().unwrap().is_empty());
    send(caps, json!({"to": TO, "text": "a code", "code": "123456"}))
        .await
        .unwrap();
    assert_eq!(fake.sent.lock().unwrap().len(), 2);
    assert_eq!(fake.codes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn without_a_provider_the_capability_is_missing() {
    let e = send(Capabilities::default(), json!({"to": TO, "text": "t"}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::CapabilityMissing(ref c) if c == "sms"));
}

#[tokio::test]
async fn a_failure_says_its_kind_and_nothing_that_was_sent() {
    let caps = Capabilities::default().with_sms(Arc::new(Echo));
    let input = json!({"to": TO, "text": "a-token-in-a-link"});
    let e = send(caps, input).await.unwrap_err();
    let shown = format!("{e} {e:?}");
    assert!(shown.contains("sms: unavailable"), "{shown}");
    assert!(!shown.contains(TO) && !shown.contains("a-token"), "{shown}");
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| n != "target" && n != "tests")
            {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn who_sends_now_is_listed() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    assert!(files.len() > 100, "the scan is broken");
    let mut found: Vec<String> = files
        .iter()
        .filter(|f| !f.starts_with(crates.join("core")))
        .filter(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let code = |l: &str| !l.trim_start().starts_with("//") && l.contains(".send_now(");
            text.lines().any(code)
        })
        .map(|f| f.strip_prefix(&crates).unwrap().display().to_string())
        .collect();
    found.sort();
    assert_eq!(
        found, CALLERS,
        "a new caller of send_now: ask before adding"
    );
}
