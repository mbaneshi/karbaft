//! H0-5: a background task that panics comes back. The acceptance test:
//! the outbox worker panics while sending and the message still goes out.

use async_trait::async_trait;
use ground_core::{
    auth::Actor,
    capability::{Capabilities, CapabilityError, MessengerProvider, Update},
    config::Config,
    ctx::Ctx,
    module::Module,
    outbox,
    site::SiteModule,
};
use ground_server::app::build_app_with;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Panics on its first send, then delivers.
#[derive(Default)]
struct PanicsOnce {
    calls: AtomicUsize,
    sent: Mutex<Vec<String>>,
}

#[async_trait]
impl MessengerProvider for PanicsOnce {
    fn id(&self) -> &str {
        "panics-once"
    }
    async fn send(&self, _chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            panic!("forced panic inside the outbox worker");
        }
        self.sent.lock().unwrap().push(text.to_owned());
        Ok("m1".into())
    }
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(vec![])
    }
}

#[tokio::test]
async fn the_outbox_worker_survives_a_panic() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    };
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let messenger = Arc::new(PanicsOnce::default());
    let caps = Capabilities::default().with_messenger(messenger.clone());
    let (_app, state) = build_app_with(config, modules, caps).await.unwrap();

    let ctx = Ctx::system(Actor::system());
    let enqueue = |body: &'static str| {
        let (pool, ctx) = (state.pool.clone(), ctx.clone());
        async move {
            let mut conn = pool.acquire().await.unwrap();
            outbox::enqueue(&mut conn, &ctx, "bale", "777", body)
                .await
                .unwrap()
        }
    };
    let first = enqueue("اول").await;
    // The worker's first tick is immediate: it claims the row and panics.
    wait_until(|| async { messenger.calls.load(Ordering::SeqCst) >= 1 }).await;

    // A message queued after the panic is delivered: the worker is back.
    let second = enqueue("دوم").await;
    let status = |id: String| {
        let pool = state.pool.clone();
        async move {
            sqlx::query_scalar::<_, String>("SELECT status FROM outbox WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    wait_until(|| {
        let s = status(second.clone());
        async move { s.await == "sent" }
    })
    .await;
    assert_eq!(*messenger.sent.lock().unwrap(), ["دوم"]);
    // The first stays pending under its lease and is retried when the
    // lease runs out: a crash never sends a message twice in a row.
    assert_eq!(status(first).await, "pending");
}

async fn wait_until<F, Fut>(check: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    // Worker ticks every 5 s; the first restart waits 1 s.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    while !check().await {
        assert!(tokio::time::Instant::now() < deadline, "timed out");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
