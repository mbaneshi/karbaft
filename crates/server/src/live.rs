//! Live config: settings the public site reads on every request, kept fresh by
//! a task that listens for `SettingsChanged` on the bus and also looks at the
//! stored value every [`POLL`] (no restart needed, whoever wrote it).

use crate::supervise::{TaskBoard, supervise_on};
use arc_swap::ArcSwap;
use karb_core::text::Lang;
use karb_core::{
    events::{Bus, Event},
    settings::{SettingsStore, site::SiteSettings},
};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::MissedTickBehavior;

/// How often the reloader reads the stored `site` settings on its own. The
/// bus lives in this process, so a write from another one (`karb pack apply`,
/// a restore) raises no event here; without this look the site kept its old
/// name and tagline until a restart (#188).
pub const POLL: Duration = Duration::from_secs(30);

pub struct Live {
    site: ArcSwap<SiteSettings>,
    /// The site's base language, for the paths that cannot wait for a read.
    base: ArcSwap<Lang>,
}

impl Live {
    pub async fn load(store: &SettingsStore) -> anyhow::Result<Arc<Live>> {
        let site = store.get_typed::<SiteSettings>().await?;
        Ok(Arc::new(Live {
            site: ArcSwap::from_pointee(site),
            base: ArcSwap::from_pointee(store.base_lang().await?),
        }))
    }

    pub fn site(&self) -> Arc<SiteSettings> {
        self.site.load_full()
    }

    pub fn base(&self) -> Lang {
        **self.base.load()
    }
}

/// Subscribes before returning, so no event emitted after this call is
/// missed. A panic restarts it (H0-5): the restart subscribes again and
/// reloads once, in case a change slipped by in between. It also reloads
/// every `poll` ([`POLL`] in the app; tests pass a short one).
pub fn spawn_reloader(
    tasks: &Arc<TaskBoard>,
    live: Arc<Live>,
    store: Arc<SettingsStore>,
    bus: &Bus,
    poll: Duration,
) {
    let first = Arc::new(Mutex::new(Some(bus.subscribe())));
    let bus = bus.clone();
    supervise_on(tasks, "live-reloader", move || {
        let (live, store, bus, first) = (live.clone(), store.clone(), bus.clone(), first.clone());
        async move {
            let taken = first.lock().expect("reloader lock").take();
            let mut rx = match taken {
                Some(rx) => rx,
                None => {
                    let rx = bus.subscribe();
                    reload(&live, &store).await;
                    rx
                }
            };
            let mut tick = tokio::time::interval(poll);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            // An interval's first tick is immediate; the value is fresh now.
            tick.tick().await;
            loop {
                tokio::select! {
                    event = rx.recv() => match event {
                        Ok(Event::SettingsChanged { group }) if group == "site" || group == "languages" => {}
                        // other settings groups, entity changes: nothing to reload
                        Ok(_) => continue,
                        // We may have missed a site change: reload to be safe.
                        Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => break,
                    },
                    // Another process may have written the value: look anyway.
                    _ = tick.tick() => {}
                }
                reload(&live, &store).await;
            }
        }
    });
}

async fn reload(live: &Live, store: &SettingsStore) {
    match store.base_lang().await {
        Ok(base) => live.base.store(Arc::new(base)),
        Err(e) => tracing::warn!(error = %e, "base language not reloaded"),
    }
    match store.get_typed::<SiteSettings>().await {
        Ok(site) => live.site.store(Arc::new(site)),
        Err(e) => tracing::warn!(error = %e, "live site reload failed; keeping previous value"),
    }
}

/// Saving settings, which the live site then reloads.
pub(crate) fn register_commands(
    commands: &mut karb_core::command::Commands,
    settings: &std::sync::Arc<karb_core::settings::SettingsStore>,
) {
    commands.register(karb_core::settings::commands::UpdateSettings::new(
        (**settings).clone(),
    ));
}
