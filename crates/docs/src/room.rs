//! What memory is free where this process runs, and what follows from it for
//! reading a file. The reader's child shares its parent's control group.
//!
//! The figures were measured with a release build beside 32 MiB held by the
//! parent: reading takes about four and a half times the file's size on top of
//! a small fixed part, and 200 PDF pages and 50 000 rows, the limits on those,
//! fit too, so the file's size is the limit that follows the room.

use std::path::Path;

const MIB: u64 = 1024 * 1024;
/// Below this limit files are read one at a time.
const SMALL: u64 = 1024 * MIB;
/// Left below the ceiling while the child works: the parent goes on serving
/// and grows, and work at the ceiling is slowed to a crawl.
const RESERVE: u64 = 16 * MIB;
/// The parser thread's stack: address space the child reserves and does not
/// fill.
const UNFILLED: u64 = 8 * MIB;
/// The least address space worth starting a reader with.
const LEAST: u64 = 20 * MIB;
/// What reading takes before the file's own size counts, with the margin.
const FIXED: u64 = RESERVE + 4 * MIB;

/// Memory around this process, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    /// The ceiling this process lives under.
    pub limit: u64,
    /// Still free under it.
    pub free: u64,
}

impl Room {
    pub const PLENTY: Room = Room {
        limit: u64::MAX,
        free: u64::MAX,
    };
    /// Taken where nothing can be read: a small machine.
    const UNKNOWN: Room = Room {
        limit: 96 * MIB,
        free: 48 * MIB,
    };

    /// As it is now. Only Linux is measured; elsewhere (development) there is
    /// no cap to set.
    pub(crate) fn now() -> Room {
        if !cfg!(target_os = "linux") {
            return Room::PLENTY;
        }
        let own = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
        let machine = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        read(&own, Path::new("/sys/fs/cgroup"), &machine)
    }

    /// The address space a child may add, or `None` when it is not worth
    /// starting.
    pub(crate) fn child_cap(self, most: u64) -> Option<u64> {
        let cap = self
            .free
            .saturating_sub(RESERVE)
            .saturating_add(UNFILLED)
            .min(most);
        (cap >= LEAST).then_some(cap)
    }

    /// The largest file to take, asked before the file is in memory.
    pub(crate) fn max_input(self, most: usize) -> usize {
        let fits = self.free.saturating_sub(FIXED) / 9 * 2;
        usize::try_from(fits).map_or(most, |fits| fits.min(most))
    }

    pub(crate) fn one_at_a_time(self) -> bool {
        self.limit < SMALL
    }
}

/// `own` is `/proc/self/cgroup`, `root` the cgroup tree, `machine`
/// `/proc/meminfo`.
fn read(own: &str, root: &Path, machine: &str) -> Room {
    let kib = |key: &str| {
        machine
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .and_then(|l| l.split_whitespace().next()?.parse::<u64>().ok())
            .map(|n| n.saturating_mul(1024))
    };
    let mut found = kib("MemTotal:")
        .zip(kib("MemAvailable:"))
        .map(|(limit, free)| Room { limit, free });
    // Version 2 only: one line, `0::/path`. Every level above can limit too.
    let group = own.lines().find_map(|l| l.strip_prefix("0::"));
    let mut at = group.map(|g| root.join(g.trim().trim_start_matches('/')));
    while let Some(dir) = at.filter(|dir| dir.starts_with(root)) {
        if let Some(level) = level(&dir) {
            found = Some(found.map_or(level, |f| Room {
                limit: f.limit.min(level.limit),
                free: f.free.min(level.free),
            }));
        }
        at = dir.parent().map(Path::to_path_buf);
    }
    found.unwrap_or(Room::UNKNOWN)
}

/// One control group's own limit: the lower of `memory.high`, above which work
/// is slowed to a crawl, and `memory.max`.
fn level(dir: &Path) -> Option<Room> {
    let text = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
    let number = |name: &str| text(name)?.trim().parse::<u64>().ok();
    let limit = [number("memory.max"), number("memory.high")]
        .into_iter()
        .flatten()
        .min()?;
    // File pages not in use are given back when asked for.
    let idle = text("memory.stat")
        .and_then(|stat| {
            stat.lines()
                .find_map(|l| l.strip_prefix("inactive_file "))
                .and_then(|n| n.trim().parse::<u64>().ok())
        })
        .unwrap_or(0);
    let used = number("memory.current")?.saturating_sub(idle);
    Some(Room {
        limit,
        free: limit.saturating_sub(used),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn group(dir: &Path, max: &str, high: &str, current: u64, idle: u64) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("memory.max"), max).unwrap();
        fs::write(dir.join("memory.high"), high).unwrap();
        fs::write(dir.join("memory.current"), format!("{current}\n")).unwrap();
        fs::write(
            dir.join("memory.stat"),
            format!("anon 1\ninactive_file {idle}\n"),
        )
        .unwrap();
    }

    const MACHINE: &str = "MemTotal:  8388608 kB\nMemAvailable:  4194304 kB\n";

    #[test]
    fn a_unit_limit_is_read_from_its_group_and_those_above() {
        let root = std::env::temp_dir().join(format!("karb-room-{}", std::process::id()));
        let unit = root.join("system.slice/karb.service");
        let (high, max) = ((64 * MIB).to_string(), (96 * MIB).to_string());
        group(&unit, &max, &high, 30 * MIB, 6 * MIB);
        group(&root.join("system.slice"), "max", "max", 900 * MIB, 0);
        let got = read("0::/system.slice/karb.service\n", &root, MACHINE);
        assert_eq!(
            got,
            Room {
                limit: 64 * MIB,
                free: 40 * MIB
            }
        );
        // No limit anywhere: what the machine has available.
        group(&unit, "max", "max", 30 * MIB, 0);
        let got = read("0::/system.slice/karb.service\n", &root, MACHINE);
        assert_eq!(got.free, 4096 * MIB);
        assert!(!got.one_at_a_time());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(read("", &root, ""), Room::UNKNOWN);
    }

    #[test]
    fn the_cap_and_the_file_size_follow_what_is_free() {
        let room = |free| Room {
            limit: 64 * MIB,
            free,
        };
        let most = 512 * MIB;
        assert_eq!(room(27 * MIB).child_cap(most), None);
        assert_eq!(room(40 * MIB).child_cap(most), Some(32 * MIB));
        assert_eq!(Room::PLENTY.child_cap(most), Some(most));
        let file = 20 * MIB as usize;
        assert_eq!(room(47 * MIB).max_input(file), 6 * MIB as usize);
        assert_eq!(Room::PLENTY.max_input(file), file);
        assert_eq!(room(MIB).max_input(file), 0);
        assert!(room(MIB).one_at_a_time());
    }
}
