//! `karb contract export` and `karb contract check` (target architecture,
//! part 1): the export is the same on every run, names what a shell needs,
//! and the check fails when an older client would lose something.

use assert_cmd::Command;
use serde_json::{Value, json};

fn karb() -> Command {
    Command::cargo_bin("karb").unwrap()
}

fn export() -> Value {
    let out = karb().args(["contract", "export"]).output().unwrap();
    assert!(out.status.success(), "export failed: {out:?}");
    serde_json::from_slice(&out.stdout).expect("the export is JSON")
}

fn names<'a>(doc: &'a Value, section: &str, id: &str) -> Vec<&'a str> {
    let all = doc[section].as_array().expect("a list").iter();
    all.map(|v| v[id].as_str().expect("a name")).collect()
}

#[test]
fn the_export_is_stable_and_names_commands_records_and_views() {
    let doc = export();
    assert_eq!(doc, export(), "two runs give the same document");
    assert_eq!(doc["format"], json!(1));
    assert!(doc["karb"].as_str().is_some_and(|v| !v.is_empty()));

    let commands = names(&doc, "commands", "name");
    assert!(commands.contains(&"modules.set_enabled"));
    assert!(commands.contains(&"settings.update"));
    let mut sorted = commands.clone();
    sorted.sort_unstable();
    assert_eq!(commands, sorted, "commands are in name order");
    for c in doc["commands"].as_array().unwrap() {
        assert!(c["input_schema"].is_object(), "{} has a schema", c["name"]);
        assert!(
            c["permission"].is_string(),
            "{} has a permission",
            c["name"]
        );
    }

    let records = names(&doc, "records", "type");
    assert!(records.contains(&"page"));
    let page = &doc["records"][records.iter().position(|t| *t == "page").unwrap()];
    assert!(page["schema"]["properties"].is_object());
    assert!(page["module"].is_string());

    assert!(names(&doc, "settings", "group").contains(&"site"));
    assert!(names(&doc, "sources", "name").contains(&"site.posts"));
    assert!(!names(&doc, "views", "type").is_empty());
    // Nothing of one site: no on/off state of a module.
    assert!(doc.get("modules").is_none());
}

#[test]
fn the_check_passes_against_itself_and_fails_when_something_is_lost() {
    let dir = tempfile::tempdir().unwrap();
    let same = dir.path().join("same.json");
    karb()
        .args(["contract", "export", "--out"])
        .arg(&same)
        .assert()
        .success();
    karb()
        .args(["contract", "check", "--against"])
        .arg(&same)
        .assert()
        .success();

    // An older contract that had one more command and one more page field.
    let mut older: Value = serde_json::from_slice(&std::fs::read(&same).unwrap()).unwrap();
    older["commands"].as_array_mut().unwrap().push(
        json!({"name": "zz.gone", "autonomy": "ask", "visitor": false,
                     "input_schema": {"properties": {}}}),
    );
    let page = older["records"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["type"] == "page")
        .unwrap();
    page["schema"]["properties"]["old_field"] = json!({"type": "string"});
    let older_file = dir.path().join("older.json");
    std::fs::write(&older_file, older.to_string()).unwrap();

    let out = karb()
        .args(["contract", "check", "--against"])
        .arg(&older_file)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let lines = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        lines.lines().collect::<Vec<_>>(),
        [
            "command zz.gone removed",
            "record page: field old_field removed"
        ]
    );
}
