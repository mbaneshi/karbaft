//! `karb read-document`, the hidden child that reads uploaded documents.

#[path = "../../docs/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use karb_docs::sandbox::{CHILD_COMMAND, Sandbox};
use karb_docs::{Limits, Refusal};

fn readers() -> Sandbox {
    Sandbox::new(assert_cmd::cargo::cargo_bin("karb"), &[CHILD_COMMAND])
}

#[test]
fn a_pdf_is_read_by_the_karb_program_and_a_broken_one_is_one_sentence() {
    let readers = readers();
    let file = support::pdf(&[vec![vec![
        ("P", 100.0),
        ("a", 105.0),
        ("i", 110.0),
        ("d", 115.0),
    ]]]);
    let got = readers.read(&file, "bill.pdf", &Limits::default()).unwrap();
    assert_eq!(got.text, "Paid");

    let got = readers.read(b"%PDF-1.5\nnot really", "a.pdf", &Limits::default());
    assert_eq!(got, Err(Refusal::Unreadable));
    assert!(readers.read(&file, "bill.pdf", &Limits::default()).is_ok());
}

#[test]
fn the_child_writes_no_log_line_and_is_not_in_the_help() {
    let output = Command::cargo_bin("karb")
        .unwrap()
        .arg(CHILD_COMMAND)
        .env("RUST_LOG", "trace")
        .write_stdin("1000 1000 10 10 1000 5000 67108864 file.pdf\n%PDF-1.5\nsecret words")
        .assert()
        .success();
    let output = output.get_output();
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, b"no unreadable -\n");

    let help = Command::cargo_bin("karb")
        .unwrap()
        .arg("--help")
        .assert()
        .success();
    assert!(!String::from_utf8_lossy(&help.get_output().stdout).contains(CHILD_COMMAND));
}
