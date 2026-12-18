//! The journeys module on the SDK test kit.

use karb_core::sdk::testkit::TestSite as Site;
use karb_module_journeys::Journeys;

#[tokio::test]
async fn boots_with_no_data() {
    let _site = Site::new(vec![Box::new(Journeys)]).await;
}
