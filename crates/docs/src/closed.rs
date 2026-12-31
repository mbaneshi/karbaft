//! What the reader gives up before it looks at a byte of the file: the file
//! system, the network, starting programs and reaching other processes. Two
//! guards do it, Landlock (files) and seccomp (system calls), on Linux x86_64
//! and aarch64. Without both, nothing is read; no setting changes that.
//! Landlock is the newer: Linux 5.13, built in and switched on.

/// Whether a build may read with no guard at all: a development build on
/// macOS, which has neither, and nothing else.
const fn may_read_unguarded(macos: bool, development: bool) -> bool {
    macos && development
}

const UNGUARDED: bool = may_read_unguarded(cfg!(target_os = "macos"), cfg!(debug_assertions));

// A release build that could read unguarded does not compile.
const _: () = assert!(cfg!(debug_assertions) || !UNGUARDED);

/// Shuts the calling thread, and every thread it starts from here on, out.
/// `false`: a guard is missing or did not start, and nothing may be read.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(crate) fn shut() -> bool {
    // Files first: making the rules needs a file descriptor of its own.
    let closed = no_files() && no_calls();
    few_descriptors();
    closed || UNGUARDED
}

#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
pub(crate) fn shut() -> bool {
    UNGUARDED
}

/// A Landlock domain with no rule: no file may be opened, listed, made or run.
/// Where the kernel can, TCP, signals and abstract sockets are shut too.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn no_files() -> bool {
    use landlock::{
        ABI, Access, AccessFs, AccessNet, Ruleset, RulesetAttr, RulesetError, RulesetStatus, Scope,
    };
    let apply = || -> Result<RulesetStatus, RulesetError> {
        Ok(Ruleset::default()
            .handle_access(AccessFs::from_all(ABI::V5))?
            .handle_access(AccessNet::from_all(ABI::V4))?
            .scope(Scope::from_all(ABI::V6))?
            .create()?
            .restrict_self()?
            .ruleset)
    };
    matches!(
        apply(),
        Ok(RulesetStatus::FullyEnforced | RulesetStatus::PartiallyEnforced)
    )
}

/// Calls not yet named for every target, numbered alike on both.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const SETXATTRAT: libc::c_long = 463;
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const REMOVEXATTRAT: libc::c_long = 466;
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const FILE_SETATTR: libc::c_long = 469;
/// `fcntl`'s `F_SETOWN`, `F_SETSIG` and `F_SETOWN_EX`.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const DESCRIPTOR_SIGNALS: [u64; 3] = [8, 10, 15];

