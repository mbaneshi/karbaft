//! Live config: settings the public site reads on every request, kept fresh by
//! a task that listens for `SettingsChanged` on the bus (no restart needed).

use arc_swap::ArcSwap;
use ground_core::{
    events::{Bus, Event},
    settings::{SettingsStore, site::SiteSettings},
};
use std::sync::Arc;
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

/// Subscribes before returning, so no event emitted after this call is missed.
pub fn spawn_reloader(live: Arc<Live>, store: Arc<SettingsStore>, bus: &Bus) {
    let mut rx = bus.subscribe();
    tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(Event::SettingsChanged { group }) if group == "site" => {}
                // other settings groups, entity changes: nothing to reload
                Ok(_) => continue,
                // We may have missed a site change: reload to be safe.
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            }
            match store.get_typed::<SiteSettings>().await {
                Ok(site) => live.site.store(Arc::new(site)),
                Err(e) => {
                    tracing::warn!(error = %e, "live site reload failed; keeping previous value")
                }
            }
        }
    });
}
