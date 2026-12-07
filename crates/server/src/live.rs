//! Live config: settings the public site reads on every request, kept fresh by
//! a task that listens for `SettingsChanged` on the bus (no restart needed).

use crate::supervise::{TaskBoard, supervise_on};
use arc_swap::ArcSwap;
use ground_core::{
    events::{Bus, Event},
    settings::{SettingsStore, site::SiteSettings},
};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::broadcast::error::RecvError;

pub struct Live {
    site: ArcSwap<SiteSettings>,
}

impl Live {
    pub async fn load(store: &SettingsStore) -> anyhow::Result<Arc<Live>> {
        let site = store.get_typed::<SiteSettings>().await?;
        Ok(Arc::new(Live {
            site: ArcSwap::from_pointee(site),
        }))
    }

    pub fn site(&self) -> Arc<SiteSettings> {
        self.site.load_full()
    }
}

/// Subscribes before returning, so no event emitted after this call is
/// missed. A panic restarts it (H0-5): the restart subscribes again and
/// reloads once, in case a change slipped by in between.
pub fn spawn_reloader(
    tasks: &Arc<TaskBoard>,
    live: Arc<Live>,
    store: Arc<SettingsStore>,
    bus: &Bus,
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
            loop {
                match rx.recv().await {
                    Ok(Event::SettingsChanged { group }) if group == "site" => {}
                    // other settings groups, entity changes: nothing to reload
                    Ok(_) => continue,
                    // We may have missed a site change: reload to be safe.
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => break,
                }
                reload(&live, &store).await;
            }
        }
    });
}

async fn reload(live: &Live, store: &SettingsStore) {
    match store.get_typed::<SiteSettings>().await {
        Ok(site) => live.site.store(Arc::new(site)),
        Err(e) => tracing::warn!(error = %e, "live site reload failed; keeping previous value"),
    }
}
