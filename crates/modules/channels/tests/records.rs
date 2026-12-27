use karb_core::sdk::testkit::TestSite;
use karb_module_channels::Channels;
use karb_module_crm::Crm;

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Crm), Box::new(Channels)]).await
}

#[tokio::test]
async fn both_types_are_registered() {
    let s = site().await;
    assert_eq!(s.def("channels_thread").type_, "channels_thread");
    assert_eq!(s.def("channels_message").type_, "channels_message");
}

#[tokio::test]
async fn both_types_keep_180_days() {
    let s = site().await;
    for t in ["channels_thread", "channels_message"] {
        assert_eq!(s.def(t).retention_days, Some(180), "{t}");
    }
}

#[tokio::test]
async fn address_and_body_are_not_agent_readable() {
    let s = site().await;
    let thread = s.def("channels_thread");
    let message = s.def("channels_message");
    assert!(!thread.agent_fields().iter().any(|f| f == "address"));
    assert!(!message.agent_fields().iter().any(|f| f == "body"));
    assert!(thread.agent_fields().iter().any(|f| f == "state"));
    assert!(message.agent_fields().iter().any(|f| f == "origin"));
}
