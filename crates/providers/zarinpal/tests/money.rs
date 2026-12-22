//! Payments version 2 on a rial gateway: Zarinpal takes rial only and refuses
//! other currencies, refunds and events loudly. No network: the refusals
//! happen before any request is made.

use karb_core::capability::contract::payments_rial_only_suite;
use karb_provider_zarinpal::Zarinpal;
use std::time::Duration;

#[tokio::test]
async fn zarinpal_is_rial_only() {
    let z = Zarinpal::new(
        "00000000-0000-0000-0000-000000000000".into(),
        "https://gateway.invalid/".parse().unwrap(),
        Duration::from_secs(2),
    )
    .unwrap();
    payments_rial_only_suite(&z).await;
}
