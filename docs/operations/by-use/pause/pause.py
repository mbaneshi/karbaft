#!/usr/bin/env python3
"""The outbox beside a gateway that takes messages and answers nothing: by use, on two programs, with a clock that is moved.

    cc -shared -fPIC -O2 -o /tmp/clock.so docs/operations/by-use/pause/clock.c -ldl
    CLOCK_SO=/tmp/clock.so scripts/by-use <old> <new> --features=leads,shop,studio,cad --dashboard=none \\
        -- python3 docs/operations/by-use/pause/pause.py

Bale and Kavenegar are stand-ins on this machine: no key, no address outside, no message to anybody. First what
does not concern the pause, on both programs, line by line: it has to be the same. Then the silence: rules, which
have to hold on the new program; the old one is shown beside the first of them. Exit 0: both are so.
"""
import concurrent.futures, datetime, difflib, http.server, json, os, re, socket, subprocess, sys, threading, time, urllib.parse
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "files"))
from files import Side, owner

UTC, LOCK = datetime.UTC, threading.Lock()
SILENT = ("drop", "hang", "504", "cut")


class Gateway(http.server.BaseHTTPRequestHandler):
    """Bale's sendMessage and Kavenegar's send and lookup. `mode[site, channel]` is how it behaves; `came` all it was sent."""
    mode, came, sites = {}, [], {}
    def do_GET(self): self.send(200, b'{"ok": true, "result": []}')
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length", 0))).decode(); g = Gateway
        bale = re.match(r"/bot1:invented-(\w+)/sendMessage", self.path); sms = re.match(r"/v1/invented-(\w+)/(.*)", self.path)
        if bale: site, channel, said = bale[1], "bale", json.loads(body); to, text = str(said["chat_id"]), said["text"]
        elif sms and "status.json" in sms[2]: return self.send(200, json.dumps({"return": {"status": 200}, "entries": []}).encode())
        elif sms: site, channel, said = sms[1], "sms", dict(urllib.parse.parse_qsl(body)); to, text = said.get("receptor", ""), said.get("message", said.get("token", ""))
        else: return self.send(404, b"{}")
        mode = g.mode.get((site, channel), "well")
        if mode == "well" and "[refused]" in text: mode = "refused"
        with LOCK: g.came.append((site, channel, to, text, mode, g.sites[site].now())); n = len(g.came)
        if mode == "drop": return self.cut()
        if mode == "hang": time.sleep(11.5); return self.cut()
        if mode == "cut": self.send_response(200); self.send_header("content-length", "90"); self.end_headers(); self.wfile.write(b'{"ok": true, "res'); return self.cut()
        if channel == "bale":
            what = {"well": (200, {"ok": True, "result": {"message_id": n}}), "refused": (400, {"ok": False, "error_code": 400, "description": "Bad Request: chat not found"}), "bad": (400, {"ok": False, "error_code": 400, "description": "Bad Request: message is too long"})}
            status, out = what.get(mode) or (int(mode), {"ok": False, "error_code": int(mode), "description": "no"})
        else:
            code = {"well": 200, "refused": 411, "bad": 413}.get(mode) or int(mode)
            status, out = code, {"return": {"status": code, "message": "x"}, "entries": [{"messageid": n, "status": 1}] if code == 200 else None}
        self.send(status, json.dumps(out).encode())
    def cut(self):
        self.close_connection = True
        try: self.wfile.flush(); self.connection.shutdown(socket.SHUT_RDWR)
        except OSError: pass
    def send(self, status, body):
        try: self.send_response(status); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
        except OSError: pass
    def log_message(self, *a): pass


