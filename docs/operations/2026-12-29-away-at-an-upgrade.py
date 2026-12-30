"""2026-12-29-away-at-an-upgrade.py WORK KARB-CTL OLD NEW NEW-ONE-TX HUB MBPS IOPS REPEATS [VARIANT,...]: how long a site is away while the real
karb-ctl upgrades it on a disk held to MBPS and IOPS. Needs root, loop devices and the v1 blkio controller. The disk is a file in
memory with ext4 on it, so nothing but the limit makes it slow. Run one at a time: karb-ctl's sync waits for every disk of the machine. systemd is a stand-in that starts and stops the program.
Before karb-ctl comes what `karbaft-ops upgrade` does: private copies of both programs. Made-up site: DB_MB of visit rows, FILES_MB of files."""
import json, os, random, re, shutil, sqlite3, subprocess, sys, threading, time, urllib.request
from pathlib import Path
work, ctl_src, OLD, NEW, NEW1, HUB = (Path(a).resolve() for a in sys.argv[1:7]); mbps, iops, reps = map(int, sys.argv[7:10])
DB_MB, FILES_MB = int(os.environ.get("DB_MB", 30)), int(os.environ.get("FILES_MB", 100))
work.mkdir(parents=True, exist_ok=True); shm = Path("/dev/shm") / f"slow-{os.getpid()}"; shm.mkdir()
def sh(*a, **k): return subprocess.run([str(x) for x in a], check=True, capture_output=True, text=True, **k).stdout.strip()
sh("truncate", "-s", "2500M", shm / "d.img"); sh("mkfs.ext4", "-q", "-F", "-E", "lazy_itable_init=0,lazy_journal_init=0", shm / "d.img")
dev = sh("losetup", "-f", "--show", shm / "d.img"); mnt = work / "disk"; mnt.mkdir(exist_ok=True); sh("mount", dev, mnt)
num = sh("lsblk", "-dno", "MAJ:MIN", dev); blk = Path("/sys/fs/cgroup/blkio")
def limit(on):
    (blk / "blkio.throttle.write_bps_device").write_text(f"{num} {mbps * 1000000 if on else 0}\n"); (blk / "blkio.throttle.write_iops_device").write_text(f"{num} {iops if on else 0}\n")
