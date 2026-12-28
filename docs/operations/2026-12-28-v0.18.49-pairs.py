#!/usr/bin/env python3
"""2026-12-28-v0.18.49-pairs.py DIR...: PRAGMA integrity_check and the event count of the database karb-ctl set aside,
read with its wal file, on a copy, for each DIR/aside that run-one.py filled. Exit 0 only when every one is "ok"."""
import glob, os, shutil, sqlite3, sys, tempfile
bad = 0
for run in sys.argv[1:]:
    dbs = glob.glob(run + "/aside/karb.db.before-*")
    if not dbs: print(run, "no set-aside copy"); bad += 1; continue
    stamp = dbs[0].split("karb.db")[-1]
    d = tempfile.mkdtemp()
    shutil.copy(dbs[0], d + "/karb.db")
    shutil.copy(f"{run}/aside/karb.db-wal{stamp}", d + "/karb.db-wal")
    try:
        c = sqlite3.connect(d + "/karb.db")
        ok = c.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
        n = c.execute("SELECT count(*) FROM event_log").fetchone()[0]
        c.close()
    except sqlite3.DatabaseError as e:
        ok, n = False, str(e)
    shutil.rmtree(d)
    bad += not ok
    print(run.split("/")[-1], "integrity", "ok" if ok else "BAD", "events", n)
sys.exit(1 if bad else 0)
