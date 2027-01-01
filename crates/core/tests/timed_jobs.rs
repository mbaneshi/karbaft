//! One bad row doesn't stop a round (F's law of 31 December 2026).
//!
//! A timed job that goes through rows gives each row a write of its own. A row
//! that can't be written is counted and named by its id in the log, the round
//! goes on, and the row takes nobody's place in the next. The database's own
//! error stops the round: it is no bad row. When all rows were bad, the job
//! has failed.
//!
//! So every timed job of every crate stands in [`JOBS`]. A new job without a
//! line fails, and so does a line without its job. A job that goes row by row
//! names its test: the first row broken, the second done. Those that don't
//! keep the law yet are listed too, with what happens today; their number may
//! only fall.

#[path = "support/code_only.rs"]
mod code_only;

use code_only::code_only;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `job: kind | words`.
///
/// - `one work`: nothing in it can be done for one row and fail for another;
///   the words say why.
/// - `row by row`: the words are `file test`, below `crates/`.
/// - `owes`: goes through rows and one bad row stops the others; the words say
///   how. Read in the source on 31 December 2026, not tried.
const JOBS: &str = "
appointments.due: row by row | modules/appointments/tests/pass_goes_on.rs one_odd_booking_takes_nobody_elses_reminder
appointments.low_slots: one work | one alert to the owner
brief.send: one work | one message; an unreadable part costs its own line
charges.retention: owes | one write for up to 500 tenants
crm.notice.feed: row by row | modules/crm/tests/notice_feed.rs an_odd_receiver_takes_nobody_elses_message
crm.pulse: row by row | modules/crm/tests/pulse.rs a_deleted_business_skips_its_row_and_the_rest_still_run
entitlement.expire: owes | one write for all alerts and all modules
fleet.demo_check: row by row | server/tests/fleet_demos.rs one_demo_that_cannot_be_saved_holds_no_other_back
fleet.follow: row by row | server/tests/fleet_jobs.rs one_request_that_cannot_be_saved_holds_no_other_back
fleet.poll: row by row | server/tests/fleet.rs unreachable_host_records_error_keeps_last_ok
inbox.notice: one work | one message with a count
mcp.api_sweep: one work | one statement by age
outbox.delivery: row by row | core/tests/outbox_delivery.rs one_message_nobody_can_answer_for_does_not_keep_the_others_waiting
outbox.send: row by row | core/tests/outbox.rs invalid_recipient_fails_immediately
payment.reconcile: owes | each intent by itself, but the first error ends the round
proactive.scan: row by row | server/tests/proactive.rs an_odd_booking_takes_nobody_elses_card
proposal.sweep: row by row | core/tests/proposal_sweep.rs an_odd_proposal_keeps_no_other_open
shop.order_retention: owes | one write for a batch of orders
subscription.scan: owes | one write for the events of every subscription
wallet.hold.sweep: owes | each hold by itself, but the first error ends the round
work.rules: row by row | server/tests/work_rules.rs an_odd_request_or_task_takes_nobody_elses_task
";

/// How many jobs owe the law. It may only fall.
const OWES: usize = 6;

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The Rust sources below `dir`, but for tests.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" && name != "target" {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// The names of the jobs `code` declares: each `JobDecl { name: "…"`. A
/// declaration whose name can't be read here is an error.
fn declared(code: &str) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for (at, found) in code.match_indices("JobDecl {") {
        let before = code[..at].trim_end();
        // The type itself, and a function that gives one back.
        if before.ends_with("struct") || before.ends_with("->") || before.ends_with("impl") {
            continue;
        }
        let body = &code[at + found.len()..];
        let body = &body[..body.find('}').unwrap_or(body.len())];
        let name = body.split_once("name:").and_then(|(_, rest)| {
            let rest = rest.trim_start().strip_prefix('"')?;
            Some(rest[..rest.find('"')?].to_owned())
        });
        names.push(name.ok_or("a JobDecl without a name written out")?);
    }
    Ok(names)
}

fn table(text: &str) -> BTreeMap<&str, (&str, &str)> {
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (job, rest) = line.split_once(": ").expect(line);
        let (kind, words) = rest.split_once(" | ").expect(line);
        let twice = out.insert(job, (kind, words));
        assert!(twice.is_none(), "{job} stands here twice");
    }
    out
}

/// Whether `source` has `name` as a test that runs.
fn is_test(source: &str, name: &str) -> bool {
    let code = code_only(source, false);
    let Some((before, _)) = code.split_once(&format!("fn {name}(")) else {
        return false;
    };
    let marks = before.rsplit(['}', ';']).next().unwrap_or_default();
    marks.contains("test]") && !marks.contains("ignore")
}

#[test]
fn every_timed_job_says_what_a_bad_row_does() {
    let mut files = Vec::new();
    sources(&crates(), &mut files);
    let mut found = BTreeMap::new();
    for file in files {
        let code = code_only(&std::fs::read_to_string(&file).unwrap(), true);
        for name in declared(&code).unwrap_or_else(|e| panic!("{}: {e}", file.display())) {
            let twice = found.insert(name.clone(), file.clone());
            assert!(twice.is_none(), "two jobs are named {name}");
        }
    }
    let table = table(JOBS);
    let mut wrong = Vec::new();
    for (job, file) in &found {
        if !table.contains_key(job.as_str()) {
            wrong.push(format!(
                "{job} ({}) has no line in JOBS: is it one work, or does it go row by row? \
                 Then name its test: the first row broken, the second done",
                file.display()
            ));
        }
    }
    for (job, (kind, words)) in &table {
        if !found.contains_key(*job) {
            wrong.push(format!("{job}: no such job; take its line out"));
        }
        match *kind {
            "one work" | "owes" => {
                if words.trim().is_empty() {
                    wrong.push(format!("{job}: says no reason"));
                }
            }
            "row by row" => {
                let (file, test) = words.split_once(' ').unwrap_or((words, ""));
                let source = std::fs::read_to_string(crates().join(file)).unwrap_or_default();
                if !is_test(&source, test) {
                    wrong.push(format!("{job}: no test {test:?} runs in {file}"));
                }
            }
            other => wrong.push(format!("{job}: {other:?} is no kind")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_jobs_that_owe_the_law_may_only_get_fewer() {
    let owes = table(JOBS).values().filter(|job| job.0 == "owes").count();
    assert!(
        owes <= OWES,
        "{owes} timed jobs let one bad row stop the others, {OWES} are known: give each row its own write"
    );
    assert_eq!(owes, OWES, "it fell: lower OWES");
}

#[test]
fn the_reader_sees_what_it_must() {
    let of = |code: &str| declared(&code_only(code, true));
    let two = "pub struct JobDecl {\n name: X }\n fn a() -> JobDecl {\n JobDecl {\n name: \"a.b\", every: D } }\n\
               // JobDecl { name: \"no\" }\n const C: JobDecl = JobDecl { name: \"c\" };\n\
               #[cfg(test)]\nmod t { const D: JobDecl = JobDecl { name: \"d\" }; }\n";
    assert_eq!(of(two).unwrap(), ["a.b", "c"]);
    assert!(of("m.job(JobDecl { name: NAME, every: D });").is_err());

    let tests = "#[tokio::test]\nasync fn one() {}\n#[test]\n#[ignore]\nfn two() {}\nfn three() {}\n// fn four(\n";
    let seen = ["one", "two", "three", "four"].map(|name| is_test(tests, name));
    assert_eq!(seen, [true, false, false, false]);
}
