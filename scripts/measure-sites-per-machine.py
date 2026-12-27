#!/usr/bin/env python3
"""How many Karbaft sites can one machine carry?

Starts N sites on this machine (one `karb serve` process and one SQLite file
each, from different packs with the packs' invented sample data), reads memory,
processor, open files and start time, then puts a light load on all of them.
Linux only, standard library only. For a throwaway machine: it starts many
processes. Nothing leaves 127.0.0.1.

    cargo build --release -p karb-server
    scripts/measure-sites-per-machine.py --karb target/release/karb --work /tmp/density

Each site gets --views page views and --forms form posts a minute. Each visitor
has its own X-Forwarded-For address, as behind the reverse proxy.
"""

import argparse
import asyncio
import json
import os
import random
import re
import shutil
import signal
import subprocess
import sys
import time
import urllib.parse

PACKS = ["dental", "salon", "restaurant", "law-office", "engineering",
         "handicrafts", "mobile-shop", "professional", "one-page", "dental-leads"]
TICK = os.sysconf("SC_CLK_TCK")
BASE_PORT = 20000


def cgroup_room():
    """MB left under this process's memory limit (cgroup v2 or v1), if it has one."""
    with open("/proc/self/cgroup") as f:
        lines = [line.strip().split(":", 2) for line in f]
    for _, controllers, path in lines:
        if "memory" in controllers.split(","):
            base, names = "/sys/fs/cgroup/memory" + path, ("memory.limit_in_bytes",
                                                           "memory.usage_in_bytes")
        elif not controllers:
            base, names = "/sys/fs/cgroup" + path, ("memory.max", "memory.current")
        else:
            continue
        try:
            with open(f"{base}/{names[0]}") as f:
                limit = int(f.read())
            with open(f"{base}/{names[1]}") as f:
                used = int(f.read())
            with open(f"{base}/memory.stat") as f:
                stat = dict(line.split() for line in f)
        except (OSError, ValueError):
            continue
        reclaimable = int(stat.get("total_inactive_file", stat.get("inactive_file", 0)))
        if limit < 1 << 50:
            return (limit - used + reclaimable) / 1048576
    return float("inf")


def meminfo(key="MemAvailable"):
    if key == "MemAvailable":
        return min(cgroup_room(), meminfo_line(key))
    return meminfo_line(key)


def meminfo_line(key):
    with open("/proc/meminfo") as f:
        for line in f:
            if line.startswith(key + ":"):
                return int(line.split()[1]) / 1024
    raise KeyError(key)


def cpu_seconds(pid):
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / TICK


def proc_memory(pid):
    out = {}
    with open(f"/proc/{pid}/smaps_rollup") as f:
        for line in f:
            parts = line.split()
            if parts[0] in ("Rss:", "Pss:", "Pss_Anon:", "Pss_File:"):
                out[parts[0][:-1].lower()] = int(parts[1]) / 1024
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            if line.startswith("Threads:"):
                out["threads"] = int(line.split()[1])
    out["fds"] = len(os.listdir(f"/proc/{pid}/fd"))
    return out


def file_handles():
    with open("/proc/sys/fs/file-nr") as f:
        return int(f.read().split()[0])


def pct(values, q):
    if not values:
        return float("nan")
    s = sorted(values)
    return s[min(len(s) - 1, int(round(q * (len(s) - 1))))]


async def request(port, method, path, ip, body=b"", timeout=15):
    async def go():
        reader, writer = await asyncio.open_connection("127.0.0.1", port)
        head = (f"{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n"
                f"X-Forwarded-For: {ip}\r\nConnection: close\r\n")
        if method == "POST":
            head += (f"Origin: http://127.0.0.1:{port}\r\n"
                     "Content-Type: application/x-www-form-urlencoded\r\n"
                     f"Content-Length: {len(body)}\r\n")
        writer.write(head.encode() + b"\r\n" + body)
        data = await reader.read()
        writer.close()
        status = int(data.split(b" ", 2)[1])
        return status, data
    return await asyncio.wait_for(go(), timeout)


def visitor_ip():
    return f"10.{random.randrange(256)}.{random.randrange(256)}.{random.randrange(1, 255)}"


