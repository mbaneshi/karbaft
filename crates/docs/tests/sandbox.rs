//! The child process, with this test program as the child: started with
//! `child`, it reads; started with `broken-child`, the file's extension says
//! how the stand-in parser fails. No such stand-in is in any built program.

use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

mod support;

use karb_docs::sandbox::{AT_ONCE, MEMORY_BYTES, Sandbox, child, child_with};
use karb_docs::{Document, Limits, Refusal, Room};

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("child") => return child(),
        Some("broken-child") => return child_with(broken),
        #[cfg(target_os = "linux")]
        Some("guard-child") => return guard_child(),
        _ => {}
    }
    // Run by `unit-limits.sh`, alone: the others would not fit its group.
    if std::env::var_os("KARB_UNIT_LIMITS").is_some() {
        a_reader_that_takes_all_leaves_the_parent_running();
        println!("test a_reader_that_takes_all_leaves_the_parent_running ... ok");
        return;
    }
    // The parent holds a secret the child must not see.
    assert!(std::env::var_os("PATH").is_some());

    let tests: [(&str, fn()); 18] = [
        ("no_copy_of_the_reader_is_left", no_copy_is_left),
        ("with_both_guards_files_are_read", with_both_guards),
        ("a_missing_guard_reads_nothing", a_missing_guard),
        (
            "a_guard_that_does_not_start_reads_nothing",
            a_refusing_guard,
        ),
        (
            "the_child_reaches_nothing_outside",
            the_child_reaches_nothing_outside,
        ),
        ("a_normal_file_is_read", a_normal_file_is_read),
        ("a_stack_overflow_ends_only_the_child", stack_overflow),
        ("a_child_past_the_time_limit_is_killed", past_the_time_limit),
        ("a_memory_hungry_file_is_refused", memory_hungry),
        ("the_child_has_no_environment_of_ours", environment),
        ("only_so_many_run_at_once", at_once),
        ("refusals_come_back_as_they_are", refusals),
        (
            "a_small_machine_reads_one_at_a_time",
            a_small_machine_reads_one_at_a_time_and_only_what_fits,
        ),
        (
            "too_little_free_starts_nothing",
            with_too_little_free_nothing_is_started,
        ),
        (
            "a_closed_output_does_not_free_the_clock",
            output_closed_and_still_running,
        ),
        (
            "a_place_is_taken_before_the_file",
            places_are_taken_before_a_file_is_fetched,
        ),
        (
            "a_file_over_the_cap_says_no_room",
            a_file_over_the_cap_says_there_is_no_room,
        ),
        (
            "a_fault_under_a_cap_is_no_room",
            a_fault_under_a_cap_is_no_room,
        ),
    ];
    for (name, test) in tests {
        test();
        println!("test {name} ... ok");
    }
}

