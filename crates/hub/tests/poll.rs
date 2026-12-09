use async_trait::async_trait;
use ground_core::capability::{
    CapabilityError, FakeMessenger, MessengerProvider, MessengerSender, Update,
};
use ground_hub::check::{self, CheckError, TOKEN_PLACEHOLDER};
use ground_hub::poll::{PollCfg, run_until};
use ground_hub::site::FakeSite;
use ground_hub::store::{State, Store};
use ground_hub::texts;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};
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

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Process-wide TRACE capture installed before any test runs the loop.
fn logs() -> &'static Buf {
    static LOGS: OnceLock<Buf> = OnceLock::new();
    LOGS.get_or_init(|| {
        let buf = Buf::default();
        let writer = buf.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("one global subscriber");
        buf
    })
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
        logs();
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
        self.start_with(cfg())
    }

    fn start_with(
        &self,
        cfg: PollCfg,
    ) -> (Arc<Notify>, tokio::task::JoinHandle<anyhow::Result<()>>) {
        let stop = Arc::new(Notify::new());
        let s = stop.clone();
        let task = tokio::spawn(run_until(
            self.store.clone(),
            self.site.clone(),
            MessengerSender::new(vec![Arc::new(Replay(self.fake.clone()))]),
            cfg,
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

async fn stop_loop(stop: Arc<Notify>, task: tokio::task::JoinHandle<anyhow::Result<()>>) {
    stop.notify_one();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn restart_does_not_replay_consumed_updates() {
    let e = Env::new().await;
    e.fake.inbox.lock().unwrap().push(upd(7, "hello"));
    let (s, t) = e.start();
    eventually(|| e.site.chat_calls().len() == 1 && !e.sent().is_empty()).await;
    stop_loop(s, t).await;
    assert_eq!(e.store.offset().await.unwrap(), 8);

    // The provider serves update 7 again; a restart must not call the site.
    let before = e.sent().len();
    let (s, t) = e.start();
    tokio::time::sleep(Duration::from_millis(120)).await;
    stop_loop(s, t).await;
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
    stop_loop(s, t).await;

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
    let text = String::from_utf8_lossy(&logs().0.lock().unwrap()).into_owned();
    assert!(text.contains("bale poll failed"), "failure is logged");
    assert!(!text.contains("SECRET") && !text.contains("bot123"));

    e.fake.down.store(false, Ordering::SeqCst);
    eventually(|| e.site.chat_calls().len() == 1).await;
    stop_loop(s, t).await;
    assert_eq!(e.store.offset().await.unwrap(), 4);
}

#[tokio::test]
async fn stale_received_updates_are_closed_at_startup() {
    let e = Env::new().await;
    let group = Update {
        chat_id: "-900".into(),
        chat_type: "group".into(),
        ..upd(10, "hi all")
    };
    e.store
        .set_offset_and_record(&[upd(9, "lost"), group])
        .await
        .unwrap();
    let (s, t) = e.start();
    eventually(|| !e.sent().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    stop_loop(s, t).await;

    assert_eq!(e.store.state(9).await.unwrap(), Some(State::Unknown));
    assert_eq!(e.store.state(10).await.unwrap(), Some(State::Ignored));
    assert_eq!(
        e.sent(),
        vec![(USER.to_string(), texts::RESEND.to_string())]
    );
    assert!(e.site.chat_calls().is_empty());
}

#[tokio::test]
async fn allowlist_skips_resend_notice_for_strangers_and_turns_them_away() {
    let e = Env::new().await;
    let stranger = |id: i64, text: &str| Update {
        chat_id: "999".into(),
        from_id: "999".into(),
        ..upd(id, text)
    };
    // interrupted updates of the owner and of a stranger
    e.store
        .set_offset_and_record(&[upd(9, "lost"), stranger(10, "lost too")])
        .await
        .unwrap();
    e.fake.inbox.lock().unwrap().push(stranger(11, "hello"));
    let mut c = cfg();
    c.allowed_users = vec![USER.into()];
    let (s, t) = e.start_with(c);
    eventually(|| e.sent().len() >= 2).await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    stop_loop(s, t).await;

    assert_eq!(e.store.state(10).await.unwrap(), Some(State::Unknown));
    assert_eq!(e.store.state(11).await.unwrap(), Some(State::Done));
    assert_eq!(
        e.sent(),
        vec![
            (USER.to_string(), texts::RESEND.to_string()),
            ("999".to_string(), texts::PRIVATE_BOT.to_string()),
        ]
    );
    assert!(e.site.chat_calls().is_empty());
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

/// A site that trips the shutdown switch on its first chat call, as if
/// SIGTERM arrived mid-turn.
struct StopOnChat {
    inner: FakeSite,
    stop: Arc<Notify>,
}

#[async_trait]
impl ground_hub::site::SiteApi for StopOnChat {
    async fn redeem(
        &self,
        site_id: &str,
        code: &str,
        external_ref: &str,
    ) -> Result<ground_hub::site::Redeemed, ground_hub::site::SiteError> {
        self.inner.redeem(site_id, code, external_ref).await
    }
    async fn chat(
        &self,
        site_id: &str,
        token: &str,
        turn_ref: &str,
        conversation_id: Option<&str>,
        text: &str,
    ) -> Result<ground_hub::site::Chat, ground_hub::site::SiteError> {
        self.stop.notify_one();
        self.inner
            .chat(site_id, token, turn_ref, conversation_id, text)
            .await
    }
}

#[tokio::test]
async fn shutdown_stops_after_current_update_and_rest_get_one_resend() {
    let e = Env::new().await;
    {
        let mut inbox = e.fake.inbox.lock().unwrap();
        for id in 20..=22 {
            inbox.push(upd(id, "hello"));
        }
    }
    let stop = Arc::new(Notify::new());
    let site = Arc::new(StopOnChat {
        inner: FakeSite::new(),
        stop: stop.clone(),
    });
    let s = stop.clone();
    run_until(
        e.store.clone(),
        site.clone(),
        MessengerSender::new(vec![Arc::new(Replay(e.fake.clone()))]),
        cfg(),
        async move { s.notified().await },
    )
    .await
    .unwrap();
    assert_eq!(site.inner.chat_calls().len(), 1, "only the current update");
    assert_eq!(e.store.state(20).await.unwrap(), Some(State::Done));
    assert_eq!(e.store.state(21).await.unwrap(), Some(State::Received));
    assert_eq!(e.store.state(22).await.unwrap(), Some(State::Received));
    assert_eq!(e.store.offset().await.unwrap(), 23);

    // restart: the two leftovers become unknown, one RESEND for the chat
    e.fake.sent.lock().unwrap().clear();
    let (s, t) = e.start();
    eventually(|| !e.sent().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    stop_loop(s, t).await;
    assert_eq!(e.store.state(21).await.unwrap(), Some(State::Unknown));
    assert_eq!(e.store.state(22).await.unwrap(), Some(State::Unknown));
    assert_eq!(
        e.sent(),
        vec![(USER.to_string(), texts::RESEND.to_string())]
    );
    assert!(e.site.chat_calls().is_empty(), "never retried");
}

#[test]
fn mode_rule_is_strict_outside_the_credentials_directory() {
    use std::path::Path;
    let creds = Path::new("/run/credentials/ground-hub.service");
    let own = Path::new("/etc/bale-hub/hub.toml");
    assert!(check::mode_ok(own, 0o600, Some(creds)));
    assert!(check::mode_ok(own, 0o400, None));
    assert!(!check::mode_ok(own, 0o640, Some(creds)));
    assert!(!check::mode_ok(own, 0o440, None));
    assert!(!check::mode_ok(own, 0o604, None));
}

#[test]
fn mode_rule_allows_group_read_for_systemd_credentials_only() {
    use std::path::Path;
    let creds = Path::new("/run/credentials/ground-hub.service");
    let cred = creds.join("hub_config");
    // systemd hands credentials to the unit as 0400 or 0440: both pass.
    assert!(check::mode_ok(&cred, 0o400, Some(creds)));
    assert!(check::mode_ok(&cred, 0o440, Some(creds)));
    // Never group-writable, never readable by others, even there.
    assert!(!check::mode_ok(&cred, 0o460, Some(creds)));
    assert!(!check::mode_ok(&cred, 0o444, Some(creds)));
    // Without the unit's credentials directory the strict rule applies.
    assert!(!check::mode_ok(&cred, 0o440, None));
    // A look-alike sibling path is not inside the directory.
    let sibling = Path::new("/run/credentials/ground-hub.service-evil/hub_config");
    assert!(!check::mode_ok(sibling, 0o440, Some(creds)));
}