port = 20000 + os.getpid() % 20000; lib, state, etc = mnt / "lib", mnt / "state", mnt / "etc"; data, backups = state / "karb/site", state / "karb-backups/site"
fake = work / "systemctl"; pid = work / "serve.pid"; log = work / "serve.log"; src = ctl_src.read_text()
def once(s, a, b): assert s.count(a) == 1, (a, s.count(a)); return s.replace(a, b)
STOP = '\t"$SYSTEMCTL" stop "karb@$site.service"\n\tsay "backup before upgrade"\n'; FILES = '\t"$TAR_NOW" 1\n'
V = {}
V["today"] = (src, NEW, 0)
V["sync before the stop"] = (once(src, STOP, "\tsync\n" + STOP), NEW, 0)
V["wait 20 s before the stop"] = (once(src, STOP, "\tsleep 20\n" + STOP), NEW, 0)
V["no backup"] = (once(src, STOP, STOP), NEW, 1)
V["sync before; files before the stop"] = (once(src, STOP, "\tFILES_FIRST=1 \"$SYSTEMCTL\" files-first\n\tsync\n" + STOP), NEW, 2)
V["triggers in one write"] = (src, NEW1, 0)
V["sync before + triggers"] = (V["sync before the stop"][0], NEW1, 0)
V["all three"] = (V["sync before; files before the stop"][0], NEW1, 2)
if '"$link" && sync' in src: V["no sync at the switch"] = (once(src, 'mv -f "$link.tmp" "$link" && sync', 'mv -f "$link.tmp" "$link"'), NEW, 0)
V["today; no triggers to make"] = (src, OLD, 0)
V["sync before; files before the stop; no triggers to make"] = (V["sync before; files before the stop"][0], OLD, 2)
V["sync before; no triggers to make"] = (V["sync before the stop"][0], OLD, 0)
def shim(mode, ctl):
    copy = f"{lib}/sites/site backup --config {etc}/site.toml --dir {backups} --keep-days 30"; files = f"{ctl} backup-files {data} {backups}"
    if mode == 1: backup = f"cp {work}/ready.db {backups}/karb-$(date -u +%Y%m%dT%H%M%SZ).db --reflink=never --sparse=always; truncate -s 0 {backups}/x"
    elif mode == 2: backup = copy
    else: backup = f"{copy}\n{files}"
    if mode == 1: backup = f": > {backups}/karb-$(date -u +%Y%m%dT%H%M%SZ).db"
    fake.write_text(f"""#!/usr/bin/env bash
set -eu
t() {{ echo "$(date +%s.%N) $*" >>{work}/marks; }}
case "$1 ${{2:-}}" in
'start karb@site.service') t start; setsid {lib}/sites/site serve --config {etc}/site.toml >>{log} 2>&1 </dev/null & echo $! >{pid} ;;
'stop karb@site.service') t stop; kill $(cat {pid}); while grep -q '^State:.[^ZX]' /proc/$(cat {pid})/status 2>/dev/null; do sleep 0.02; done; t stopped ;;
'start karb-backup@site.service') t backup; {{ {backup}
}} >>{work}/backup.log 2>&1; t copied ;;
'files-first ') t files; {files} >>{work}/backup.log 2>&1 ;;
*) exit 0 ;;
esac
"""); fake.chmod(0o755)
env = dict(os.environ, KARB_ETC=str(etc), KARB_LIB=str(lib), KARB_STATE=str(state), SYSTEMD_DIR=str(mnt / "units"), SYSTEMCTL=str(fake), REQUIRE_ROOT="0", RUST_LOG="info", FILES_RESERVE_KB="1000", HOME=str(work))
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
def up(path="/healthz"):
    try: return op.open(urllib.request.Request(f"http://127.0.0.1:{port}{path}", headers={"Host": "site.test", "User-Agent": "Mozilla/5.0 (X11; Linux x86_64) Firefox/140.0", "Accept": "text/html"}), timeout=5).status == 200
    except Exception: return False
def wait(f, n=60):
    t = time.time()
    while not f():
        assert time.time() - t < n, open(log).read()[-800:]
        time.sleep(.05)
def stop_all():
    if pid.exists(): subprocess.run(["kill", "-9", pid.read_text().strip()], capture_output=True); time.sleep(.2); pid.unlink()
