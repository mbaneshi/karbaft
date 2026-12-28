"""2026-12-28-restart-behind-caddy.py OUT KARB CADDY OUTAGE ROUNDS [PARALLEL]: how long visitors are away while karb restarts behind Caddy.
One karb per round, all variants in front of that same karb, so every variant sees the same restart. OUTAGE = seconds between the
old program's end and the new one's start (backup, slow stop); 0 = plain restart. The restart comes at an even spread of phases
of Caddy's 30 s health clock: round i at 1.5 + 30*i/ROUNDS seconds after Caddy's start. A visitor comes every half second, on a new connection."""
import asyncio, json, os, signal, subprocess, sys, time, socket
from pathlib import Path
out, karb, caddy, outage, rounds = Path(sys.argv[1]), sys.argv[2], sys.argv[3], float(sys.argv[4]), int(sys.argv[5])
par = int(sys.argv[6]) if len(sys.argv) > 6 else 5
V = {"1 as today": "health_uri /healthz", "2 no health_uri": "", "3 no health_uri, try 10s": "lb_try_duration 10s",
     "4 health_interval 2s": "health_uri /healthz\n\t\thealth_interval 2s", "5 no health_uri, try 30s": "lb_try_duration 30s",
     "6 health_uri, try 30s": "health_uri /healthz\n\t\tlb_try_duration 30s", "7 interval 2s, try 30s": "health_uri /healthz\n\t\thealth_interval 2s\n\t\tlb_try_duration 30s"}
def free():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p
async def ask(port, log, t0, method="GET", path="/", limit=60):
    t = time.monotonic(); code = 0
    try:
        async with asyncio.timeout(limit):
            r, w = await asyncio.open_connection("127.0.0.1", port)
            w.write(f"{method} {path} HTTP/1.1\r\nHost: site.test\r\nConnection: close\r\nContent-Length: 0\r\n\r\n".encode()); await w.drain()
            line = await r.readline(); code = int(line.split()[1]); await r.read(); w.close()
    except Exception: pass
    log.append((round(t - t0, 2), code, round(time.monotonic() - t, 2)))
async def round_(i, sem):
    async with sem:
        d = out / f"r{i}"; d.mkdir(parents=True); port = free(); procs = []; tasks = []
        (d / "karb.toml").write_text(f'bind = "127.0.0.1:{port}"\ndata_dir = "{d}/data"\nbase_url = "http://site.test"\n')
        env = {**os.environ, "RUST_LOG": "info", "HOME": str(d), "XDG_DATA_HOME": str(d), "XDG_CONFIG_HOME": str(d)}
        start = lambda: subprocess.Popen([karb, "serve", "--config", d / "karb.toml"], stdout=open(d / "karb.log", "a"), stderr=subprocess.STDOUT, env=env)
        async def up():
            for _ in range(600):
                l = []; await ask(port, l, 0, path="/healthz", limit=3)
                if l[0][1] == 200: return
                await asyncio.sleep(.05)
            raise RuntimeError("karb not up")
        k = start()
        try:
            await up(); ports = {n: free() for n in V}; ports["0 karb itself"] = port
            for n in V:
                f = d / f"c{n[0]}"; block = f"\n\t\t{V[n]}" if V[n] else ""
                f.write_text(f"{{\n\tadmin off\n\tauto_https off\n}}\nhttp://site.test:{ports[n]} {{\n\tencode zstd gzip\n\treverse_proxy 127.0.0.1:{port} {{{block}\n\t}}\n}}\n")
                procs.append(subprocess.Popen([caddy, "run", "--config", f, "--adapter", "caddyfile"], stdout=open(d / f"c{n[0]}.log", "w"), stderr=subprocess.STDOUT, env=env))
            t0 = time.monotonic(); at = 1.5 + 30 * i / rounds
            logs = {n: [] for n in ports}; posts = {n: [] for n in ports}; stop = asyncio.Event()
            async def visitors(n):
                x = t0 + 1
                while not stop.is_set():
                    await asyncio.sleep(max(0, x - time.monotonic())); tasks.append(asyncio.create_task(ask(ports[n], logs[n], t0))); x += .5
            v = [asyncio.create_task(visitors(n)) for n in ports]
            await asyncio.sleep(at + 1 - (time.monotonic() - t0)); off = time.monotonic() - t0
            k.send_signal(signal.SIGTERM); await asyncio.to_thread(k.wait); stopped = time.monotonic() - t0
            await asyncio.sleep(.3)
            tasks += [asyncio.create_task(ask(ports[n], posts[n], t0, "POST", "/no-such-form")) for n in ports]
            await asyncio.sleep(max(0, outage - .3)); k = start(); await up(); back = time.monotonic() - t0
            await asyncio.sleep(33); stop.set(); await asyncio.gather(*v); await asyncio.gather(*tasks)
        finally:
            for p in procs + [k]: p.kill(); p.wait()
        return {"round": i, "off": off, "stopped": stopped, "back": back, "logs": logs, "posts": posts}
async def main():
    sem = asyncio.Semaphore(par); return await asyncio.gather(*(round_(i, sem) for i in range(rounds)))
res = asyncio.run(main()); (out / "result.json").write_text(json.dumps(res))
print(f"outage {outage}: program away s:", [round(r["back"] - r["off"], 1) for r in res], "of it stopping:", [round(r["stopped"] - r["off"], 2) for r in res])
print("variant | visitors with an error: mean, worst | away for visitors s: mean, worst | after the program was back s: worst | longest wait of a served visitor s | codes | POST during")
for n in ["0 karb itself", *V]:
    e, a, x, w, codes, pc = [], [], [], [], {}, {}
    for r in res:
        bad = sorted(l for l in r["logs"][n] if l[1] != 200)
        assert any(l[1] == 200 for l in r["logs"][n]), (n, r["round"])
        if n[0] != "0": assert all(l[0] >= r["off"] - .6 for l in bad), (n, bad[:3], r["off"])
        end = max((l[0] + l[2] for l in bad), default=0); first = bad[0][0] if bad else 0
        e.append(len(bad)); a.append(bad[-1][0] - first + .5 if bad else 0); x.append(max(0, end - r["back"]) if bad else 0)
        w.append(max(l[2] for l in r["logs"][n] if l[1] == 200))
        for l in bad: codes[l[1]] = codes.get(l[1], 0) + 1
        for l in r["posts"][n]: pc[l[1]] = pc.get(l[1], 0) + 1
    m = lambda l: round(sum(l) / len(l), 1)
    print(f"{n} | {m(e)}, {max(e)} | {m(a)}, {max(a):.1f} | {max(x):.1f} | {max(w):.1f} | {codes} | {pc}")