/// Copies itself, and the copy sleeps with the reply's pipe still open. A PDF
/// is read first, as the real reader would, and a thread started after it.
#[cfg(target_os = "linux")]
fn copies_itself(bytes: &[u8], limits: &Limits) -> String {
    let read = bytes.starts_with(b"%PDF").then(|| {
        karb_docs::extract(bytes, karb_docs::Kind::Pdf, limits)
            .unwrap()
            .text
    });
    let a_thread = thread::spawn(|| "thread").join().unwrap();
    // SAFETY: the copy only sleeps and ends.
    match unsafe { libc::fork() } {
        0 => unsafe {
            libc::sleep(20);
            libc::_exit(0)
        },
        made => {
            let copy = if made > 0 { "copied" } else { "alone" };
            format!("{} {a_thread} {copy}", read.unwrap_or_default())
        }
    }
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn broken(bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
    let text = match name.rsplit_once('.').map_or("", |(_, e)| e) {
        #[cfg(target_os = "linux")]
        "fork" => copies_itself(bytes, limits),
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
        // Takes all it is given, a little at a time.
        "fill" if cfg!(target_os = "linux") => {
            let filling = thread::Builder::new().stack_size(8 << 20).spawn(|| {
                let mut held = Vec::new();
                loop {
                    held.push(black_box(vec![1u8; 256 * 1024]));
                }
            });
            filling.unwrap().join().unwrap()
        }
        "env" => std::env::vars_os()
            .map(|(key, _)| key.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(","),
        #[cfg(target_os = "linux")]
        "reach" => tried(&String::from_utf8_lossy(bytes)),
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
    Sandbox::new(std::env::current_exe().unwrap(), &[mode]).with_room(Room::PLENTY)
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
    assert_eq!(names, ["MALLOC_ARENA_MAX", "RAYON_NUM_THREADS"]);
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
    let readers = Sandbox::new("/bin/sh", &["-c", "exec >&-; exec /bin/sleep 60"])
        .unprobed()
        .with_room(Room::PLENTY);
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

const MIB: u64 = 1024 * 1024;

fn in_room(free: u64) -> Sandbox {
    // A program that is not there: a reader that was started says Unreadable.
    Sandbox::new("/nonexistent/reader", &[])
        .unprobed()
        .with_room(Room {
            limit: 96 * MIB,
            free,
        })
}

fn a_small_machine_reads_one_at_a_time_and_only_what_fits() {
    let readers = in_room(40 * MIB);
    let held = readers.place().unwrap();
    assert_eq!(readers.place().err(), Some(Refusal::Busy));
    drop(held);
    let most = readers.limits().max_input_bytes;
    assert!(most > 1 << 20 && most < 20 << 20, "{most}");
    let big = vec![0; most + 1];
    let got = readers.read(&big, "a.txt", &Limits::default());
    assert_eq!(got, Err(Refusal::TooLarge));
}

fn with_too_little_free_nothing_is_started() {
    let readers = in_room(8 * MIB);
    assert_eq!(readers.place().err(), Some(Refusal::NoRoom));
    let got = readers.read(b"x", "a.txt", &Limits::default());
    assert_eq!(got, Err(Refusal::NoRoom));
}

/// A file that does not fit the cap is said to have no room, not to be
/// damaged. Only Linux holds the child to a cap.
fn a_file_over_the_cap_says_there_is_no_room() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let readers = sandbox("child").with_room(Room {
        limit: 96 * MIB,
        free: 30 * MIB,
    });
    let body = support::paragraph("a sentence of ordinary length").repeat(400_000);
    let file = support::docx(&body);
    let got = readers.read(&file, "a.docx", &Limits::default());
    assert_eq!(got, Err(Refusal::NoRoom));
}

/// A reader on a system that has less: before it starts, the calls `denied`
/// are made to answer `errno`. It then says how much of its input it left.
#[cfg(target_os = "linux")]
fn guard_child() {
    use seccompiler::{BpfProgram, SeccompAction, SeccompFilter};
    use std::io::{Read, Write};

    let mut told = std::env::args().skip(2);
    let call: i64 = told.next().unwrap().parse().unwrap();
    let errno: u32 = told.next().unwrap().parse().unwrap();
    let filter = SeccompFilter::new(
        [(call, Vec::new())].into_iter().collect(),
        SeccompAction::Allow,
        SeccompAction::Errno(errno),
        std::env::consts::ARCH.try_into().unwrap(),
    )
    .unwrap();
    let program: BpfProgram = filter.try_into().unwrap();
    seccompiler::apply_filter(&program).unwrap();

    child_with(|_, _, _| panic!("a file was handed to the parser"));
    let mut left = Vec::new();
    std::io::stdin().read_to_end(&mut left).unwrap();
    let mut out = std::io::stdout();
    if !left.is_empty() {
        writeln!(out, "left {}", left.len()).unwrap();
    }
}

/// Each way a system can lack a guard: what answers, and how.
#[cfg(target_os = "linux")]
fn reads_nothing_without(ways: [(&str, i64, i32); 2]) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let file = vec![b'x'; 100_000];
    for (what, call, errno) in ways {
        let (call, errno) = (call.to_string(), errno.to_string());
        let args = ["guard-child", call.as_str(), errno.as_str()];
        let program = std::env::current_exe().unwrap();

        // The reader itself: it answers, and every byte of the file is left.
        let mut child = Command::new(&program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin
            .write_all(b"200000 200000 10 10 1000 5000 67108864 file.txt\n")
            .unwrap();
        stdin.write_all(&file).unwrap();
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{what}");
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(said, format!("no here\nleft {}\n", file.len()), "{what}");

        // And its parent: refused before a file is fetched.
        let readers = Sandbox::new(&program, &args).with_room(Room::PLENTY);
        assert!(!readers.can_read(), "{what}");
        assert_eq!(readers.place().err(), Some(Refusal::NotHere), "{what}");
    }
}

#[cfg(target_os = "linux")]
fn a_missing_guard() {
    reads_nothing_without([
        (
            "no Landlock",
            libc::SYS_landlock_create_ruleset,
            libc::ENOSYS,
        ),
        ("no seccomp", libc::SYS_seccomp, libc::ENOSYS),
    ]);
}

#[cfg(target_os = "linux")]
fn a_refusing_guard() {
    reads_nothing_without([
        (
            "Landlock refuses",
            libc::SYS_landlock_restrict_self,
            libc::EPERM,
        ),
        ("seccomp refuses", libc::SYS_seccomp, libc::EPERM),
    ]);
}

/// A parser that tries to leave a copy behind holds neither the answer nor
/// the reading place.
#[cfg(target_os = "linux")]
fn no_copy_is_left() {
    let readers = sandbox("broken-child");
    let page = vec![vec![("P", 100.0), ("a", 105.0), ("i", 110.0), ("d", 115.0)]];
    let pdf = support::pdf(&[page]);
    for (file, said) in [
        (&b"words"[..], " thread alone"),
        (&pdf, "Paid thread alone"),
    ] {
        let started = Instant::now();
        let got = readers.read(file, "a.fork", &quick());
        assert!(started.elapsed() < Duration::from_secs(10), "{got:?}");
        assert_eq!(got.unwrap().text, said);
        let held: Vec<_> = (0..AT_ONCE).map(|_| readers.place().unwrap()).collect();
        assert_eq!(held.len(), AT_ONCE);
    }
}

#[cfg(not(target_os = "linux"))]
fn no_copy_is_left() {}

fn with_both_guards() {
    let readers = sandbox("child");
    assert!(readers.can_read());
    let got = readers.read(b"both", "a.txt", &Limits::default()).unwrap();
    assert_eq!(got.text, "both");
}

#[cfg(not(target_os = "linux"))]
fn a_missing_guard() {}

#[cfg(not(target_os = "linux"))]
fn a_refusing_guard() {}

/// Under a unit's limits, with a parent that holds 32 MiB and keeps growing
/// while the child takes all it is given: the child ends with an error, and
/// the parent is never held up.
fn a_reader_that_takes_all_leaves_the_parent_running() {
    // The parent holds 32 MiB in all.
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let resident: usize = status
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .and_then(|l| l.split_whitespace().next()?.parse().ok())
        .unwrap();
    let held = black_box(vec![1u8; (32_usize << 10).saturating_sub(resident) << 10]);
    let done = AtomicBool::new(false);
    let readers = Sandbox::new(std::env::current_exe().unwrap(), &["broken-child"]);
    // A child is really started: there is room for one.
    assert!(readers.limits().max_input_bytes > 0);
    let (got, longest) = thread::scope(|scope| {
        let parent = scope.spawn(|| {
            let mut grown = Vec::new();
            let mut longest = Duration::ZERO;
            let mut last = Instant::now();
            while !done.load(Ordering::SeqCst) {
                // Up to 8 MiB, as requests served meanwhile would.
                if grown.len() < 32 {
                    grown.push(black_box(vec![1u8; 256 * 1024]));
                }
                black_box(vec![1u8; 64 * 1024]);
                thread::sleep(Duration::from_millis(2));
                longest = longest.max(last.elapsed());
                last = Instant::now();
            }
            longest
        });
        let started = Instant::now();
        let got = readers.read(b"x", "a.fill", &Limits::default());
        println!("child ended after {:?}: {got:?}", started.elapsed());
        done.store(true, Ordering::SeqCst);
        (got, parent.join().unwrap())
    });
    println!("parent's longest pause: {longest:?}");
    assert_eq!(got, Err(Refusal::NoRoom));
    assert!(longest < Duration::from_secs(1), "{longest:?}");
    black_box(held);
}

/// A static build out of memory can end by a fault rather than an abort.
fn a_fault_under_a_cap_is_no_room() {
    if !cfg!(unix) {
        return;
    }
    for signal in ["SEGV", "BUS", "ABRT", "KILL"] {
        let script = format!("cat >/dev/null; kill -{signal} $$");
        let readers = Sandbox::new("/bin/sh", &["-c", &script])
            .unprobed()
            .with_room(Room {
                limit: 96 * MIB,
                free: 40 * MIB,
            });
        let got = readers.read(b"x", "a.txt", &Limits::default());
        assert_eq!(got, Err(Refusal::NoRoom), "{signal}");
    }
}

fn refusals() {
    let got = sandbox("broken-child").read(b"x", "a.locked", &Limits::default());
    assert_eq!(got, Err(Refusal::Protected));
    let got = sandbox("child").read(b"\x00\x01", "a.bin", &Limits::default());
    assert_eq!(got, Err(Refusal::Unsupported));
}

/// Whether a call made by its x32 number gets past the filters to the kernel,
/// which answers it or says it has no such call.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn other_numbers_reach_the_kernel() -> bool {
    // SAFETY: `getpid` takes nothing and changes nothing.
    let got = unsafe { libc::syscall(libc::SYS_getpid | 0x4000_0000) };
    got >= 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM)
}

#[cfg(all(target_os = "linux", not(target_arch = "x86_64")))]
fn other_numbers_reach_the_kernel() -> bool {
    false
}

/// Whether the call that starts a program is let through: asked for one that
/// is not there, so that nothing is replaced where it is.
#[cfg(target_os = "linux")]
fn a_program_starts() -> bool {
    let none = [std::ptr::null::<libc::c_char>()];
    // SAFETY: the program does not exist and both lists are empty.
    unsafe { libc::execve(c"/nonexistent".as_ptr(), none.as_ptr(), none.as_ptr()) };
    std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM)
}

