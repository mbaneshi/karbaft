//! Payments version 2 on a rial gateway: Zibal takes rial only and refuses
//! other currencies, refunds and events loudly. No network: the refusals
//! happen before any request is made.

use karb_core::capability::contract::payments_rial_only_suite;
use karb_provider_zibal::{SANDBOX_MERCHANT, Zibal, default_api_base};
use std::time::Duration;

#[tokio::test]
async fn zibal_is_rial_only() {
    let z = Zibal::new(
        SANDBOX_MERCHANT.into(),
        default_api_base(),
        Duration::from_secs(2),
    )
    .unwrap();
    payments_rial_only_suite(&z).await;
}
