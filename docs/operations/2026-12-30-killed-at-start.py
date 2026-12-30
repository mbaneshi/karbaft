"""2026-12-30-killed-at-start.py 2026-12-29-away-at-an-upgrade.py (its arguments): the new program is killed at 30 moments of its first start on a slow disk; how many triggers are there, and after the next start?"""
import sys
src = open(sys.argv[1]).read(); src = src[:src.index("def run(name):")]; sys.argv = [sys.argv[0], *sys.argv[2:]]; exec(src)
PROG = {"old way": NEW, "one write": NEW1}
def count():
    k = sqlite3.connect(data / "karb.db"); n = k.execute("SELECT count(*) FROM sqlite_master WHERE type='trigger' AND name GLOB '*_shape_*_1'").fetchone()[0]; ok = k.execute("PRAGMA integrity_check").fetchone()[0]; k.close(); return n, ok
def clean():
    for f in ("karb.db", "karb.db-wal", "karb.db-shm"): (data / f).unlink(missing_ok=True)
    shutil.copy(base / "state/karb/site/karb.db", data / "karb.db"); os.sync()
try:
    DB_MB = 1; FILES_MB = 0; make()
    for who, prog in PROG.items():
        shutil.copy(prog, lib / "versions" / "karb-n"); os.sync(); limit(True); half, seen = 0, []
        for i in range(30):
            clean(); p = subprocess.Popen([lib / "versions/karb-n", "serve", "--config", etc / "site.toml"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(.1 + i * (.2 if who == "old way" else .025)); p.kill(); p.wait(); n, ok = count(); seen.append(n); assert ok == "ok"
            if i % 5 == 0 or 0 < n < 150:
                p = subprocess.Popen([lib / "versions/karb-n", "serve", "--config", etc / "site.toml"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); wait(up); p.kill(); p.wait(); full = count(); assert full[0] % 3 == 0 and full[1] == "ok"
        limit(False); print(who, "triggers after the kill:", seen, "after the next start:", full, flush=True); (lib / "versions/karb-n").unlink()
finally:
    stop_all(); limit(False); subprocess.run(["umount", mnt]); subprocess.run(["losetup", "-d", dev]); shutil.rmtree(shm, True)