class Site(Side):
    """A site of its own whose clock is moved, its gateways the stand-ins."""
    def __init__(self, side, port):
        super().__init__(side); self.id, self.moved, self.n, self.run, self.rules, self.texts = side.lower(), 0.0, 0, None, [], {}
        top = Path(os.environ["RECORD"]).parent; whole = self.data; self.top = top
        self.data = top / f"{self.id}-pause"; self.data.mkdir(); self.toml, self.by = top / f"{self.data.name}.toml", top / f"{self.data.name}.by"; self.by.write_text("0")
        key = top / f"{self.id}.key"; key.write_text(f"invented-{self.id}"); key.chmod(0o600)
        with socket.socket() as free: free.bind(("127.0.0.1", 0)); own = free.getsockname()[1]
        text = (top / f"{whole.name}.toml").read_text().replace(str(whole), str(self.data)).replace(self.host, f"127.0.0.1:{own}")
        self.toml.write_text(text + f'\n[bale]\ntoken = "1:invented-{self.id}"\napi_base = "http://127.0.0.1:{port}/"\n\n[[sms]]\nprovider = "kavenegar"\nkey_file = "{key}"\napi_base = "http://127.0.0.1:{port}/"\n\n[end_users]\n')
        self.host = f"127.0.0.1:{own}"; Gateway.sites[self.id] = self
    def start(self):
        self.stop(); self.run = subprocess.Popen([self.karb, "serve", "--config", self.toml], stdout=open(self.top / f"{self.data.name}.log", "a"), stderr=subprocess.STDOUT, env=dict(os.environ, CLOCK_BY=str(self.by), LD_PRELOAD=os.environ["CLOCK_SO"]))
        for _ in range(300):
            try:
                if self.raw("GET", "/healthz")[0] == 200: return
            except OSError: time.sleep(.2)
        raise SystemExit(f"{self.data.name} does not answer")
    def stop(self):
        if self.run: self.run.terminate(); self.run.wait(40); self.run = None
    def now(self): return datetime.datetime.now(UTC) + datetime.timedelta(seconds=self.moved)
    def on(self, seconds): self.moved += seconds; new = self.by.with_suffix(".new"); f = open(self.by, "r+"); f.write(f"{int(self.moved * 1000):<30}"); f.close()
    def until_at(self, moment): self.on((moment - self.now()).total_seconds())
    def mode(self, channel, how): Gateway.mode[self.id, channel] = how
    def queue(self, channel, *texts):
        """As `enqueue` writes them; gives the texts, each with a number of its own."""
        at, out = self.now().strftime("%Y-%m-%dT%H:%M:%S.") + f"{self.now().microsecond // 1000:03d}Z", []
        rows = []
        for t in texts: self.n += 1; text = f"{t} شمارهٔ {self.n:03d}"; out.append(text); self.texts[self.key(text)] = text; rows.append((f"00000000-0000-7000-8000-{self.n:012d}", channel, "4412" if channel == "bale" else "09120000000", text, at, at))
        import sqlite3
        c = sqlite3.connect(self.data / "karb.db", timeout=20)
        with c: c.executemany("INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at) VALUES (?, ?, ?, ?, 'pending', 0, ?, ?)", rows)
        c.close(); return out
    def came(self, channel=None):
        with LOCK: return [c for c in Gateway.came if c[0] == self.id and channel in (None, c[1])]
    @staticmethod
    def key(text): return f"00000000-0000-7000-8000-{int(text[-3:]):012d}"  # the text itself is emptied when it is old
    def row(self, text): return self.db("SELECT status, attempts, delivery, id FROM outbox WHERE id = ?", self.key(text))[0]
    def wait(self, what, real=16):
        end = time.monotonic() + real
        while time.monotonic() < end:
            if what(): return True
            time.sleep(.1)
        return bool(what())
    def rule(self, what, holds, more=""): self.rules.append((what, bool(holds), more)); return holds
    def list(self): return json.loads(self.raw("GET", "/v1/outbox/failures?limit=200", heads=[("cookie", self.boss)])[2])
    def settled(self): return not self.db("SELECT 1 FROM outbox WHERE status = 'pending' AND next_at <= ?", self.now().strftime("%Y-%m-%dT%H:%M:%S.999Z"))


TWO_RUNS = 11.5  # the job comes every five seconds


