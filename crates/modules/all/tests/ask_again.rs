//! "Send again" asks the module that queued a message whether it may still go:
//! its person may have said no since (`outbox.retry`, `<module>.ask_again`). A
//! module that queues messages and doesn't answer would let every one go without
//! a word, so it has the read or stands here with its reason.
use std::path::Path;

/// Queues messages, and a "no" doesn't stop them. The reason is the owner of the
/// module's to say; these are from reading (session m1, 31 December 2026).
const NO_NEED: [(&str, &str); 2] = [
    (
        "appointments",
        "news of a booking the person made: its confirmation, change, reminder",
    ),
    ("charges", "news of the rent or charge the tenant owes"),
];

fn source(dir: &Path) -> String {
    let mut all = String::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all += &source(&path);
        } else if path.extension().is_some_and(|e| e == "rs") {
            all += &std::fs::read_to_string(&path).unwrap();
        }
    }
    all
}

#[test]
fn a_module_that_queues_messages_says_whether_one_may_go_again() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (mut queue, mut wrong) = (0, Vec::new());
    for entry in std::fs::read_dir(modules).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.join("src").is_dir() {
            continue;
        }
        let id = dir.file_name().unwrap().to_str().unwrap().to_owned();
        let source = source(&dir.join("src"));
        let queues = source.contains("outbox::enqueue(");
        let answers = source.contains(&format!("\"{id}.ask_again\""));
        let listed = NO_NEED.iter().any(|(m, _)| *m == id);
        queue += usize::from(queues);
        if queues && answers == listed {
            wrong.push(format!(
                "{id}: a read {id}.ask_again, or a reason here, and not both"
            ));
        }
        if listed && !queues {
            wrong.push(format!(
                "{id}: queues nothing any more, take it off the list"
            ));
        }
    }
    assert!(queue >= 3, "looked in the wrong place: {queue}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