def form_body(n, extra):
    # invented: the name says so and the number is a placeholder
    return urllib.parse.urlencode({
        **extra, "website": "", "name": f"آزمایشی {n}", "phone": f"0912000{n % 10000:04d}",
        "message": "پیام آزمایشی برای اندازه‌گیری"}).encode()


def read_form(page):
    """The first form's address, its hidden fields and a first choice per select."""
    found = re.search(r'<form[^>]*action="(/f/[^"]+)"[^>]*>(.*?)</form>', page, re.S)
    if not found:
        return None
    extra = dict(re.findall(r'<input type="hidden" name="([^"]+)" value="([^"]*)"', found[2]))
    for name, options in re.findall(r'<select name="([^"]+)"[^>]*>(.*?)</select>', found[2], re.S):
        extra[name] = re.search(r'<option value="([^"]+)"', options)[1]
    return found[1], extra


class Sites:
    def __init__(self, args):
        self.args = args
        self.procs = {}
        self.templates = {}
        self.sites = []  # (pack, config path, port)

    def config(self, path, data_dir, port):
        with open(path, "w") as f:
            f.write(f'data_dir = "{data_dir}"\nbind = "127.0.0.1:{port}"\n'
                    f'base_url = "http://127.0.0.1:{port}/"\n'
                    'timezone = "Asia/Tehran"\ntrust_proxy = true\n')

    def karb(self, *argv):
        return subprocess.run([self.args.karb, *argv], capture_output=True, text=True)

    def make_templates(self):
        rows = []
        for i, pack in enumerate(PACKS):
            data = os.path.join(self.args.work, "templates", pack)
            os.makedirs(data)
            cfg = data + ".toml"
            self.config(cfg, data, BASE_PORT - 100 + i)
            pack_dir = os.path.join(self.args.packs, pack)
            start = time.monotonic()
            done = self.karb("pack", "apply", "--config", cfg, "--pack", pack_dir, "--demo")
            demo = done.returncode == 0
            if not demo:
                done = self.karb("pack", "apply", "--config", cfg, "--pack", pack_dir)
            if done.returncode != 0:
                print(f"pack {pack} skipped: {done.stderr.strip()[:200]}")
                continue
            apply_s = time.monotonic() - start
            # the setup token on stdout is dropped unread
            self.karb("user", "create-owner", "--config", cfg, "--username", "owner",
                      "--setup-link")
            db = os.path.getsize(os.path.join(data, "karb.db"))
            self.templates[pack] = data
            rows.append({"pack": pack, "demo_data": demo,
                         "apply_s": round(apply_s, 2), "db_mb": round(db / 1e6, 2)})
        return rows

    def ensure(self, n):
        packs = list(self.templates)
        for i in range(len(self.sites), n):
            pack = packs[i % len(packs)]
            data = os.path.join(self.args.work, "sites", str(i))
            shutil.copytree(self.templates[pack], data)
            self.config(data + ".toml", data, BASE_PORT + i)
            self.sites.append((pack, data + ".toml", BASE_PORT + i))

    def spawn(self, i):
        log = open(os.path.join(self.args.work, "sites", f"{i}.log"), "w")
        p = subprocess.Popen([self.args.karb, "serve", "--config", self.sites[i][1]],
                             stdout=log, stderr=log, env={**os.environ, **self.args.site_env})
        log.close()
        # if the machine runs out of memory, the sites go first
        with open(f"/proc/{p.pid}/oom_score_adj", "w") as f:
            f.write("900")
        self.procs[i] = p

    async def wait_ready(self, indexes, limit=300):
        start = time.monotonic()
        waiting = set(indexes)
        while waiting:
            for i in list(waiting):
                if self.procs[i].poll() is not None:
                    raise RuntimeError(f"site {i} exited {self.procs[i].returncode}")
                try:
                    status, _ = await request(self.sites[i][2], "GET", "/healthz", "10.0.0.1",
                                              timeout=2)
                    if status == 200:
                        waiting.discard(i)
                except (OSError, asyncio.TimeoutError, IndexError, ValueError):
                    pass
            if time.monotonic() - start > limit:
                raise RuntimeError(f"{len(waiting)} sites not ready after {limit}s")
            await asyncio.sleep(0.02)
        return time.monotonic() - start

    def stop(self, indexes):
        for i in indexes:
            if self.procs[i].poll() is None:
                self.procs[i].send_signal(signal.SIGTERM)
        for i in indexes:
            try:
                self.procs[i].wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.procs[i].kill()
                self.procs[i].wait()
            del self.procs[i]

    async def routes(self):
        """Per pack: the public pages that answer 200 and one form address."""
        found = {}
        for i, (pack, _, port) in enumerate(self.sites):
            if pack in found or i not in self.procs:
                continue
            _, home = await request(port, "GET", "/", "10.0.0.2")
            links = sorted(set(re.findall(rb'href="(/[a-z0-9-]*)"', home)))
            pages, form = [], None
            for link in [b"/"] + [x for x in links if x != b"/"]:
                status, body = await request(port, "GET", link.decode(), "10.0.0.2")
                if status == 200:
                    pages.append(link.decode())
                    form = form or read_form(body.decode(errors="replace"))
            found[pack] = (pages, form)
        return found

    async def load(self, n, routes, seconds):
        plan = []
        for i in range(n):
            pack, _, port = self.sites[i]
            pages, form = routes[pack]
            for kind, per_minute in (("view", self.args.views), ("form", self.args.forms)):
                if kind == "form" and not form:
                    continue
                count = max(1, round(per_minute * seconds / 60))
                offset = random.random() * seconds / count
                for k in range(count):
                    path = random.choice(pages) if kind == "view" else form[0]
                    plan.append((offset + k * seconds / count, port, kind, path))
        plan.sort()
        times = {"view": [], "form": []}
        statuses = {}
        loop = asyncio.get_running_loop()
        start = loop.time()

        extras = {self.sites[i][2]: routes[self.sites[i][0]][1] for i in range(n)}

        async def one(k, at, port, kind, path):
            await asyncio.sleep(max(0, start + at - loop.time()))
            t = loop.time()
            try:
                status, _ = await request(port, "GET" if kind == "view" else "POST", path,
                                          visitor_ip(),
                                          b"" if kind == "view" else form_body(k, extras[port][1]))
            except (OSError, asyncio.TimeoutError, IndexError, ValueError) as e:
                status = type(e).__name__
            times[kind].append((loop.time() - t) * 1000)
            statuses[f"{kind} {status}"] = statuses.get(f"{kind} {status}", 0) + 1

        await asyncio.gather(*(one(k, *p) for k, p in enumerate(plan)))
        return times, statuses, loop.time() - start

    async def request_cost(self, routes, count=300):
        """Processor time of one page view and one form, on site 0, one at a time."""
        pack, _, port = self.sites[0]
        pages, form = routes[pack]
        out = {}
        for kind in ("view", "form"):
            if kind == "form" and not form:
                continue
            before, start = cpu_seconds(self.procs[0].pid), time.monotonic()
            for k in range(count):
                path = pages[k % len(pages)] if kind == "view" else form[0]
                await request(port, "GET" if kind == "view" else "POST", path, visitor_ip(),
                              b"" if kind == "view" else form_body(k, form[1]))
            out[kind] = {"cpu_ms": round((cpu_seconds(self.procs[0].pid) - before) * 1000 / count, 2),
                         "wall_ms": round((time.monotonic() - start) * 1000 / count, 2)}
        return out

    async def step(self, n):
        a = self.args
        self.ensure(n)
        self.stop(list(self.procs))
        handles_before, avail_before = file_handles(), meminfo()
        cpu_boot = time.monotonic()
        for i in range(n):
            self.spawn(i)
        await self.wait_ready(range(n))
        all_start = time.monotonic() - cpu_boot
        # one site restarted while the others run
        self.stop([n - 1])
        t = time.monotonic()
        self.spawn(n - 1)
        await self.wait_ready([n - 1])
        one_start = time.monotonic() - t
        await asyncio.sleep(a.settle)
        pids = [p.pid for p in self.procs.values()]
        c0, t0 = sum(map(cpu_seconds, pids)), time.monotonic()
        await asyncio.sleep(a.idle)
        idle_cpu = (sum(map(cpu_seconds, pids)) - c0) / (time.monotonic() - t0)
        mem = [proc_memory(p) for p in pids]
        row = {"n": n, "start_all_s": round(all_start, 2), "start_one_s": round(one_start, 2),
               "idle_cpu_cores": round(idle_cpu, 4),
               "rss_mb_each": round(sum(m["rss"] for m in mem) / n, 1),
               "pss_mb_each": round(sum(m["pss"] for m in mem) / n, 1),
               "pss_anon_mb_each": round(sum(m["pss_anon"] for m in mem) / n, 1),
               "pss_total_mb": round(sum(m["pss"] for m in mem)),
               "machine_used_mb": round(avail_before - meminfo()),
               "fds_each": round(sum(m["fds"] for m in mem) / n, 1),
               "threads_each": round(sum(m["threads"] for m in mem) / n, 1),
               "file_handles": file_handles() - handles_before}
        routes = await self.routes()
        c0 = sum(map(cpu_seconds, pids))
        times, statuses, took = await self.load(n, routes, a.load)
        mem = [proc_memory(p) for p in pids]
        row.update({
            "load_cpu_cores": round((sum(map(cpu_seconds, pids)) - c0) / took, 3),
            "load_pss_mb_each": round(sum(m["pss"] for m in mem) / n, 1),
            "load_fds_each": round(sum(m["fds"] for m in mem) / n, 1),
            "avail_after_load_mb": round(meminfo()),
            "requests": sum(statuses.values()), "statuses": statuses})
        for kind, v in times.items():
            row[f"{kind}_p50_ms"] = round(pct(v, 0.5), 1)
            row[f"{kind}_p95_ms"] = round(pct(v, 0.95), 1)
        if n == 1:
            row["request_cost"] = await self.request_cost(routes)
        return row


