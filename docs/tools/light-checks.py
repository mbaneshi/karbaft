#!/usr/bin/env python3
"""Runs every step of the jobs `deploy` and `boundary` of ci.yml on this machine.

Run it in the checkout. Red here and no fault of the head: "karb-backup under real systemd" where
systemd does not run, and the shell checks with an older shellcheck than CI's.
"""
import re, subprocess, time

import yaml

jobs = yaml.safe_load(open(".github/workflows/ci.yml"))["jobs"]
red = 0
for job in ("deploy", "boundary"):
    for step in jobs[job]["steps"]:
        run = step.get("run")
        if not run or "passed.txt" in run:
            continue
        start = time.time()
        try:
            p = subprocess.run(["bash", "-eo", "pipefail", "-c", run], capture_output=True, text=True, timeout=500)
            code, said = p.returncode, p.stdout + p.stderr
        except subprocess.TimeoutExpired:
            code, said = "timeout", ""
        print("ok  " if code == 0 else "RED ", job, "|", step.get("name"), "|", code, f"{time.time() - start:.0f}s", flush=True)
        if code != 0:
            red += 1
            print("\n".join(said.splitlines()[-8:]), flush=True)
print("red:", red)