/// A seccomp filter that answers `EPERM` to the calls a parser has no use for.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn no_calls() -> bool {
    use seccompiler::{
        BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule,
    };
    use std::collections::BTreeMap;

    let apply = || -> Option<()> {
        let mut rules: BTreeMap<i64, Vec<SeccompRule>> = [
            libc::SYS_socket,
            libc::SYS_socketpair,
            libc::SYS_connect,
            libc::SYS_bind,
            libc::SYS_listen,
            libc::SYS_execve,
            libc::SYS_execveat,
            libc::SYS_ptrace,
            libc::SYS_process_vm_readv,
            libc::SYS_process_vm_writev,
            libc::SYS_io_uring_setup,
            libc::SYS_pidfd_open,
            libc::SYS_pidfd_getfd,
            libc::SYS_pidfd_send_signal,
            libc::SYS_rt_sigqueueinfo,
            libc::SYS_rt_tgsigqueueinfo,
            // What changes a file without opening it.
            libc::SYS_truncate,
            libc::SYS_fchmodat,
            // `fchmodat2`, not yet named for every target: 452 on both.
            452,
            libc::SYS_fchownat,
            libc::SYS_utimensat,
            libc::SYS_setxattr,
            libc::SYS_lsetxattr,
            libc::SYS_removexattr,
            libc::SYS_lremovexattr,
            // The same through a descriptor, where files could still be opened.
            libc::SYS_fchmod,
            libc::SYS_fchown,
            libc::SYS_fsetxattr,
            libc::SYS_fremovexattr,
            // How any process is scheduled.
            libc::SYS_setpriority,
            libc::SYS_sched_setaffinity,
            libc::SYS_sched_setscheduler,
            libc::SYS_sched_setattr,
            libc::SYS_ioprio_set,
            SETXATTRAT,
            REMOVEXATTRAT,
            FILE_SETATTR,
            // No memory, queue or semaphore shared with other processes.
            libc::SYS_shmget,
            libc::SYS_msgget,
            libc::SYS_semget,
        ]
        .into_iter()
        .map(|call| (call, Vec::new()))
        .collect();
        // Signals only to itself (an abort is one), limits only its own.
        let unless = |values: &[u64]| -> Option<Vec<SeccompRule>> {
            let others = values
                .iter()
                .map(|&v| {
                    SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Ne, v).ok()
                })
                .collect::<Option<Vec<_>>>()?;
            Some(vec![SeccompRule::new(others).ok()?])
        };
        // The older names, which only x86_64 has.
        #[cfg(target_arch = "x86_64")]
        for call in [
            libc::SYS_chmod,
            libc::SYS_chown,
            libc::SYS_lchown,
            libc::SYS_utime,
            libc::SYS_utimes,
            libc::SYS_futimesat,
        ] {
            rules.insert(call, Vec::new());
        }
        // No receiver, nor signal, is named for what a descriptor reports.
        let named = DESCRIPTOR_SIGNALS
            .iter()
            .map(|&command| {
                let is =
                    SeccompCondition::new(1, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, command)
                        .ok()?;
                SeccompRule::new(vec![is]).ok()
            })
            .collect::<Option<Vec<_>>>()?;
        rules.insert(libc::SYS_fcntl, named);
        let own = u64::from(std::process::id());
        rules.insert(libc::SYS_kill, unless(&[own])?);
        rules.insert(libc::SYS_tgkill, unless(&[own])?);
        rules.insert(libc::SYS_prlimit64, unless(&[0, own])?);
        // Names a thread of any process by number. musl's abort uses it, and
        // then ends by faulting instead, which the parent knows.
        rules.insert(libc::SYS_tkill, Vec::new());

        let filter = SeccompFilter::new(
            rules,
            SeccompAction::Allow,
            SeccompAction::Errno(libc::EPERM.unsigned_abs()),
            std::env::consts::ARCH.try_into().ok()?,
        )
        .ok()?;
        let program: BpfProgram = filter.try_into().ok()?;
        #[cfg(target_arch = "x86_64")]
        seccompiler::apply_filter(&no_x32()).ok()?;
        seccompiler::apply_filter(&threads_only()).ok()?;
        seccompiler::apply_filter(&program).ok()
    };
    apply().is_some()
}

/// x86_64 answers a second set of call numbers (x32) under the same
/// architecture name, which the list above does not spell. All are refused.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn no_x32() -> [seccompiler::sock_filter; 4] {
    const X32: u32 = 0x4000_0000;
    let step = |code: u32, jf: u8, k: u32| seccompiler::sock_filter {
        code: code as u16,
        jt: 0,
        jf,
        k,
    };
    [
        // The call's number is the first word of what a filter is shown.
        step(libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, 0, 0),
        step(libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K, 1, X32),
        step(
            libc::BPF_RET | libc::BPF_K,
            0,
            libc::SECCOMP_RET_ERRNO | libc::EPERM.unsigned_abs(),
        ),
        step(libc::BPF_RET | libc::BPF_K, 0, libc::SECCOMP_RET_ALLOW),
    ]
}

/// One process, however many threads: no copy of the reader is made, so what
/// the parent stops is all there is. `clone3` hides its flags behind a
/// pointer, so it answers that it does not exist and a thread is started with
/// `clone`, whose flags can be read.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn threads_only() -> Vec<seccompiler::sock_filter> {
    let step = |code: u32, jt: u8, jf: u8, k: u32| seccompiler::sock_filter {
        code: code as u16,
        jt,
        jf,
        k,
    };
    let load = |at| step(libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, 0, 0, at);
    let answer = |k| step(libc::BPF_RET | libc::BPF_K, 0, 0, k);
    let refused = || answer(libc::SECCOMP_RET_ERRNO | libc::EPERM.unsigned_abs());
    let allowed = || answer(libc::SECCOMP_RET_ALLOW);
    // Where the call's number is this one: answer so. Otherwise go on.
    let when = |call: libc::c_long, then| {
        let is = step(
            libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K,
            0,
            1,
            call as u32,
        );
        [is, then]
    };

    // The number is the first word of what a filter is shown.
    let mut program = vec![load(0)];
    let absent = answer(libc::SECCOMP_RET_ERRNO | libc::ENOSYS.unsigned_abs());
    program.extend(when(libc::SYS_clone3, absent));
    // aarch64 has only `clone`.
    #[cfg(target_arch = "x86_64")]
    for call in [libc::SYS_fork, libc::SYS_vfork] {
        program.extend(when(call, refused()));
    }
    program.extend([
        step(
            libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K,
            1,
            0,
            libc::SYS_clone as u32,
        ),
        allowed(),
        // `clone`'s flags are its first argument; the low word is at 16.
        load(16),
        step(
            libc::BPF_JMP | libc::BPF_JSET | libc::BPF_K,
            1,
            0,
            libc::CLONE_THREAD.unsigned_abs(),
        ),
        refused(),
        allowed(),
    ]);
    program
}

