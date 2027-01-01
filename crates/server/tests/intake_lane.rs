//! A foreign site tells the inbound intake its own lane. Alone in this file on purpose: a site
//! installs its brand for the whole process, and a foreign site and an Iranian one cannot share one.

use karb_core::{
    capability::{Capabilities, FakeInbound, SecretSet, SiteLane},
    config::{Config, Lane},
};
use karb_server::app::build_app_with;
use karb_server::hooks;
use karb_site::SiteModule;
use std::sync::Arc;

/// Before this the intake was always in the Iranian lane, whatever the configuration said
/// (`set_lane` was called by tests only). A foreign site accepts a foreign provider, and still
/// refuses one of the other lane.
#[tokio::test]
async fn the_intake_takes_its_lane_from_the_site_config() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.lane = Lane::Foreign;
    let (_app, state) = build_app_with(config, vec![Box::new(SiteModule)], Capabilities::default())
        .await
        .unwrap();
    let register = |lane: SiteLane| {
        state.inbound.register(
            Arc::new(FakeInbound { lane }),
            SecretSet::new(vec![b"Abcdefghijklmnopqrstuv-_0123".to_vec()]),
            SecretSet::new(vec![b"s3cret-value".to_vec()]),
            hooks::DEFAULT_BODY_CAP,
        )
    };
    assert!(register(SiteLane::Foreign).is_ok());
    assert!(register(SiteLane::Iran).is_err());
}