def calm(s):
    """Nothing here is a silence: the same on both."""
    say = lambda t: s.say(f"##### {t}")
    s.start(); s.boss = owner(s, "owner", "admin"); began = s.now()
    def look(what):
        s.say(f"[{what}] came:", *(f"{c} {t} ({m});" for _, c, _, t, m, _ in sorted(s.came()[s.told:], key=lambda c: c[1]))); s.told = len(s.came())
        for r in s.db("SELECT channel, body, status, attempts, delivery, provider, provider_id IS NOT NULL, last_error, sent_at IS NOT NULL, CASE status WHEN 'pending' THEN round((julianday(next_at) - julianday(created_at)) * 1440 - ?) END FROM outbox ORDER BY id", round((s.now() - began).total_seconds() // 10**9)): s.say("   ", r)
        l = s.list(); s.say("    the list:", l["total"], l["undelivered"], l["waiting"], *(json.dumps({k: v for k, v in i.items() if not k.endswith("_at")}, ensure_ascii=False, sort_keys=True) for i in sorted(l["items"], key=lambda i: i["id"])))
    s.told = 0
    for channel in ("bale", "sms"):
        say(f"{channel}: well, some refused"); s.queue(channel, "یک", "دو", "[refused] سه", "چهار", "پنج"); s.wait(s.settled); look("well")
        for how, steps in (("bad", ()), ("401", (610,)), ("403", (610,)), ("429", (31, 121)), ("503", (31, 121)), ("502", (31,)), ("500", (31, 121, 601, 3601, 21601))):
            say(f"{channel}: {how}"); s.mode(channel, how); s.queue(channel, "الف", "ب"); s.wait(lambda: len(s.came()) > s.told); s.wait(s.settled, 25); look(how)
            for step in steps:
                if step == steps[-1] and how != "500": s.mode(channel, "well")
                s.on(step); s.wait(lambda: len(s.came()) > s.told); s.wait(s.settled, 25); look(f"{how}, {step} s later")
            s.mode(channel, "well"); s.on(21700); s.wait(s.settled); look(f"{how}, well again")
        failed = s.db("SELECT id FROM outbox WHERE status = 'failed' AND channel = ? ORDER BY id DESC LIMIT 1", channel)[0][0]
        s.ask("sent again by hand", "POST", "/v1/commands/outbox.retry", who=s.boss, js={"id": failed}); s.ask("and once more", "POST", "/v1/commands/outbox.retry", who=s.boss, js={"id": failed}); s.wait(s.settled); look("by hand")
    s.stop()


def silent_start(s):
    s.start(); s.mode("bale", "drop"); s.first = len(s.came())
    s.bale = s.queue("bale", *["بله"] * 12); s.sms = s.queue("sms", *["پیامک"] * 5)
    s.wait(lambda: len(s.came("sms")) >= s.sms_before + 5); time.sleep(2 * TWO_RUNS)
    gone = [c for c in s.came("bale") if c[3] in s.bale]
    s.rule("in the first half minute of a silence one message is spent, the others wait", len(gone) == 1, f"{len(gone)} spent")
    s.rule("SMS goes on beside it", all(s.row(t)[0] == "sent" for t in s.sms))


def silence(s):
    spent = lambda: [c for c in s.came("bale") if c[3] in s.bale]
    def ended(text):
        """When the try was over: what the stand-in saw, and the ten seconds that Bale is waited for if it hangs."""
        s.wait(lambda: s.row(text)[0] != "pending", 20); c = [c for c in s.came() if c[3] == text][-1]; return c[5] + datetime.timedelta(seconds=10 if c[4] == "hang" else 0)
    def none_before_then_one(channel, began, minutes, name, early=20):
        """Nothing up to `early` seconds before the pause's end; after it one message."""
        n = len(s.came(channel)); s.until_at(began + datetime.timedelta(minutes=minutes, seconds=-early)); time.sleep(TWO_RUNS)
        held = len(s.came(channel)) == n; s.on(early); went = s.wait(lambda: len(s.came(channel)) > n)
        s.rule(name, held and went, f"held {held}, went on {went}"); return s.came(channel)[n][3] if went else None
    truth = lambda name: s.rule(f"the list says it truly: {name}", *listed(s))

    truth("one that may have arrived, eleven that wait"); began = ended(spent()[0][3]) if spent() else s.now()
    for n, (minutes, how) in enumerate(((1, "504"), (2, "cut"), (4, "hang"), (8, "drop"), (16, "504"), (30, "drop"), (30, "drop")), 1):
        s.mode("bale", how); text = none_before_then_one("bale", began, minutes, f"pause {n} is {minutes} min, then one message ({how})")
        if text: began = ended(text); s.rule(f"  and it ends as 'may have arrived' ({how})", s.row(text)[:3] == ("failed", 1, "unknown"), str(s.row(text)[:3]))
    at = [c[5] + datetime.timedelta(seconds=10 if c[4] == "hang" else 0) for c in spent()]; gaps = [round((c[5] - a).total_seconds()) for a, c in zip(at, spent()[1:])]
    s.rule("by the gateway's clock none came before its pause was over", len(gaps) == 7 and all(m * 60 <= g <= m * 60 + 40 for m, g in zip((1, 2, 4, 8, 16, 30, 30), gaps)), f"seconds between: {gaps}"); truth("eight that may have arrived, four that wait")
    s.rule("each was sent once", len(spent()) == len({c[3] for c in spent()}) == 8, f"{len(spent())}")

    first, n = spent()[0][3], len(s.came()); s.ask("by hand", "POST", "/v1/commands/outbox.retry", who=s.boss, js={"id": s.row(first)[3]}); s.mode("bale", "well"); more = s.queue("sms", "در میان مکث", "در میان مکث")
    s.wait(lambda: all(s.row(t)[0] == "sent" for t in more)); time.sleep(TWO_RUNS)
    s.rule("'send again' by hand waits for the pause too, SMS does not", len(s.came()) == n + 2 and s.row(first)[0] == "pending"); truth("the one sent again is no longer in it")
    s.until_at(began + datetime.timedelta(minutes=30, seconds=1)); s.wait(lambda: not s.db("SELECT 1 FROM outbox WHERE status = 'pending'"))
    s.rule("the pause ends by itself and all that waited goes out", all(s.row(t)[0] == "sent" for t in s.bale if t not in {c[3] for c in spent()[:8]} | {first}) and s.row(first)[0] == "sent")
    s.rule("none twice, but the one sent again by hand", sorted(t for t in {c[3] for c in spent()} if sum(c[3] == t for c in spent()) > 1) == [first])

    def spend(how="drop", text="خاموش"): s.mode("bale", how); t = s.queue("bale", text)[0]; return t, ended(t)
    t, began = spend(); s.mode("bale", "well"); after = s.queue("bale", "[refused] پس از", "پس از", "پس از")
    none_before_then_one("bale", began, 1, "after a clear answer the count begins anew: 1 min"); s.wait(lambda: s.row(after[2])[0] == "sent", 8)
    s.rule("a refusal is an answer too: the next ones follow at once", [s.row(x)[0] for x in after] == ["failed", "sent", "sent"] and s.row(after[0])[2] is None); truth("a refused one is not 'may have arrived'")
    t, began = spend(); s.mode("bale", "503"); x = s.queue("bale", "سرور خراب")[0]; none_before_then_one("bale", began, 1, "a pause of 1 min again after the refusal"); s.wait(lambda: s.row(x)[1] == 1, 5)
    s.rule("a broken gateway (503) is tried again later, not given up", s.row(x)[:3] == ("pending", 1, None)); s.mode("bale", "drop"); s.on(31); began = ended(x)
    s.queue("bale", "پس از ۵۰۳"); s.mode("bale", "well"); none_before_then_one("bale", began, 2, "and it leaves the count: the next pause is 2 min")
    s.rule("  the one tried again was finished once", s.row(x)[:3] == ("failed", 2, "unknown"))

    t, began = spend(); old = s.queue("bale", "پیش از برگشتِ ساعت")[0]; s.mode("bale", "well"); s.on(-7200); new = s.queue("bale", "پس از برگشتِ ساعت")[0]
    s.rule("the clock set back two hours: the pause does not last two hours", s.wait(lambda: s.row(new)[0] == "sent")); s.rule("  one queued before that is not lost, it waits for its time", s.row(old)[0] == "pending"); s.on(7200); s.rule("  and goes when the clock is right again", s.wait(lambda: s.row(old)[0] == "sent"))
    t, began = spend(); s.mode("bale", "well"); s.on(-1500); x = s.queue("bale", "ساعت ۲۵ دقیقه عقب")[0]; time.sleep(TWO_RUNS); held = s.row(x)[0] == "pending"; s.on(26 * 60 - 25); time.sleep(1); s.on(30); went = s.wait(lambda: s.row(x)[0] == "sent")
    s.rule("set back by 25 minutes in a pause of one: it ends after 26, under the 30", held and went, f"held {held}, went {went}")
    t, began = spend(); s.mode("bale", "well"); s.on(-1800); x = s.queue("bale", "ساعت ۳۰ دقیقه عقب")[0]; s.rule("set back by 30: longer than the longest pause, so not believed", s.wait(lambda: s.row(x)[0] == "sent")); s.on(1800); s.wait(s.settled)

    t, began = spend(); n = len(s.came("bale")); s.queue("bale", *["راه‌اندازی دوباره"] * 3); s.start(); s.wait(lambda: len(s.came("bale")) > n); time.sleep(TWO_RUNS)
    s.rule("a restart forgets the pause: one more is spent, not all", len(s.came("bale")) == n + 1, f"{len(s.came('bale')) - n}"); s.mode("bale", "well"); s.on(70); s.wait(s.settled)

    s.mode("sms", "drop"); n = len(s.came("sms")); sms, bale = s.queue("sms", *["پیامک خاموش"] * 4), s.queue("bale", *["بله می‌رود"] * 3); s.wait(lambda: all(s.row(t)[0] == "sent" for t in bale)); time.sleep(TWO_RUNS)
    s.rule("SMS silent: one spent, Bale goes on", len(s.came("sms")) == n + 1 and all(s.row(t)[0] == "sent" for t in bale)); truth("SMS")
    s.mode("sms", "well"); n = len(s.came("sms")); st = s.ask("a sign-in code", "POST", "/u/sign-in", b"phone=09120001234", "", "application/x-www-form-urlencoded")[0]; s.wait(lambda: len(s.came("sms")) > n, 5)
    s.rule("a sign-in code goes out in the middle of the pause", len(s.came("sms")) == n + 1 and s.came("sms")[-1][2].endswith("9120001234"), f"answer {st}"); s.on(65)
    s.rule("  and the waiting SMS after it", s.wait(lambda: [s.row(t)[0] for t in sms] == ["failed", "sent", "sent", "sent"]))

    s.on(3600); s.wait(s.settled); all_came = [c for c in s.came() if "شمارهٔ" in c[3]][s.first:]; mine = [(s.texts[i], *rest) for i, *rest in s.db("SELECT id, status, delivery, attempts FROM outbox WHERE id > ? ORDER BY id", s.from_id) if i in s.texts]
    taken = lambda t: sum(c[3] == t and c[4] in SILENT + ("well",) for c in all_came)
    s.rule("nothing is lost: each is sent, refused or 'may have arrived', none waits", all(st == "sent" or (st == "failed" and (d == "unknown" or "[refused]" in b)) for b, st, d, _ in mine), f"{len(mine)} messages")
    s.rule("nothing twice: the gateway took each once, the one by hand twice", {b: taken(b) for b, *_ in mine if taken(b) != (0 if "[refused]" in b else 1)} == {first: 2}); truth("at the end")
    s.stop()


def listed(s):
    """The owner's list against what the stand-in saw and what the rows are."""
    l = s.list(); by = {i["id"]: i for i in l["items"]}; waits = s.db("SELECT count(*) FROM outbox WHERE status = 'pending'")[0][0]
    last = {}
    for c in s.came(): last[c[3]] = c[4]
    rows = [(i, s.texts[i], st) for i, st in s.db("SELECT id, status FROM outbox") if i in s.texts]; wrong = [b for i, b, st in rows if (st == "failed") != (i in by) or (i in by and by[i]["unknown"] != (last.get(b) in SILENT))]
    return not wrong and l["waiting"] == waits and l["total"] == len([1 for r in rows if r[2] == "failed"]), f"{l['total']} in it, {sum(i['unknown'] for i in l['items'])} may have arrived, {l['waiting']} wait; wrong: {wrong[:3]}"


def walk(s):
    calm(s); s.on(60); s.from_id = s.db("SELECT max(id) FROM outbox")[0][0]; s.sms_before = len(s.came("sms")); s.calm_lines = len(s.log)
    if "CALM_ONLY" in os.environ: return s.stop()
    silent_start(s)
    if s.id == "new": silence(s)
    s.stop()


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Gateway); threading.Thread(target=server.serve_forever, daemon=True).start()
    sites = [Site(side, server.server_address[1]) for side in ("OLD", "NEW")]
    try:
        with concurrent.futures.ThreadPoolExecutor(2) as pool: list(pool.map(walk, sites))
    finally:
        for s in sites: s.stop(); (s.top / f"pause-{s.id}.log").write_text("\n".join(s.log) + "\n\n" + "\n".join(map(str, s.rules)) + "\n" + "\n".join(map(str, s.came())) + "\n")
    logs = [s.log[:s.calm_lines] for s in sites]
    differ = [x for x in difflib.unified_diff(*logs, "old", "new", lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
    said = [f"Without a silence: {len(logs[0])} and {len(logs[1])} lines written down, {len(differ)} differ."] + [f"- {s.id}: {'holds' if ok else 'DOES NOT HOLD'} | {what}{' | ' + more if more else ''}" for s in sites for what, ok, more in s.rules]
    print("\n".join(said)); [print(x[:400]) for x in differ[:30]]
    with open(os.environ["RECORD"], "a") as f: f.write("\n".join(said) + "\n")
    return 1 if differ or not all(ok for s in sites if s.id == "new" for _, ok, _ in s.rules) else 0


if __name__ == "__main__": sys.exit(main())
