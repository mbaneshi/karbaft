//! A column is no stricter than what is written to it (F's law of 31 December
//! 2026). A declared side table refuses a value that is not of its column's
//! kind, and with it the whole write. Where the value comes from a record's
//! field, the field's schema has to promise as much: else a value the form
//! takes today fails a write that has nothing to do with it (a booking's room
//! was free text and its column an id: one such row stopped the hourly pass).
//!
//! So every column of every `SideTable` stands in [`SOURCES`] with where its
//! values come from. A new column without a line fails, and so does a line
//! without its column. The field is not made stricter and the column is not
//! made free text to pass: give the column the field's real size, leave an
//! optional column empty, or, for a key, skip and count that one row.
//!
//! This sees today's schema, not a row of three years ago.
#![cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    not(feature = "cad"),
    not(feature = "mcp")
))]

#[path = "../../../core/tests/support/code_only.rs"]
mod code_only;

use code_only::code_only;
use karb_core::testkit::TestSite;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `table.column: source`, several with ` + `.
///
/// - `kernel`: a record's id, the clock, the actor, the outbox's number.
/// - `program`: made or counted by this program's own code, no one's input.
/// - `field TYPE.FIELD`: held against that field's schema below. With a `?`
///   behind it: an empty field writes no row.
/// - `door FILE "CODE"`: from outside, and refused there by that code before
///   it reaches the table. Whoever changes the code changes this line.
const SOURCES: &str = r#"
appointments_hold_code.booking_id: kernel
appointments_hold_code.code_hash: program
appointments_hold_code.attempts: program
appointments_job_at.key: kernel
appointments_job_at.run_at: program
appointments_job_at.job_id: kernel
appointments_occupancy.calendar_id: field booking.provider? + field booking.unit_ids
appointments_occupancy.cell_start: program
appointments_occupancy.booking_id: kernel
appointments_occupancy.kind: program
appointments_occupancy.expires_at: program
appointments_slot_alert.day: program
appointments_slot_alert.sent_at: kernel
charges_reminder.tenant_id: kernel
charges_reminder.lease_id: kernel
charges_reminder.by_user: door core/src/staff.rs "username.chars().count() > MAX_USERNAME"
charges_reminder.at: kernel
content_plan.id: kernel
fleet_host_report.host_id: door core/src/config.rs "id must be 1 to 100 characters, no spaces" + door modules/fleet/src/settings.rs "!valid_host_id(&h.id)"
fleet_host_report.received_at: program
fleet_host_report.ok: program
fleet_host_report.error: program
fleet_host_report.report_json: door providers/fleet_http/src/lib.rs "push_capped(&mut body, &chunk, BODY_LIMIT)" + door server/src/fleet/checkin.rs "to_bytes(body, MAX_CHECKIN_BODY)"
fleet_host_report.last_ok_at: program
fleet_site_day.host_id: door core/src/config.rs "id must be 1 to 100 characters, no spaces" + door modules/fleet/src/settings.rs "!valid_host_id(&h.id)"
fleet_site_day.site: door modules/fleet/src/usage.rs "!fits_key(&site.site)"
fleet_site_day.day: program
fleet_site_day.line_json: door modules/fleet/src/usage.rs "line.len() > LINE_MAX"
content_plan.post_id: kernel
content_plan.channel: program
content_plan.day: program
content_plan.created_by: kernel
content_plan.created_at: kernel
crm_notice_to.notice_id: door modules/crm/src/notice.rs "input.key.is_empty() || input.key.len() > 64"
crm_notice_to.business_id: kernel
crm_notice_to.channel: program
crm_notice_to.state: program
crm_notice_to.why: program
crm_notice_to.outbox_id: kernel
crm_notice_price.one: program
crm_notice_price.sms_part_rial: door modules/crm/src/notice.rs "return Err(invalid("sms_part_rial""
crm_offer_seen.offer: program
crm_offer_seen.opened_at: kernel
crm_offer_seen.nudged_at: kernel
crm_outreach_draft_guard.id: kernel
crm_outreach_draft_guard.undecided: program
crm_outreach_followup.id: kernel
crm_outreach_followup.reason: program
crm_outreach_followup_opportunity.id: kernel
crm_outreach_followup_opportunity.opportunity: field crm_outreach_draft.opportunity
crm_stage_change.opportunity_id: kernel
crm_stage_change.from_stage: program
crm_stage_change.to_stage: field crm_opportunity.stage
crm_stage_change.at: kernel
crm_stage_change.actor: kernel
crm_stage_change.actor_kind: kernel
crm_stage_seen.opportunity_id: kernel
crm_stage_seen.stage: field crm_opportunity.stage
leads_follow_up.lead: kernel
leads_follow_up.asked_at: kernel
leads_follow_up.sent_at: kernel
licenses_check.answered_by: door modules/licenses/src/import.rs "check(&input)?"
licenses_check.is_base_kit: program
licenses_check.label: door modules/licenses/src/import.rs "check(&input)?"
licenses_check.license_count: program
licenses_check.offline: program
licenses_family.id: door modules/licenses/src/import.rs "check(&input)?"
licenses_family.sample_title: door modules/licenses/src/import.rs "check(&input)?"
licenses_family.size: program
licenses_finder.issue_working_days: program
licenses_finder.issuer_n: program
licenses_finder.license_id: door modules/licenses/src/import.rs "l.id.is_empty() || !plain"
licenses_finder.offline_check_count: program
licenses_finder.requirement_count: program
licenses_finder.tags_n: program
licenses_finder.title_n: program
licenses_item.amount: door modules/licenses/src/import.rs "check(&input)?"
licenses_item.description: door modules/licenses/src/import.rs "check(&input)?"
licenses_item.kind: door modules/licenses/src/import.rs "!KINDS.contains(&it.kind.as_str())"
licenses_item.label: door modules/licenses/src/import.rs "check(&input)?"
licenses_item.license_id: door modules/licenses/src/import.rs "l.id.is_empty() || !plain"
licenses_item.seq: door modules/licenses/src/import.rs "check(&input)?"
licenses_item_meta.answered_by: door modules/licenses/src/import.rs "check(&input)?"
licenses_item_meta.gateway: door modules/licenses/src/import.rs "check(&input)?"
licenses_item_meta.kind: door modules/licenses/src/import.rs "!KINDS.contains(&it.kind.as_str())"
licenses_item_meta.license_id: door modules/licenses/src/import.rs "l.id.is_empty() || !plain"
licenses_item_meta.mode: door modules/licenses/src/import.rs "check(&input)?"
licenses_item_meta.seq: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.code: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.guide: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.id: door modules/licenses/src/import.rs "l.id.is_empty() || !plain"
licenses_license.introduction: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.issue_duration: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.issuer: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.official_title: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.receive_method: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.retrieved_at: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.sector: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.source_url: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.title: door modules/licenses/src/import.rs "check(&input)?"
licenses_license.validity: door modules/licenses/src/import.rs "check(&input)?"
licenses_license_meta.family_id: program
licenses_license_meta.for_company: program
licenses_license_meta.for_foreign: program
licenses_license_meta.for_person: program
licenses_license_meta.license_id: door modules/licenses/src/import.rs "l.id.is_empty() || !plain"
licenses_license_meta.receiver_types: door modules/licenses/src/import.rs "check(&input)?"
licenses_sector.name: door modules/licenses/src/import.rs "check(&input)?"
licenses_sector.slug: door modules/licenses/src/import.rs "check(&input)?"
mcp_api_grant.key_id: kernel
mcp_api_grant.name: door modules/mcp/src/lib.rs "(3..=96).contains(&n.len())"
mcp_api_idempotency.key_id: kernel
mcp_api_idempotency.idempotency_key: door modules/mcp/src/http.rs "(1..=200).contains(&key.len())"
mcp_api_idempotency.request_hash: program
mcp_api_idempotency.proposal_id: kernel
mcp_api_idempotency.created_at: kernel
mcp_api_request.proposal_id: kernel
mcp_api_request.key_id: kernel
mcp_api_request.command: program
mcp_key_used.key_id: kernel
mcp_key_used.at: kernel
mcp_key_unpublished.key_id: kernel
shop_claim_noted.claim: kernel
"#;

