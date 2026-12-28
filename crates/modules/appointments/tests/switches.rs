//! Switch resolution: provider > service > site > engine default.

use karb_module_appointments::model::{LocationMode, Weekday};
use karb_module_appointments::switches::{
    Assignment, BookingSettings, Confirmation, Effective, OwnerAlert, Payment, ProviderSwitches,
    ServiceSwitches, SettingsKey, resolve,
};

fn site() -> BookingSettings {
    BookingSettings {
        key: SettingsKey::Site,
        ..Default::default()
    }
}

#[test]
fn engine_defaults_when_nothing_is_set() {
    let e = resolve(&site(), &ServiceSwitches::default(), None, 30);
    assert!(e.online && e.sms_code && e.any_provider && e.self_cancel && e.reminder);
    assert_eq!(e.confirmation, Confirmation::Auto);
    assert_eq!(e.payment, Payment::None);
    assert_eq!(e.assignment, Assignment::Earliest);
    assert_eq!(e.location_modes, vec![LocationMode::InPerson]);
    assert_eq!((e.buffer_before_min, e.buffer_after_min), (0, 0));
    assert_eq!(e.start_step_min, 30);
    assert_eq!(e.min_notice_min, 120);
    assert_eq!(e.horizon_days, 30);
    assert_eq!(e.hold_min, 10);
    assert_eq!(e.closed_weekdays, vec![Weekday::Fri]);
    assert_eq!(e.cancel_window_hours, 24);
    assert_eq!(e.reminder_hour, 18);
    assert_eq!(e.owner_alert, OwnerAlert::Both);
    assert_eq!((e.max_future_with_code, e.max_future_without_code), (3, 1));
}

#[test]
fn site_beats_engine() {
    let s = BookingSettings {
        sms_code: Some(false),
        min_notice_min: Some(60),
        hold_min: Some(15),
        owner_alert: Some(OwnerAlert::Sms),
        assignment: Some(Assignment::LeastBookedToday),
        ..site()
    };
    let e = resolve(&s, &ServiceSwitches::default(), None, 30);
    assert!(!e.sms_code);
    assert_eq!((e.min_notice_min, e.hold_min), (60, 15));
    assert_eq!(e.owner_alert, OwnerAlert::Sms);
    assert_eq!(e.assignment, Assignment::LeastBookedToday);
}

#[test]
fn service_beats_site() {
    let s = BookingSettings {
        min_notice_min: Some(60),
        confirmation: Some(Confirmation::Auto),
        any_provider: Some(true),
        ..site()
    };
    let sv = ServiceSwitches {
        min_notice_min: Some(30),
        confirmation: Some(Confirmation::StaffApproval),
        any_provider: Some(false),
        payment: Some(Payment::BeforeConfirmation),
        location_modes: Some(vec![LocationMode::Phone, LocationMode::Online]),
        ..Default::default()
    };
    let e = resolve(&s, &sv, None, 30);
    assert_eq!(e.min_notice_min, 30);
    assert_eq!(e.confirmation, Confirmation::StaffApproval);
    assert!(!e.any_provider);
    assert_eq!(e.payment, Payment::BeforeConfirmation);
    assert_eq!(
        e.location_modes,
        vec![LocationMode::Phone, LocationMode::Online]
    );
}

#[test]
fn provider_beats_service_for_buffers_and_online() {
    let sv = ServiceSwitches {
        online: Some(true),
        buffer_before_min: Some(5),
        buffer_after_min: Some(10),
        ..Default::default()
    };
    let p = ProviderSwitches {
        online: Some(false),
        buffer_before_min: Some(15),
        ..Default::default()
    };
    let e = resolve(&site(), &sv, Some(&p), 30);
    assert!(!e.online);
    assert_eq!(e.buffer_before_min, 15);
    assert_eq!(
        e.buffer_after_min, 10,
        "provider left it unset, service wins"
    );
}

#[test]
fn start_step_defaults_to_duration() {
    let e = resolve(&site(), &ServiceSwitches::default(), None, 45);
    assert_eq!(e.start_step_min, 45);
    let sv = ServiceSwitches {
        start_step_min: Some(15),
        ..Default::default()
    };
    assert_eq!(resolve(&site(), &sv, None, 45).start_step_min, 15);
}

#[test]
fn closed_weekdays_from_provider_replace_site() {
    let s = BookingSettings {
        closed_weekdays: Some(vec![Weekday::Fri, Weekday::Thu]),
        ..site()
    };
    let p = ProviderSwitches {
        closed_weekdays: Some(vec![Weekday::Sun]),
        ..Default::default()
    };
    let e = resolve(&s, &ServiceSwitches::default(), Some(&p), 30);
    assert_eq!(e.closed_weekdays, vec![Weekday::Sun]);
    let e2 = resolve(&s, &ServiceSwitches::default(), None, 30);
    assert_eq!(e2.closed_weekdays, vec![Weekday::Fri, Weekday::Thu]);
}

#[test]
fn effective_round_trips_through_json() {
    let e = resolve(&site(), &ServiceSwitches::default(), None, 30);
    let v = serde_json::to_value(&e).unwrap();
    let back: Effective = serde_json::from_value(v).unwrap();
    assert_eq!(back, e);
}

/// The dashboard mirrors the engine's defaults (`ENGINE_DEFAULTS` in
/// `web/dashboard/src/routes/appointments/switchHints.ts`); a vitest compares it with this
/// fixture. `start_step_min` is left out: it follows the service's duration
/// rather than being a constant. Refresh with
/// `UPDATE_FIXTURES=1 cargo test -p karb-module-appointments --test switches`.
#[test]
fn dashboard_engine_defaults_fixture_is_current() {
    let mut v =
        serde_json::to_value(resolve(&site(), &ServiceSwitches::default(), None, 30)).unwrap();
    v.as_object_mut().unwrap().remove("start_step_min");
    let want = serde_json::to_string_pretty(&v).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../web/dashboard/src/routes/appointments/fixtures/engine-defaults.json");
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "{} is stale; run UPDATE_FIXTURES=1 cargo test -p karb-module-appointments --test switches",
        path.display()
    );
}
