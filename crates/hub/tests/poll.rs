use async_trait::async_trait;
use ground_core::capability::{
    CapabilityError, FakeMessenger, MessengerProvider, MessengerSender, Update,
};
use ground_hub::check::{self, CheckError, TOKEN_PLACEHOLDER};
use ground_hub::poll::{PollCfg, run_until};
use ground_hub::site::FakeSite;
use ground_hub::store::{State, Store};
use ground_hub::texts;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::sync::Notify;

const USER: &str = "4242";
const FUTURE: &str = "2999-01-01T00:00:00Z";

fn upd(id: i64, text: &str) -> Update {
    Update {
        update_id: id,
        chat_id: USER.into(),
        text: text.into(),
        from_id: USER.into(),
        message_id: format!("m{id}"),
        chat_type: "private".into(),
    }
}

fn cfg() -> PollCfg {
    let mut c = PollCfg::new(vec!["main".into()]);
    c.every = Duration::from_millis(15);
    c.max_backoff = Duration::from_millis(120);
    c
}

/// Serves its whole inbox on every poll, ignoring the offset: a provider that
/// re-delivers old updates after a restart.
struct Replay(Arc<FakeMessenger>);

#[async_trait]
impl MessengerProvider for Replay {
    fn id(&self) -> &str {
        "replay"
    }
    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        self.0.send(chat_id, text).await
    }
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        self.0.updates(0).await
    }
}

struct Env {
    _dir: tempfile::TempDir,
    store: Store,
    site: Arc<FakeSite>,
    fake: Arc<FakeMessenger>,
}

impl Env {
    async fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("hub.db")).await.unwrap();
        store
            .upsert_link(USER, "main", "tok", FUTURE)
            .await
            .unwrap();
        Env {
            _dir: dir,
            store,
            site: Arc::new(FakeSite::new()),
            fake: Arc::new(FakeMessenger::default()),
        }
    }

    /// Starts the loop; returns the stop switch and the join handle.
    fn start(&self) -> (Arc<Notify>, tokio::task::JoinHandle<anyhow::Result<()>>) {
        let stop = Arc::new(Notify::new());
        let s = stop.clone();
        let task = tokio::spawn(run_until(
            self.store.clone(),
            self.site.clone(),
            MessengerSender::new(vec![Arc::new(Replay(self.fake.clone()))]),
            cfg(),
            async move { s.notified().await },
        ));
        (stop, task)
    }

    fn sent(&self) -> Vec<(String, String)> {
        self.fake.sent.lock().unwrap().clone()
    }
}

async fn eventually(mut f: impl FnMut() -> bool) {
    for _ in 0..200 {
        if f() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("condition not reached in time");
}

async fn stop(stop: Arc<Notify>, task: tokio::task::JoinHandle<anyhow::Result<()>>) {
    stop.notify_one();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn restart_does_not_replay_consumed_updates() {
    let e = Env::new().await;
    e.fake.inbox.lock().unwrap().push(upd(7, "hello"));
    let (s, t) = e.start();
    eventually(|| e.site.chat_calls().len() == 1 && !e.sent().is_empty()).await;
    stop(s, t).await;
    assert_eq!(e.store.offset().await.unwrap(), 8);

    // The provider serves update 7 again; a restart must not call the site.
    let before = e.sent().len();
    let (s, t) = e.start();
    tokio::time::sleep(Duration::from_millis(120)).await;
    stop(s, t).await;
    assert_eq!(e.site.chat_calls().len(), 1);
    assert_eq!(e.sent().len(), before);
}

#[tokio::test]
async fn crash_between_processing_and_reply_becomes_unknown_and_user_is_told_to_resend() {
    let e = Env::new().await;
    e.store
        .set_offset_and_record(&[upd(5, "half done")])
        .await
        .unwrap();
    e.store.set_processing(5, "main", "bale:5").await.unwrap();

    let (s, t) = e.start();
    eventually(|| !e.sent().is_empty()).await;
    stop(s, t).await;

    assert_eq!(e.store.state(5).await.unwrap(), Some(State::Unknown));
    assert_eq!(
        e.sent(),
        vec![(USER.to_string(), texts::RESEND.to_string())]
    );
    assert!(e.site.chat_calls().is_empty(), "never retried");
}

#[tokio::test]
async fn bale_error_backs_off_without_advancing_offset() {
    let e = Env::new().await;
    e.fake.inbox.lock().unwrap().push(upd(3, "hi"));
    e.fake.down.store(true, Ordering::SeqCst);
    *e.fake.fail_message.lock().unwrap() =
        Some("GET https://api.example/bot123:SECRET/getUpdates".into());
    let (s, t) = e.start();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(e.store.offset().await.unwrap(), 0);
    assert!(e.site.chat_calls().is_empty());

    e.fake.down.store(false, Ordering::SeqCst);
    eventually(|| e.site.chat_calls().len() == 1).await;
    stop(s, t).await;
    assert_eq!(e.store.offset().await.unwrap(), 4);
}

fn write(path: &Path, text: &str, mode: u32) {
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A complete, valid setup in `dir`; returns the config path.
fn setup(dir: &Path, token: &str, token_mode: u32) -> std::path::PathBuf {
    write(&dir.join("token"), token, token_mode);
    let cfg = format!(
        "db_path = \"{}\"\nbale_token_file = \"{}\"\n[[sites]]\nid = \"main\"\nbase_url = \"http://127.0.0.1:9\"\n",
        dir.join("hub.db").display(),
        dir.join("token").display()
    );
    write(&dir.join("hub.toml"), &cfg, 0o600);
    dir.join("hub.toml")
}

#[test]
fn check_refuses_world_readable_token_file() {
    let d = tempfile::tempdir().unwrap();
    let c = setup(d.path(), "123:real-looking", 0o644);
    assert_eq!(check::run(&c).unwrap_err(), CheckError::TokenFileMode);
}

#[test]
fn check_passes_good_setup_and_refuses_bad_ones() {
    let d = tempfile::tempdir().unwrap();
    let c = setup(d.path(), "123:abc\n", 0o600);
    assert!(check::run(&c).is_ok());

    let c = setup(d.path(), TOKEN_PLACEHOLDER, 0o600);
    assert_eq!(check::run(&c).unwrap_err(), CheckError::TokenPlaceholder);
    let c = setup(d.path(), "  \n", 0o600);
    assert_eq!(check::run(&c).unwrap_err(), CheckError::TokenEmpty);

    let c = setup(d.path(), "123:abc", 0o600);
    std::fs::set_permissions(&c, std::fs::Permissions::from_mode(0o640)).unwrap();
    assert_eq!(check::run(&c).unwrap_err(), CheckError::ConfigMode);

    let c = setup(d.path(), "123:abc", 0o600);
    std::fs::remove_file(d.path().join("token")).unwrap();
    assert_eq!(check::run(&c).unwrap_err(), CheckError::TokenFileMissing);

    let d2 = tempfile::tempdir().unwrap();
    let c = setup(d2.path(), "123:abc", 0o600);
    let text = std::fs::read_to_string(&c)
        .unwrap()
        .replace("hub.db", "nodir/hub.db");
    write(&c, &text, 0o600);
    assert_eq!(check::run(&c).unwrap_err(), CheckError::DbDirMissing);
}