/// No file written, and no more than a handful of descriptors.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn few_descriptors() {
    use rustix::process::{Resource, Rlimit, setrlimit};

    for (resource, most) in [(Resource::Fsize, 0), (Resource::Nofile, 16)] {
        let limit = Rlimit {
            current: Some(most),
            maximum: Some(most),
        };
        // Lowering needs no privilege; where it fails the walls above stand.
        let _ = setrlimit(resource, limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The call filter by itself, on a thread of its own, which it ends with:
    /// with Landlock over it as well, a kernel may refuse the same things and
    /// hide that the filter does not.
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    #[test]
    fn the_call_filter_alone_refuses_signals_and_programs() {
        fn tried() -> [bool; 2] {
            let parent = rustix::process::getppid().unwrap();
            let none = [std::ptr::null::<libc::c_char>()];
            // SAFETY: a program that is not there, with empty lists: the
            // call returns and changes nothing.
            unsafe { libc::execve(c"/nonexistent".as_ptr(), none.as_ptr(), none.as_ptr()) };
            let ran = std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM);
            [rustix::process::test_kill_process(parent).is_ok(), ran]
        }

        std::thread::spawn(|| {
            assert_eq!(tried(), [true, true], "the tries themselves must work");
            assert!(no_calls());
            assert_eq!(tried(), [false, false]);
        })
        .join()
        .unwrap();
    }

    /// Each call by itself, with arguments that change nothing: a process
    /// that is not there, an empty pointer, a pipe of the test's own.
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    #[test]
    fn the_call_filter_refuses_each_of_these() {
        fn let_through() -> Vec<&'static str> {
            const NOBODY: libc::c_long = i32::MAX as libc::c_long;
            let mut ends = [0; 2];
            // SAFETY: `ends` has room for both.
            assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
            let pipe = libc::c_long::from(ends[0]);
            let fcntl = libc::SYS_fcntl;
            let calls: [(&str, libc::c_long, [libc::c_long; 3]); 14] = [
                ("F_SETOWN", fcntl, [pipe, 8, 0]),
                ("F_SETSIG", fcntl, [pipe, 10, 0]),
                ("F_SETOWN_EX", fcntl, [pipe, 15, 0]),
                ("setpriority", libc::SYS_setpriority, [0, NOBODY, 0]),
                (
                    "sched_setaffinity",
                    libc::SYS_sched_setaffinity,
                    [NOBODY, 0, 0],
                ),
                (
                    "sched_setscheduler",
                    libc::SYS_sched_setscheduler,
                    [NOBODY, 0, 0],
                ),
                ("sched_setattr", libc::SYS_sched_setattr, [NOBODY, 0, 0]),
                ("ioprio_set", libc::SYS_ioprio_set, [1, NOBODY, 0]),
                ("setxattrat", SETXATTRAT, [-1, 0, 0]),
                ("removexattrat", REMOVEXATTRAT, [-1, 0, 0]),
                ("file_setattr", FILE_SETATTR, [-1, 0, 0]),
                // A private segment of no size, and keys nobody made: none is created.
                ("shmget", libc::SYS_shmget, [0, 0, 0]),
                ("msgget", libc::SYS_msgget, [0x6b61_7262, 0, 0]),
                ("semget", libc::SYS_semget, [0x6b61_7262, 0, 0]),
            ];
            let through = calls
                .iter()
                .filter(|(_, call, [a, b, c])| {
                    let none: libc::c_long = 0;
                    // SAFETY: no pointer given is read or written through,
                    // and no process has the number asked for.
                    let got = unsafe { libc::syscall(*call, *a, *b, *c, none, none, none) };
                    got >= 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM)
                })
                .map(|(name, _, _)| *name)
                .collect();
            // SAFETY: the two made above.
            ends.into_iter().for_each(|end| unsafe {
                libc::close(end);
            });
            through
        }

        std::thread::spawn(|| {
            assert_eq!(let_through().len(), 14, "the calls themselves must work");
            assert!(no_calls());
            assert_eq!(let_through(), Vec::<&str>::new());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn only_a_development_build_on_macos_reads_unguarded() {
        assert!(may_read_unguarded(true, true));
        assert!(!may_read_unguarded(true, false));
        assert!(!may_read_unguarded(false, true));
        assert!(!may_read_unguarded(false, false));
    }
}
