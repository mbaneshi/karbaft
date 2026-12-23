//! The child process, with this test program as the child: started with
//! `child`, it reads; started with `broken-child`, the file's extension says
//! how the stand-in parser fails. No such stand-in is in any built program.

use std::hint::black_box;
use std::thread;
use std::time::{Duration, Instant};

use karb_docs::sandbox::{AT_ONCE, MEMORY_BYTES, Sandbox, child, child_with};
use karb_docs::{Document, Limits, Refusal};

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("child") => return child(),
        Some("broken-child") => return child_with(broken),
        _ => {}
    }
    // The parent holds a secret the child must not see.
    assert!(std::env::var_os("PATH").is_some());

    let tests: [(&str, fn()); 9] = [
        ("a_normal_file_is_read", a_normal_file_is_read),
        ("a_stack_overflow_ends_only_the_child", stack_overflow),
        ("a_child_past_the_time_limit_is_killed", past_the_time_limit),
        ("a_memory_hungry_file_is_refused", memory_hungry),
        ("the_child_has_no_environment_of_ours", environment),
        ("only_so_many_run_at_once", at_once),
        ("refusals_come_back_as_they_are", refusals),
        (
            "a_closed_output_does_not_free_the_clock",
            output_closed_and_still_running,
        ),
        (
            "a_place_is_taken_before_the_file",
            places_are_taken_before_a_file_is_fetched,
        ),
    ];
    for (name, test) in tests {
        test();
        println!("test {name} ... ok");
    }
}

fn broken(_: &[u8], name: &str, _: &Limits) -> Result<Document, Refusal> {
    let text = match name.rsplit_once('.').map_or("", |(_, e)| e) {
        "overflow" => deeper(0).to_string(),
        "sleep" => {
            thread::sleep(Duration::from_secs(60));
            String::new()
        }
        // Only where there is a cap: elsewhere this would really be taken.
        "eat" if cfg!(target_os = "linux") => {
            black_box(vec![1u8; MEMORY_BYTES as usize + 1]);
            "the cap did not hold".into()
        }
        "env" => std::env::vars_os()
            .map(|(key, _)| key.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(","),
        _ => return Err(Refusal::Protected),
    };
    Ok(Document {
        text,
        truncated: false,
        pages: None,
        notes: Vec::new(),
    })
}

#[allow(unconditional_recursion)]
fn deeper(n: u64) -> u64 {
    let frame = black_box([n; 512]);
    deeper(n + 1) + frame[0]
}

fn sandbox(mode: &str) -> Sandbox {
    Sandbox::new(std::env::current_exe().unwrap(), &[mode])
}

fn quick() -> Limits {
    Limits {
        max_time: Duration::from_secs(1),
        ..Limits::default()
    }
}

fn a_normal_file_is_read() {
    let got = sandbox("child")
        .read("سلام\ndone".as_bytes(), "a.txt", &Limits::default())
        .unwrap();
    assert_eq!(got.text, "سلام\ndone");
    assert!(!got.truncated);
    let short = Limits {
        max_output_chars: 2,
        ..Limits::default()
    };
    let got = sandbox("child").read(b"abcd", "a.txt", &short).unwrap();
    assert_eq!((got.text.as_str(), got.truncated), ("ab", true));
}

fn stack_overflow() {
    let readers = sandbox("broken-child");
    let got = readers.read(b"x", "a.overflow", &Limits::default());
    assert_eq!(got, Err(Refusal::Unreadable));
    // The parent goes on, and the place was given back.
    for _ in 0..=AT_ONCE {
        let got = readers.read(b"x", "a.env", &Limits::default());
        assert!(got.is_ok(), "{got:?}");
    }
}

fn past_the_time_limit() {
    let started = Instant::now();
    let got = sandbox("broken-child").read(b"x", "a.sleep", &quick());
    assert_eq!(got, Err(Refusal::TooSlow));
    assert!(started.elapsed() < Duration::from_secs(20));
}

fn memory_hungry() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let got = sandbox("broken-child").read(b"x", "a.eat", &Limits::default());
    assert_eq!(got, Err(Refusal::Unreadable));
}

fn environment() {
    let got = sandbox("broken-child")
        .read(b"x", "a.env", &Limits::default())
        .unwrap();
    // macOS adds its own locale variable to every process.
    let names: Vec<&str> = got
        .text
        .split(',')
        .filter(|n| !n.starts_with("__CF"))
        .collect();
    assert_eq!(names, ["MALLOC_ARENA_MAX"]);
}

fn at_once() {
    let readers = sandbox("broken-child");
    let slow = Limits {
        max_time: Duration::from_secs(3),
        ..Limits::default()
    };
    thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| readers.read(b"x", "a.sleep", &slow));
        }
        thread::sleep(Duration::from_secs(1));
        let got = readers.read(b"x", "a.env", &slow);
        assert_eq!(got, Err(Refusal::Busy));
    });
    assert!(readers.read(b"x", "a.env", &slow).is_ok());
}

/// A child that says it is done and stays is not waited for past its time.
fn output_closed_and_still_running() {
    if !cfg!(unix) {
        return;
    }
    let readers = Sandbox::new("/bin/sh", &["-c", "exec >&-; exec /bin/sleep 60"]);
    let started = Instant::now();
    let got = readers.read(b"x", "a.txt", &quick());
    assert_eq!(got, Err(Refusal::TooSlow));
    assert!(started.elapsed() < Duration::from_secs(20));
}

fn places_are_taken_before_a_file_is_fetched() {
    let readers = sandbox("child");
    let held: Vec<_> = (0..AT_ONCE).map(|_| readers.place().unwrap()).collect();
    assert_eq!(readers.place().err(), Some(Refusal::Busy));
    drop(held);
    let place = readers.place().unwrap();
    let got = place.read(b"abc", "a.txt", &Limits::default()).unwrap();
    assert_eq!(got.text, "abc");
}

fn refusals() {
    let got = sandbox("broken-child").read(b"x", "a.locked", &Limits::default());
    assert_eq!(got, Err(Refusal::Protected));
    let got = sandbox("child").read(b"\x00\x01", "a.bin", &Limits::default());
    assert_eq!(got, Err(Refusal::Unsupported));
}