/// A column's kind as its declaration says it.
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Id,
    Moment,
    Day,
    Number,
    Flag,
    Word(Vec<String>),
    Hash,
    Machine(usize),
}

#[derive(Debug, PartialEq)]
struct Declared {
    kind: Kind,
    /// May the column stay empty?
    optional: bool,
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sources_in(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" && name != "target" {
                sources_in(&path, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

/// What stands between the bracket `text` begins with and its partner, and
/// what follows it. Brackets inside a string don't count.
fn bracket(text: &str) -> (&str, &str) {
    let (mut deep, mut quoted) = (0, false);
    for (at, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => deep += 1,
            ')' | ']' | '}' if !quoted => {
                deep -= 1;
                if deep == 0 {
                    return (&text[1..at], &text[at + 1..]);
                }
            }
            _ => {}
        }
    }
    panic!("a bracket that doesn't close: {text:.60}");
}

/// The kind `said` names: written out, or by a `const`, a `let` or a `fn` of
/// the same file. `None`: this test can't read it.
fn kind(said: &str, code: &str) -> Option<Kind> {
    let said = said.trim().trim_end_matches(',').trim();
    if let Some(name) = said.strip_prefix("Column::") {
        let words = |rest: &str| {
            let quoted = rest.split('"').skip(1).step_by(2);
            quoted.map(str::to_owned).collect::<Vec<_>>()
        };
        return Some(match name {
            "Id" => Kind::Id,
            "Moment" => Kind::Moment,
            "Day" => Kind::Day,
            "Number" => Kind::Number,
            "Flag" => Kind::Flag,
            "Hash" => Kind::Hash,
            _ if name.starts_with("Word(&[") => Kind::Word(words(name)),
            _ => {
                let max = name.strip_prefix("Machine")?.split_once("max:")?.1;
                let max = max.split([',', '}']).next()?.trim().replace('_', "");
                Kind::Machine(match max.as_str() {
                    "usize::MAX" => usize::MAX,
                    number => number.parse().ok()?,
                })
            }
        });
    }
    let (name, given) = match said.split_once('(') {
        Some((name, rest)) => (name, rest.trim_end_matches(')').trim()),
        None => (said, ""),
    };
    let made = ["const ", "let ", "fn "].iter().find_map(|word| {
        let made = format!("{word}{name}");
        let starts = code.match_indices(&made);
        starts
            .map(|(at, found)| &code[at + found.len()..])
            .find(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })?;
    let body = &made[made.find("Column::")?..];
    let end = match body.find(['{', '(', ',', ';', '}', '\n']) {
        Some(at) if matches!(&body[at..=at], "{" | "(") => {
            body.len() - bracket(&body[at..]).1.len()
        }
        Some(at) => at,
        None => body.len(),
    };
    // `|max| Column::Machine { max, .. }`: the size stands at the call.
    let said = body[..end].trim();
    let said = match said.split_once("max,") {
        Some((before, after)) if !given.is_empty() => format!("{before}max: {given},{after}"),
        _ => said.to_owned(),
    };
    said.starts_with("Column::").then(|| kind(&said, code))?
}

/// Every declared column in `code`, as `table.column`.
fn declared(code: &str) -> BTreeMap<String, Declared> {
    let mut out = BTreeMap::new();
    for part in code.split("SideTable::new").skip(1) {
        let (name, mut rest) = bracket(part);
        let table = name.trim().trim_matches('"');
        // One call after another, as long as the chain goes on.
        while let Some(call) = rest.trim_start().strip_prefix('.') {
            let (method, _) = call.split_once('(').unwrap();
            let (given, after) = bracket(&call[method.len()..]);
            rest = after;
            if !["key", "required", "optional"].contains(&method) {
                continue;
            }
            let (column, said) = given.split_once(',').unwrap();
            let column = format!("{table}.{}", column.trim().trim_matches('"'));
            let kind = kind(said, code);
            let kind = kind.unwrap_or_else(|| {
                panic!("{column}: write its kind out, this test can't read {said:?}")
            });
            let optional = method == "optional";
            out.insert(column, Declared { kind, optional });
        }
    }
    out
}

fn all_declared() -> BTreeMap<String, Declared> {
    let mut files = Vec::new();
    // The kernel's own code names no module's table.
    for entry in std::fs::read_dir(crates()).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() && !path.ends_with("core") {
            sources_in(&path, &mut files);
        }
    }
    let texts = files
        .iter()
        .map(|file| std::fs::read_to_string(file).unwrap());
    let with = texts.filter(|text| text.contains("SideTable::new"));
    with.flat_map(|text| declared(&code_only(&text, true)))
        .collect()
}

/// Whether every value `schema` lets in is one the column takes; `if_any`: an
/// empty one is never written.
fn fits(column: &Declared, schema: &Value, if_any: bool) -> Result<(), String> {
    if let Some(any) = schema["anyOf"].as_array() {
        return any.iter().try_for_each(|one| fits(column, one, if_any));
    }
    let types: Vec<&str> = match &schema["type"] {
        Value::String(one) => vec![one],
        Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    if types.contains(&"array") {
        return fits(column, &schema["items"], if_any);
    }
    if types.contains(&"null") && !column.optional && !if_any {
        return Err("the field may be empty, the column may not".into());
    }
    if types == ["null"] {
        return Ok(());
    }
    // An id the kernel gave, and has looked up.
    let is_id = schema["x-ref"].is_string();
    let words = schema["enum"].as_array().map(|words| {
        let words = words.iter().filter_map(Value::as_str);
        words.map(str::to_owned).collect::<Vec<_>>()
    });
    // A letter takes up to four bytes; the column counts bytes.
    let longest = match (&words, schema["maxLength"].as_u64()) {
        (Some(words), _) => words.iter().map(String::len).max(),
        (None, Some(letters)) => usize::try_from(letters).ok().map(|n| n * 4),
        (None, None) => is_id.then_some(100),
    };
    let token = |w: &String| !w.is_empty() && !w.contains(char::is_whitespace);
    let one_word = is_id || words.as_ref().is_some_and(|w| w.iter().all(token));
    let within = |max: usize| longest.is_some_and(|n| n <= max) || max == usize::MAX;
    match &column.kind {
        Kind::Machine(max) if within(*max) => Ok(()),
        Kind::Machine(max) => Err(format!("the field may be longer than {max} bytes")),
        Kind::Id if one_word && within(100) => Ok(()),
        Kind::Hash if one_word && within(128) => Ok(()),
        Kind::Id | Kind::Hash => Err("the field may be empty, long or hold a space".into()),
        Kind::Word(takes) => match words {
            Some(words) if words.iter().all(|w| takes.contains(w)) => Ok(()),
            Some(words) => Err(format!("of {words:?} the column takes only {takes:?}")),
            None => Err("the field is no list of words".into()),
        },
        Kind::Number if types == ["integer"] => Ok(()),
        Kind::Flag if types == ["boolean"] => Ok(()),
        Kind::Number | Kind::Flag => Err("the field is no whole number or no yes and no".into()),
        // A schema's pattern lets in the 45th of a month.
        Kind::Moment | Kind::Day => {
            Err("a schema can't promise a day: let the program write it, or a door".into())
        }
    }
}

fn source_problem(column: &Declared, source: &str, site: &TestSite) -> Option<String> {
    let (word, rest) = source.split_once(' ').unwrap_or((source, ""));
    match word {
        "kernel" | "program" if rest.is_empty() => None,
        "field" => {
            let (type_, field) = rest.split_once('.')?;
            let (field, if_any) = match field.strip_suffix('?') {
                Some(field) => (field, true),
                None => (field, false),
            };
            let schema = &site.def(type_).schema["properties"][field];
            if schema.is_null() {
                return Some(format!("{type_} has no field {field}"));
            }
            fits(column, schema, if_any).err()
        }
        "door" => {
            let (file, code) = rest.split_once(' ')?;
            let text = std::fs::read_to_string(crates().join(file)).unwrap_or_default();
            let code = code.trim_matches('"');
            let there = code_only(&text, true).contains(code);
            (!there).then(|| format!("{file} doesn't hold {code:?} any more: who refuses it now?"))
        }
        _ => Some(format!("{source:?} is no source")),
    }
}

#[tokio::test]
async fn no_column_is_stricter_than_its_source() {
    let site = TestSite::new(karb_modules::all()).await;
    let columns = all_declared();
    let lines = SOURCES.lines().filter(|line| !line.is_empty());
    let said: BTreeMap<&str, &str> = lines.map(|line| line.split_once(": ").unwrap()).collect();
    let mut wrong = Vec::new();
    for (name, column) in &columns {
        let Some(sources) = said.get(name.as_str()) else {
            wrong.push(format!(
                "{name}: no line in SOURCES: where do its values come from?"
            ));
            continue;
        };
        for source in sources.split(" + ") {
            if let Some(why) = source_problem(column, source, &site) {
                wrong.push(format!("{name}: {:?}, from {source}: {why}", column.kind));
            }
        }
    }
    for name in said.keys().filter(|name| !columns.contains_key(**name)) {
        wrong.push(format!("{name}: a line in SOURCES and no such column"));
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The fault that made the law, and one of each kind beside it.
#[test]
fn a_stricter_column_is_seen() {
    let fits = |column: &Declared, schema: &Value| fits(column, schema, false);
    let is = |kind| Declared {
        kind,
        optional: false,
    };
    let rooms = json!({"type": "array", "items": {"type": "string"}});
    assert!(fits(&is(Kind::Id), &rooms).is_err());
    assert!(fits(&is(Kind::Machine(400)), &rooms).is_err());
    assert!(fits(&is(Kind::Machine(usize::MAX)), &rooms).is_ok());

    let provider = json!({"type": ["string", "null"], "x-ref": "provider"});
    assert!(fits(&is(Kind::Id), &provider).is_err(), "may be empty");
    let maybe = Declared {
        kind: Kind::Id,
        optional: true,
    };
    assert!(fits(&maybe, &provider).is_ok());
    assert!(self::fits(&is(Kind::Id), &provider, true).is_ok(), "no row");

    let forty = json!({"type": "string", "maxLength": 40});
    assert!(fits(&is(Kind::Machine(160)), &forty).is_ok());
    assert!(fits(&is(Kind::Machine(159)), &forty).is_err(), "bytes");
    assert!(fits(&is(Kind::Id), &forty).is_err(), "a space");

    let states = json!({"type": "string", "enum": ["new", "won"]});
    let word = |w: &[&str]| is(Kind::Word(w.iter().map(|w| (*w).to_owned()).collect()));
    assert!(fits(&word(&["new", "won", "lost"]), &states).is_ok());
    assert!(fits(&word(&["new"]), &states).is_err());
    assert!(
        fits(
            &is(Kind::Day),
            &json!({"type": "string", "pattern": "^\\d{4}$"})
        )
        .is_err()
    );
    assert!(fits(&is(Kind::Number), &json!({"type": "integer"})).is_ok());
    assert!(fits(&is(Kind::Number), &json!({"type": "number"})).is_err());
}

/// The reader of the declarations: every way a kind is written today.
#[test]
fn a_declaration_is_read_as_it_is_written() {
    let code = r#"
        const PLACE: Column = Column::Machine { max: usize::MAX, made_by: "a, (b" };
        fn t() -> SideTable {
            let word = |max| Column::Machine { max, made_by: "it" };
            SideTable::new("a_b")
                .key("one", Column::Id)
                .key("two", PLACE)
                .required("three", word(16))
                .optional("four", Column::Word(&["x", "y"]),)
                .required("five", Column::Machine { max: 1_000, made_by: "z" })
                .unique(&["one", "three"])
                .goes_with(T::TYPE)
        }"#;
    let read = declared(code);
    let kinds: Vec<_> = read.iter().map(|(n, d)| (n.as_str(), &d.kind)).collect();
    let words = Kind::Word(vec!["x".into(), "y".into()]);
    assert_eq!(
        kinds,
        [
            ("a_b.five", &Kind::Machine(1000)),
            ("a_b.four", &words),
            ("a_b.one", &Kind::Id),
            ("a_b.three", &Kind::Machine(16)),
            ("a_b.two", &Kind::Machine(usize::MAX)),
        ]
    );
    assert!(read["a_b.four"].optional && !read["a_b.one"].optional);
}
