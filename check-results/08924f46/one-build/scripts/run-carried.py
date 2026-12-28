#!/usr/bin/env python3
"""run-carried.py <programs.json> <folder of unpacked programs> <source root> <out folder>

Runs carried test programs without cargo: each in <source root>/<package>, as
cargo does (cwd and CARGO_MANIFEST_DIR), 4 programs at once, 2 threads each.
The whole output of each program is kept in <out folder>."""
import json, os, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor

plist, bins, src, out = sys.argv[1:5]
programs = json.load(open(plist))["tests"]
os.makedirs(out, exist_ok=True)


def run(p, tmp):
    pkg, exe, kind, name = p
    cwd = os.path.join(src, pkg)
    env = {"HOME": tmp, "PATH": "/usr/bin:/bin", "TMPDIR": tmp, "CARGO_MANIFEST_DIR": cwd}
    start = time.time()
    try:
        r = subprocess.run([os.path.join(bins, exe), "--test-threads=2"], cwd=cwd, env=env,
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           timeout=1500)
        code, text = r.returncode, r.stdout
    except subprocess.TimeoutExpired as e:
        code, text = -1, e.stdout or b""
    except OSError as e:
        code, text = -2, str(e).encode()
    with open(os.path.join(out, os.path.basename(exe) + ".log"), "wb") as f:
        f.write(text)
    return {"exe": exe, "pkg": pkg, "kind": kind, "name": name, "exit": code, "seconds": round(time.time() - start, 2)}


start = time.time()
with tempfile.TemporaryDirectory(prefix="carried-", dir="/dev/shm") as tmp:
    with ThreadPoolExecutor(4) as pool:
        done = list(pool.map(lambda p: run(p, tmp), programs))
json.dump({"wall": round(time.time() - start, 1), "programs": done}, open(os.path.join(out, "runs.json"), "w"))
print(f"{len(done)} programs, {sum(d['exit'] != 0 for d in done)} ended not 0, {time.time() - start:.0f} s")