base = shm / "base"
def make():
    for d in (lib / "versions", lib / "sites", data, backups, etc, mnt / "staged"): d.mkdir(parents=True)
    (etc / "instances").write_text(f"site site.test {port}\n"); (etc / "site.toml").write_text(f'bind = "127.0.0.1:{port}"\ndata_dir = "{data}"\nbase_url = "http://site.test"\n')
    shutil.copy(OLD, lib / "versions/karb-old"); os.symlink(lib / "versions/karb-old", lib / "sites/site")
    shutil.copy(NEW, mnt / "staged/karb"); shutil.copy(NEW1, mnt / "staged/karb1"); shutil.copy(OLD, mnt / "staged/karb0"); shutil.copy(HUB, mnt / "staged/hub")
    shim(0, ctl_src); subprocess.run([fake, "start", "karb@site.service"], env=env, check=True); wait(up); stop_all()
    k = sqlite3.connect(data / "karb.db"); r = random.Random(1)
    k.executemany("INSERT OR IGNORE INTO pageview_daily VALUES (?,?,?,1)", ((f"2026-{r.randrange(1,13):02}-{r.randrange(1,28):02}", f"/made-up/{r.getrandbits(200):x}", "example.org") for _ in range(DB_MB * 9000))); k.commit(); k.execute("PRAGMA wal_checkpoint(TRUNCATE)"); k.close()
    (data / "storage").mkdir(exist_ok=True)
    for i in range(FILES_MB // 2): (data / f"storage/{i}.bin").write_bytes(r.randbytes(2_000_000))
    subprocess.run([fake, "start", "karb-backup@site.service"], env=env, check=True); os.sync(); shutil.copytree(mnt, base, symlinks=True, ignore=shutil.ignore_patterns("lost+found"))
def run(name):
    text, new, mode = V[name]; stop_all(); limit(False)
    for p in mnt.iterdir():
        if p.name != "lost+found": shutil.rmtree(p)
    subprocess.run(["cp", "-a", f"{base}/.", mnt], check=True); os.sync()
    ctl = work / "karb-ctl"; ctl.write_text(text); ctl.chmod(0o755); shim(mode, ctl); marks = work / "marks"; log.write_text("")
    subprocess.run([fake, "start", "karb@site.service"], env=env, check=True); wait(up); time.sleep(3)
    for _ in range(5): up("/")
    os.sync(); marks.write_text(""); limit(True); seen, stop = [], threading.Event()
    def visitor():
        while not stop.is_set(): t = time.time(); ok = up(); seen.append((t, time.time(), ok)); time.sleep(max(0, .1 - (time.time() - t)))
    v = threading.Thread(target=visitor); v.start(); cut = len(log.read_text())
    w = mnt / "private"; w.mkdir(); pick = {NEW: "karb", NEW1: "karb1", OLD: "karb0"}[new]; t0 = time.time()
    shutil.copy(mnt / "staged" / pick, w / "karb"); shutil.copy(mnt / "staged/hub", w / "hub")
    for f in ("karb", "hub"): sh("sha256sum", w / f)
    if os.environ.get("BUSY"): busy = subprocess.Popen(["sync", "-f", mnt]); time.sleep(.3)  # the kernel has begun to write the copies out, as it does by itself after some seconds
    r = subprocess.run([ctl, "upgrade", "site", w / "karb", "v9.9.9"], env=env, capture_output=True, text=True); assert r.returncode == 0, r.stderr[-900:]
    time.sleep(7); stop.set(); v.join(); limit(False)
    m = {}; [m.setdefault(l.split()[1], float(l.split()[0])) for l in marks.read_text().splitlines()]
    bad = [s for s in seen if not s[2]]; back = next(s[1] for s in seen if s[2] and s[0] > m["start"]); L = re.sub(r"\x1b\[[0-9;]*m", "", log.read_text()[cut:])
    slow = [float(x) for x in re.findall(r"elapsed_secs=([\d.]+)", L)]
    return {"away": back - bad[0][0], "stop": m["stopped"] - m["stop"], "backup": m["copied"] - m["backup"], "switch": m["start"] - m["copied"], "start": back - m["start"], "before": m["stop"] - t0,
            "warn": L.count(" WARN ") + L.count(" ERROR "), "slowest": max(slow, default=0), "trigger": max([float(b) for a, b in re.findall(r'summary="(CREATE TRIGGER[^"]*)".*?elapsed_secs=([\d.]+)', L)], default=0), "lost": "analytics flush at shutdown failed" in L, "log": [l[29:200] for l in L.splitlines() if " WARN " in l or " ERROR " in l][:12]}
try:
    make(); names = sys.argv[10].split(",") if len(sys.argv) > 10 else list(V)
    print(f"disk {mbps} MB/s, {iops} writes/s; database {(data / 'karb.db').stat().st_size / 1e6:.0f} MB, files {FILES_MB} MB, program {NEW.stat().st_size / 1e6:.0f} MB, hub {HUB.stat().st_size / 1e6:.0f} MB; {reps} each\nvariant | away s: each run | stop | backup | switch | start | before the stop (site up) | warnings | slowest statement s", flush=True)
    for n in names:
        R = [run(n) for _ in range(reps)]; a = lambda k: round(sum(r[k] for r in R) / reps, 1)
        print(f"{n} | {', '.join(f'{r['away']:.1f}' for r in R)} | {a('stop')} | {a('backup')} | {a('switch')} | {a('start')} | {a('before')} | {a('warn')} | {max(r['slowest'] for r in R):.1f}", flush=True)
        with open(work / "all.jsonl", "a") as f: [f.write(json.dumps({"variant": n, "mbps": mbps, "iops": iops, **r}) + "\n") for r in R]
finally:
    stop_all(); limit(False); subprocess.run(["umount", mnt]); subprocess.run(["losetup", "-d", dev]); shutil.rmtree(shm, True)
