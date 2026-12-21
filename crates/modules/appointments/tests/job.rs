//! The module declares its periodic work as a kernel job.

use karb_core::sdk::testkit::TestSite;
use karb_module_appointments::Appointments;
use std::time::Duration;

#[tokio::test]
async fn the_module_declares_its_due_job() {
    let site = TestSite::new(vec![Box::new(Appointments)]).await;
    let jobs = site.jobs();
    let (module, job) = jobs
        .iter()
        .find(|(_, j)| j.name == "appointments.due")
        .expect("the due job is declared");
    assert_eq!(module, "appointments");
    assert_eq!(job.command, "appointment.run_due");
    assert_eq!(job.every, Duration::from_secs(86_400));
    assert_eq!(job.perms, &["appointment:system"]);
}

/// The owner's low-slots alert keeps its five-minute pace on its own job.
#[tokio::test]
async fn the_low_slots_alert_keeps_its_five_minute_job() {
    let site = TestSite::new(vec![Box::new(Appointments)]).await;
    let jobs = site.jobs();
    let (_, job) = jobs
        .iter()
        .find(|(_, j)| j.name == "appointments.low_slots")
        .expect("the low-slots job is declared");
    assert_eq!(job.command, "appointment.low_slots");
    assert_eq!(job.every, Duration::from_secs(5 * 60));
    assert_eq!(job.perms, &["appointment:system"]);
}