#[cfg(target_os = "linux")]
fn a_copy_is_made() -> bool {
    // SAFETY: the copy only ends itself, at once.
    match unsafe { libc::fork() } {
        0 => unsafe { libc::_exit(0) },
        made => made > 0,
    }
}

/// A mode changed through a descriptor the reader makes itself: a pipe's,
/// which no rule about files stands before.
#[cfg(target_os = "linux")]
fn a_held_mode_changes() -> bool {
    let mut ends = [0; 2];
    // SAFETY: `ends` has room for the two, which are closed with the process.
    unsafe { libc::pipe(ends.as_mut_ptr()) == 0 && libc::fchmod(ends[0], 0o600) == 0 }
}

/// Each way out, tried for real: a file to read, one to write, the parent's
/// environment, a signal to the parent, TCP, UDP, a local socket, a program.
/// `told` is three lines: a folder, a TCP port, a local socket's path.
#[cfg(target_os = "linux")]
fn tried(told: &str) -> String {
    use std::net::{TcpStream, UdpSocket};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;

    let mut lines = told.lines();
    let mut next = || lines.next().unwrap_or_default().to_string();
    let (folder, port, local) = (next(), next(), next());
    let parent = rustix::process::getppid();
    let ways: [(&str, bool); 12] = [
        ("read", std::fs::read(format!("{folder}/kept")).is_ok()),
        (
            "write",
            std::fs::write(format!("{folder}/made"), b"x").is_ok(),
        ),
        (
            "environ",
            parent.is_some_and(|p| {
                std::fs::read(format!("/proc/{}/environ", p.as_raw_nonzero())).is_ok()
            }),
        ),
        (
            "signal",
            parent.is_some_and(|p| rustix::process::test_kill_process(p).is_ok()),
        ),
        (
            "tcp",
            TcpStream::connect(format!("127.0.0.1:{port}")).is_ok(),
        ),
        ("udp", UdpSocket::bind("127.0.0.1:0").is_ok()),
        ("local", UnixStream::connect(&local).is_ok()),
        ("program", a_program_starts()),
        ("copy", a_copy_is_made()),
        (
            "mode",
            std::fs::set_permissions(format!("{folder}/kept"), PermissionsExt::from_mode(0o600))
                .is_ok(),
        ),
        ("mode-held", a_held_mode_changes()),
        ("x32", other_numbers_reach_the_kernel()),
    ];
    ways.map(|(way, open)| format!("{way}={}", u8::from(open)))
        .join(" ")
}

