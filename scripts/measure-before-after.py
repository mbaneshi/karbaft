#!/usr/bin/env python3
"""Speed, memory, disk and size of two versions of karb on one machine.

Sections 2 (visitor and owner) and 4 (server per site) of
docs/measurements/2026-12-27-before-and-after-plan.md.

    scripts/measure-before-after.py --before v0.18.35 --after <ref> --work /var/tmp/ba

Each ref is built from its own worktree with its own dashboard (release,
static musl, default features). Both get the same invented site: 20 pages,
200 posts, 100 products; the blog post is measured again on a site with 10
posts. One series, six runs a side, order ABBAABBAABBA, the middle of all six
decides. Each run waits for a quiet machine and records its load. The server is pinned to
half of the cores and the clients to the other half. Nothing leaves
127.0.0.1. Linux, standard library, plus node with Playwright.

--prebuilt before=/path/karb (and after=...) skips that side's build.
Every sample is written to <out>.
"""

import argparse
import gzip
import http.client
import json
import os
import secrets
import shutil
import signal
import subprocess
import sys
import threading
import time

TARGET = "x86_64-unknown-linux-musl"
PORT = 21555
SIDES = ("before", "after")

BROWSER_JS = r"""
const { chromium } = require('playwright');
const [base, user, iterations] = process.argv.slice(2);
(async () => {
  let password = '';
  for await (const chunk of process.stdin) password += chunk;
  const browser = await chromium.launch();
  const login = await browser.newContext();
  const first = await login.newPage();
  await first.goto(base + '/admin/login', { waitUntil: 'networkidle' });
  await first.locator('input[type=password]').waitFor();
  await first.locator('input[autocomplete=username], input[name=username], form input[type=text]').first().fill(user);
  await first.locator('input[type=password]').fill(password);
  await Promise.all([
    first.waitForURL((u) => !u.pathname.endsWith('/login'), { timeout: 20000 }),
    first.locator('input[type=password]').press('Enter'),
  ]);
  const state = await login.storageState();
  await login.close();
  const out = { samples: [] };
  for (let i = 0; i < Number(iterations); i++) {
    const context = await browser.newContext({ storageState: state });
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    await cdp.send('Network.enable');
    let wire = 0, decoded = 0, requests = 0, start = 0, last = 0;
    cdp.on('Network.loadingFinished', (e) => { wire += e.encodedDataLength; requests++; });
    cdp.on('Network.dataReceived', (e) => { decoded += e.dataLength; });
    const failed = [];
    page.on('requestfinished', () => { last = performance.now(); });
    page.on('response', (r) => { if (r.status() >= 400) failed.push(r.status() + ' ' + new URL(r.url()).pathname); });
    start = performance.now();
    await page.goto(base + '/admin/', { waitUntil: 'networkidle' });
    const fcp = await page.evaluate(() => performance.getEntriesByName('first-contentful-paint')[0]?.startTime ?? null);
    const text = (await page.locator('body').innerText()).length;
    out.samples.push({ ms: last - start, fcp_ms: fcp, wire_bytes: wire, decoded_bytes: decoded, requests, text_chars: text, path: new URL(page.url()).pathname });
    if (i === 0) {
      out.failed = failed;
      await page.screenshot({ path: process.env.SHOT });
    }
    await context.close();
  }
  await browser.close();
  console.log(JSON.stringify(out));
})().catch((e) => { console.error(String(e)); process.exit(1); });
"""


def run(argv, **kw):
    done = subprocess.run(argv, capture_output=True, text=True, **kw)
    if done.returncode != 0:
        sys.exit(f"{' '.join(argv[:4])} failed: {done.stderr[-2000:]}")
    return done.stdout


def build(repo, ref, work, side):
    tree = os.path.join(work, "src", side)
    run(["git", "-C", repo, "worktree", "add", "--detach", tree, ref])
    web = os.path.join(tree, "web", "dashboard")
    run(["pnpm", "install", "--frozen-lockfile"], cwd=web)
    run(["pnpm", "build"], cwd=web)
    target = os.path.join(work, "target", side)
    run(["cargo", "build", "--release", "--locked", "--bin", "karb", "--target", TARGET],
        cwd=tree, env={**os.environ, "CARGO_TARGET_DIR": target, "CARGO_INCREMENTAL": "0"})
    return os.path.join(target, TARGET, "release", "karb")


