use ground_core::events::{Bus, Event};

#[tokio::test]
async fn subscriber_receives_event() {
    let bus = Bus::new();
    let mut rx = bus.subscribe();
    bus.emit(Event::SettingsChanged {
        group: "site".into(),
    });
    assert_eq!(
        rx.recv().await.unwrap(),
        Event::SettingsChanged {
            group: "site".into()
        }
    );
}

#[test]
fn emit_without_subscribers_is_ok() {
    let bus = Bus::new();
    bus.emit(Event::SettingsChanged {
        group: "site".into(),
    });
}