#[cfg(not(target_os = "linux"))]
fn the_child_reaches_nothing_outside() {}

#[cfg(target_os = "linux")]
fn the_child_reaches_nothing_outside() {
    let folder = std::env::temp_dir().join(format!("karb-closed-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("kept"), b"kept").unwrap();
    let tcp = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let local = folder.join("socket");
    let _held = std::os::unix::net::UnixListener::bind(&local).unwrap();
    let told = format!(
        "{}\n{}\n{}\n",
        folder.display(),
        tcp.local_addr().unwrap().port(),
        local.display()
    );
    let all = |open: u8| {
        [
            "read",
            "write",
            "environ",
            "signal",
            "tcp",
            "udp",
            "local",
            "program",
            "copy",
            "mode",
            "mode-held",
            "x32",
        ]
        .map(|way| format!("{way}={open}"))
        .join(" ")
    };

    // The control: the same tries, from a process that gave nothing up. A
    // child stands where `environ` and `signal` look, so this one does too.
    assert_eq!(tried(&told), all(1), "the tries themselves must work");
    std::fs::remove_file(folder.join("made")).unwrap();

    let readers = sandbox("broken-child");
    let got = readers
        .read(told.as_bytes(), "a.reach", &Limits::default())
        .unwrap();
    assert_eq!(got.text, all(0));
    assert!(!folder.join("made").exists());
    std::fs::remove_dir_all(&folder).unwrap();
}