async def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--karb", required=True)
    ap.add_argument("--work", required=True, help="an empty or missing directory")
    ap.add_argument("--packs", default=os.path.join(os.path.dirname(__file__), "..", "packs"))
    ap.add_argument("--n", default="1,10,25,50,100,200,300,400,500,600,700")
    ap.add_argument("--views", type=float, default=6, help="page views per site per minute")
    ap.add_argument("--forms", type=float, default=1, help="form posts per site per minute")
    ap.add_argument("--load", type=float, default=60, help="seconds of load per step")
    ap.add_argument("--settle", type=float, default=20)
    ap.add_argument("--idle", type=float, default=30)
    ap.add_argument("--reserve-mb", type=float, default=1200,
                    help="never start more sites than leave this much memory free")
    ap.add_argument("--env", action="append", default=[], help="KEY=VALUE for every site")
    args = ap.parse_args()
    args.karb = os.path.abspath(args.karb)
    args.work = os.path.abspath(args.work)
    args.site_env = dict(e.split("=", 1) for e in args.env)
    if os.path.exists(args.work) and os.listdir(args.work):
        sys.exit(f"{args.work} is not empty")
    os.makedirs(os.path.join(args.work, "sites"), exist_ok=True)
    random.seed(1)
    os.sync()  # a just-built binary would otherwise count as private dirty memory

    sites = Sites(args)
    result = {"cores": os.cpu_count(), "memory_mb": round(meminfo("MemTotal")),
              "swap_mb": round(meminfo("SwapTotal")), "room_mb": round(meminfo()), "binary_mb": round(os.path.getsize(args.karb) / 1e6, 1),
              "site_env": args.site_env, "templates": sites.make_templates(), "steps": []}
    print(json.dumps(result), flush=True)
    per_site = None
    n = 0
    try:
        for n in [int(x) for x in args.n.split(",")]:
            capped = False
            if per_site:
                # what is running now is stopped first, so count it as free
                room = meminfo() + per_site * len(sites.procs) - args.reserve_mb
                if n * per_site > room:
                    n, capped = int(room / per_site), True
            row = await sites.step(n)
            result["steps"].append(row)
            print(json.dumps(row, ensure_ascii=False), flush=True)
            # the marginal cost of a site: private memory, plus what the kernel
            # holds for it (page tables, stacks, sockets)
            per_site = row["load_pss_mb_each"] + 1.5
            with open(os.path.join(args.work, "result.json"), "w") as f:
                json.dump(result, f, ensure_ascii=False, indent=1)
            if capped:
                print("stopping: the next step would not leave the memory reserve")
                break
    except (RuntimeError, OSError) as e:
        print(f"gave at n={n}: {e}")
    finally:
        sites.stop(list(sites.procs))


if __name__ == "__main__":
    asyncio.run(main())
