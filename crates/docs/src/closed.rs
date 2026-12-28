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

    #[test]
    fn only_a_development_build_on_macos_reads_unguarded() {
        assert!(may_read_unguarded(true, true));
        assert!(!may_read_unguarded(true, false));
        assert!(!may_read_unguarded(false, true));
        assert!(!may_read_unguarded(false, false));
    }
}