def invented_pack(repo, ref, path, post_count):
    """The mobile-shop pack of the `before` ref, grown to 20 pages, 100 products."""
    base = os.path.join(path, "mobile-shop")
    os.makedirs(base)
    archive = subprocess.run(["git", "-C", repo, "archive", ref, "packs/mobile-shop"],
                             capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", base, "--strip-components=2"], input=archive, check=True)
    with open(os.path.join(base, "pack.json"), encoding="utf-8") as f:
        pack = json.load(f)
    para = ("این متن ساختگی است و فقط برای اندازه‌گیری سرعت نوشته شده است. "
            "هیچ کالا، نشانی یا شخصی که در آن می‌آید واقعی نیست. ") * 4
    body = "\n\n".join(f"## بخش {n}\n\n{para}" for n in range(1, 5))
    pages = [{"slug": f"page-{n}", "title": f"برگهٔ آزمایشی {n}", "published": True,
              "doc": {"sections": [{"blocks": [
                  {"id": f"t{n}", "type": "text", "props": {"markdown": para}}]}]}}
             for n in range(1, 21 - len(pack["pages"]))]
    pack["pages"] += pages
    pack["posts"] += [{"slug": f"post-{n}", "title": f"نوشتهٔ آزمایشی {n}", "published": True,
                       "published_at": None, "body": body}
                      for n in range(1, post_count + 1 - len(pack["posts"]))]
    pack["seed"].append({"type": "shop_category", "key": "measure", "data": {
        "name": "کالاهای آزمایشی", "slug": "measure", "position": 9, "published": True,
        "attributes": []}})
    pack["seed"] += [{"type": "shop_product", "key": f"m{n}", "data": {
        "name": f"کالای آزمایشی {n}", "slug": f"item-{n}", "code": f"M-{n:03d}",
        "category": "@measure", "price_rial": 1_000_000 + n * 1000, "in_stock": True,
        "photos": [], "description": para, "attributes": [], "published": True}}
        for n in range(1, 101)]
    with open(os.path.join(base, "pack.json"), "w", encoding="utf-8") as f:
        json.dump(pack, f, ensure_ascii=False)
    return base, {"pages": len(pack["pages"]), "posts": len(pack["posts"]), "products": 100}


def seed(karb, pack, root, password):
    data = os.path.join(root, "data")
    os.makedirs(data)
    cfg = os.path.join(root, "site.toml")
    with open(cfg, "w") as f:
        f.write(f'data_dir = "{data}"\nbind = "127.0.0.1:{PORT}"\n'
                f'base_url = "http://127.0.0.1:{PORT}/"\ntimezone = "Asia/Tehran"\n'
                'trust_proxy = true\n')
    started = time.monotonic()
    run([karb, "pack", "apply", "--config", cfg, "--pack", pack])
    apply_s = time.monotonic() - started
    run([karb, "user", "create-owner", "--config", cfg, "owner", "--setup-link"])
    run([karb, "user", "set-password", "--config", cfg, "--username", "owner"],
        input=password + "\n")
    return cfg, data, apply_s


def tree_bytes(path):
    return sum(os.lstat(os.path.join(d, n)).st_size for d, _, names in os.walk(path) for n in names)


def fetch(path, ip="10.1.2.3"):
    conn = http.client.HTTPConnection("127.0.0.1", PORT, timeout=15)
    started = time.perf_counter()
    conn.request("GET", path, headers={"Accept-Encoding": "gzip", "Connection": "close",
                                       "X-Forwarded-For": ip})
    reply = conn.getresponse()
    body = reply.read()
    ms = (time.perf_counter() - started) * 1000
    conn.close()
    return reply.status, ms, body, reply.getheader("Content-Encoding")


def memory(pid):
    out = {}
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            key, _, value = line.partition(":")
            if key in ("VmRSS", "VmHWM", "Threads"):
                out[key] = int(value.split()[0])
    with open(f"/proc/{pid}/smaps_rollup") as f:
        for line in f:
            key, _, value = line.partition(":")
            if key in ("Pss", "Private_Dirty", "Private_Clean"):
                out[key] = int(value.split()[0])
    return out


class Server:
    def __init__(self, karb, cfg, cores, log):
        started = time.perf_counter()
        self.proc = subprocess.Popen(
            [karb, "serve", "--config", cfg], stdout=log, stderr=log,
            preexec_fn=lambda: os.sched_setaffinity(0, cores))
        while True:
            if self.proc.poll() is not None:
                sys.exit(f"server exited {self.proc.returncode}, see {log.name}")
            try:
                if fetch("/healthz")[0] == 200:
                    break
            except OSError:
                pass
            if time.perf_counter() - started > 60:
                self.stop()
                sys.exit("server not ready in 60 s")
            time.sleep(0.002)
        self.start_ms = (time.perf_counter() - started) * 1000

    def stop(self):
        self.proc.send_signal(signal.SIGTERM)
        try:
            self.proc.wait(30)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()


def burst(paths, total=3000, width=32):
    statuses = {}
    lock = threading.Lock()

    def worker(start):
        for i in range(start, total, width):
            try:
                status = fetch(paths[i % len(paths)], f"10.{i % 200}.{i % 250}.7")[0]
            except OSError as e:
                status = type(e).__name__
            with lock:
                statuses[str(status)] = statuses.get(str(status), 0) + 1

    threads = [threading.Thread(target=worker, args=(i,)) for i in range(width)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return statuses


def quiet(limit, wait):
    """Waits until the one-minute load is under `limit`; says how long it took."""
    started = time.monotonic()
    while os.getloadavg()[0] > limit and time.monotonic() - started < wait:
        time.sleep(10)
    return {"load": os.getloadavg(), "waited_s": round(time.monotonic() - started),
            "quiet": os.getloadavg()[0] <= limit}


def few_posts(args, karb, pack, root, password, server_cores):
    """The blog post again, on a site with 10 posts."""
    cfg, data, _ = seed(karb, pack, root, password)
    with open(os.path.join(root, "server.log"), "w") as log:
        server = Server(karb, cfg, server_cores, log)
        try:
            path = "/blog/post-5"
            status = fetch(path)[0]
            if status != 200:
                sys.exit(f"{path} answered {status}")
            for _ in range(50):
                fetch(path)
            samples = [fetch(path)[1] for _ in range(args.requests)]
        finally:
            server.stop()
    shutil.rmtree(data)
    return samples


def one_run(args, side, karb, packs, password, number, js):
    server_cores, client_cores = args.cores
    os.sched_setaffinity(0, client_cores)
    root = os.path.join(args.work, "runs", f"{number}-{side}")
    os.makedirs(root)
    cfg, data, apply_s = seed(karb, packs[200], root, password)
    os.sync()
    row = {"run": number, "side": side, "apply_s": apply_s,
           "disk_seeded_bytes": tree_bytes(data),
           "machine": quiet(args.quiet_load, args.quiet_wait)}
    log = open(os.path.join(root, "server.log"), "w")

    starts = []
    for _ in range(args.starts):
        s = Server(karb, cfg, server_cores, log)
        starts.append(s.start_ms)
        s.stop()
    row["start_ms"] = starts

    server = Server(karb, cfg, server_cores, log)
    try:
        pages = {"home": "/", "post": "/blog/post-100"}
        for name, path in pages.items():
            status, _, body, enc = fetch(path)
            if status != 200:
                sys.exit(f"{side} {path} answered {status}")
            for _ in range(50):
                fetch(path)
            samples = [fetch(path)[1] for _ in range(args.requests)]
            row[f"{name}_ms"] = samples
            row[f"{name}_bytes_wire"] = len(body)
            row[f"{name}_bytes"] = len(gzip.decompress(body) if enc == "gzip" else body)
        for path in ("/blog", "/products"):
            row[f"status {path}"] = fetch(path)[0]
        time.sleep(args.settle)
        row["mem_rest_public"] = memory(server.proc.pid)
        row["burst"] = burst(["/", "/blog", "/blog/post-7", "/products", "/page-3"])
        row["mem_after_burst"] = memory(server.proc.pid)
        shot = os.path.join(root, "first-screen.png")
        done = subprocess.run(
            ["node", js, f"http://127.0.0.1:{PORT}", "owner", str(args.screens)],
            input=password, capture_output=True, text=True,
            env={**os.environ, "SHOT": shot},
            preexec_fn=lambda: os.sched_setaffinity(0, client_cores))
        if done.returncode != 0:
            sys.exit(f"browser failed on {side}: {done.stderr[-1500:]}")
        row["owner"] = json.loads(done.stdout)
        row["mem_after_owner"] = memory(server.proc.pid)
        time.sleep(args.settle)
        row["mem_end"] = memory(server.proc.pid)
    finally:
        server.stop()
        log.close()
    row["disk_after_bytes"] = tree_bytes(data)
    # memory at rest for a site just started that has answered one page
    with open(os.path.join(root, "rest.log"), "w") as log:
        server = Server(karb, cfg, server_cores, log)
        try:
            fetch("/")
            time.sleep(args.settle)
            row["mem_rest"] = memory(server.proc.pid)
        finally:
            server.stop()
    shutil.rmtree(data)
    row["post10_ms"] = few_posts(args, karb, packs[10], os.path.join(root, "ten"),
                                 password, server_cores)
    row["load_after"] = os.getloadavg()
    return row


def pct(values, q):
    s = sorted(values)
    at = q * (len(s) - 1)
    low = int(at)
    high = min(low + 1, len(s) - 1)
    return s[low] + (s[high] - s[low]) * (at - low)


METRICS = [
    ("home, median ms", lambda r: pct(r["home_ms"], .5)),
    ("home, p95 ms", lambda r: pct(r["home_ms"], .95)),
    ("blog post at 200 posts, median ms", lambda r: pct(r["post_ms"], .5)),
    ("blog post at 200 posts, p95 ms", lambda r: pct(r["post_ms"], .95)),
    ("blog post at 10 posts, median ms", lambda r: pct(r["post10_ms"], .5)),
    ("blog post at 10 posts, p95 ms", lambda r: pct(r["post10_ms"], .95)),
    ("owner first screen, median ms", lambda r: pct([s["ms"] for s in r["owner"]["samples"]], .5)),
    ("owner first screen, p95 ms", lambda r: pct([s["ms"] for s in r["owner"]["samples"]], .95)),
    ("owner first content, median ms",
     lambda r: pct([s["fcp_ms"] for s in r["owner"]["samples"] if s["fcp_ms"] is not None], .5)),
    ("owner first content, p95 ms",
     lambda r: pct([s["fcp_ms"] for s in r["owner"]["samples"] if s["fcp_ms"] is not None], .95)),
    ("applying the pack, s", lambda r: r["apply_s"]),
    ("first screen KB on the wire",
     lambda r: pct([s["wire_bytes"] for s in r["owner"]["samples"]], .5) / 1000),
    ("first screen KB unpacked",
     lambda r: pct([s["decoded_bytes"] for s in r["owner"]["samples"]], .5) / 1000),
    ("first screen requests",
     lambda r: pct([s["requests"] for s in r["owner"]["samples"]], .5)),
    ("home page KB as sent", lambda r: r["home_bytes_wire"] / 1000),
    ("blog post KB as sent", lambda r: r["post_bytes_wire"] / 1000),
    ("start-up, median ms", lambda r: pct(r["start_ms"], .5)),
    ("memory at rest, RSS MB", lambda r: r["mem_rest"]["VmRSS"] / 1024),
    ("memory at rest, private dirty MB", lambda r: r["mem_rest"]["Private_Dirty"] / 1024),
    ("memory peak, public load, MB", lambda r: r["mem_after_burst"]["VmHWM"] / 1024),
    ("memory peak, with owner sign-in, MB", lambda r: r["mem_after_owner"]["VmHWM"] / 1024),
    ("memory at the end, RSS MB", lambda r: r["mem_end"]["VmRSS"] / 1024),
    ("disk, after seeding (with WAL), MB", lambda r: r["disk_seeded_bytes"] / 1e6),
    ("disk, after the run, MB", lambda r: r["disk_after_bytes"] / 1e6),
]


def likely_range(before, after):
    """All before/after pairs as percent change, sorted; with six runs a side the
    five lowest and five highest of the 36 are left out (about 95 %). None for
    any other number of runs: the cut is the plan's and holds for six."""
    if len(before) != 6 or len(after) != 6 or 0 in before:
        return None
    pairs = sorted((a / b - 1) * 100 for a in after for b in before)
    return pairs[5], pairs[-6]


def summarise(result):
    lines = [f"{'metric':38} {'before (min..max)':>28} {'after (min..max)':>28} {'change':>8} {'likely range':>18} {'sees':>7}  verdict"]
    rows = METRICS + [("program size MB", None)]
    for name, take in rows:
        cells, mid, spread, seen = [], {}, {}, {}
        for side in SIDES:
            if take is None:
                values = [result["binary_bytes"][side] / 1e6]
            else:
                values = [take(r) for r in result["runs"] if r["side"] == side]
            seen[side] = values
            mid[side] = pct(values, .5)
            spread[side] = max(values) - min(values)
            cells.append(f"{mid[side]:.2f} ({min(values):.2f}..{max(values):.2f})")
        change = (mid["after"] - mid["before"]) / mid["before"] * 100 if mid["before"] else 0
        real = abs(change) > 5 and abs(mid["after"] - mid["before"]) > max(spread.values())
        verdict = ("better" if change < 0 else "WORSE") if real else "unchanged"
        # the smallest change this series could have called: over 5 % and over the spread
        sees = max(5.0, max(spread.values()) / mid["before"] * 100) if mid["before"] else 0
        note = "  (middle over 5 % worse)" if change > 5 and not real else ""
        found = likely_range(seen["before"], seen["after"]) if take else None
        span = f"{found[0]:+.1f}..{found[1]:+.1f}%" if found else "-"
        lines.append(f"{name:38} {cells[0]:>28} {cells[1]:>28} {change:+7.1f}% {span:>18} {sees:6.1f}%  {verdict}{note}")
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--before", required=True)
    ap.add_argument("--after", required=True)
    ap.add_argument("--work", required=True, help="an empty or missing directory")
    ap.add_argument("--out", help="raw result file (default <work>/raw.json)")
    ap.add_argument("--repo", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    ap.add_argument("--prebuilt", action="append", default=[], help="side=/path/to/karb")
    ap.add_argument("--runs", type=int, default=6, help="per side; the plan says 6")
    ap.add_argument("--quiet-load", type=float, default=0.3, help="one-minute load to start a run")
    ap.add_argument("--quiet-wait", type=float, default=600, help="longest wait for it, s")
    ap.add_argument("--requests", type=int, default=500)
    ap.add_argument("--screens", type=int, default=40)
    ap.add_argument("--starts", type=int, default=15)
    ap.add_argument("--settle", type=float, default=10)
    args = ap.parse_args()
    args.work = os.path.abspath(args.work)
    if os.path.exists(args.work) and os.listdir(args.work):
        sys.exit(f"{args.work} is not empty")
    os.makedirs(args.work, exist_ok=True)
    cores = sorted(os.sched_getaffinity(0))
    half = max(1, len(cores) // 2)
    args.cores = (set(cores[:half]), set(cores[half:] or cores))

    refs = {"before": args.before, "after": args.after}
    given = dict(p.split("=", 1) for p in args.prebuilt)
    binaries = {s: os.path.abspath(given[s]) if s in given else build(args.repo, refs[s], args.work, s)
                for s in SIDES}
    with open("/proc/meminfo") as f:
        total = int(f.readline().split()[1]) // 1024
    result = {
        "refs": {s: {"ref": refs[s], "commit": run(
            ["git", "-C", args.repo, "rev-parse", refs[s] + "^{commit}"]).strip()} for s in SIDES},
        "build": f"cargo build --release --locked, {TARGET}, default features; "
                 + run(["rustc", "--version"]).strip(),
        "machine": {"cores": len(cores), "server_cores": sorted(args.cores[0]),
                    "client_cores": sorted(args.cores[1]), "memory_mb": total,
                    "kernel": os.uname().release},
        "binary_bytes": {s: os.path.getsize(binaries[s]) for s in SIDES},
        "settings": {k: getattr(args, k) for k in ("runs", "requests", "screens", "starts", "settle", "quiet_load")},
        "runs": [],
    }
    packs = {}
    for count in (200, 10):
        packs[count], site = invented_pack(args.repo, args.before,
                                           os.path.join(args.work, f"pack{count}"), count)
        result.setdefault("site", site)
    js = os.path.join(args.work, "browser.js")
    with open(js, "w") as f:
        f.write(BROWSER_JS)
    order = []
    for i in range(args.runs):
        order += SIDES if i % 2 == 0 else SIDES[::-1]
    out = args.out or os.path.join(args.work, "raw.json")
    for number, side in enumerate(order, 1):
        password = secrets.token_urlsafe(18)
        row = one_run(args, side, binaries[side], packs, password, number, js)
        result["runs"].append(row)
        with open(out, "w") as f:
            json.dump(result, f, separators=(",", ":"))
        print(f"run {number} {side} done, load {row['machine']}", flush=True)
    print(summarise(result))
    with open(os.path.splitext(out)[0] + ".summary.txt", "w") as f:
        f.write(summarise(result) + "\n")


if __name__ == "__main__":
    main()
