#!/usr/bin/env python3
"""2026-12-28-v0.18.50-hub.py OUT OLD_KARB NEW_KARB OLD_HUB NEW_HUB [PLANT]: the Bale hub there and back, with two real sites.
Bale and the AI model are stand-ins on this machine; all data is invented. The same conversation is held by a
control (the old programs all the way) and by three update orders, and what people read, what the hub stores and
what the sites store must be the same. PLANT: link | offset | conversation | wrong-reply, put in before the way back."""
import json, os, re, shutil, signal, socket, sqlite3, subprocess, sys, tempfile, threading, time, urllib.request, urllib.error
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
out, OK, NK, OH, NH, *rest = sys.argv[1:]
PLANT = rest[0] if rest else ""
out = Path(out); out.mkdir(parents=True, exist_ok=True)
KARB, HUB = {"old": OK, "new": NK}, {"old": OH, "new": NH}
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"
n_ok = n_bad = 0
def check(name, ok, detail=""):
    global n_ok, n_bad
    n_ok += bool(ok); n_bad += not ok
    print(("PASS " if ok else "FAIL ") + name + ("" if ok or detail == "" else f"  [{str(detail)[:900]}]"), flush=True)
def port():
    with socket.socket() as s: s.bind(("127.0.0.1", 0)); return s.getsockname()[1]
def mask(s):
    s = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<uuid>", s)
    s = re.sub(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d(:\d\d)?(\.\d+)?(Z|\+\d\d:\d\d)?", "<at>", s)
    s = re.sub(r"127\.0\.0\.1:\d+", "<host>", s)
    return re.sub(r"(?<![A-Za-z0-9_-])[A-Za-z0-9_-]{40,}(?![A-Za-z0-9_-])", "<secret>", s)

class World:
    """One run: two sites, one hub, a Bale and a model of its own."""
    def __init__(w, name):
        w.name, w.dir = name, Path(tempfile.mkdtemp(prefix=f"hub-{name}-"))
        w.updates, w.sent, w.lock, w.seen, w.fail_next, w.next, w.polls = [], [], threading.Lock(), [], 0, 100, 0
        w.slow, w.pages, w.jar, w.procs = threading.Event(), {}, {}, {}
        w.bale = w.serve(w.bale_answer); w.ai = w.serve(w.ai_answer)
        w.sites = {}
        for s in ("aftab", "mahtab"):
            d = w.dir / s; (d / "data").mkdir(parents=True); p = port(); w.sites[s] = p
            (d / "karb.toml").write_text(f'data_dir = "{d}/data"\nbind = "127.0.0.1:{p}"\nbase_url = "https://{s}.example.com/"\ntrust_proxy = false\n'
                f'[bot]\nsite_prefix = "{s}"\n[[ai]]\nid = "m"\napi_base = "http://127.0.0.1:{w.ai}/v1/{s}"\nmodel = "x"\nlocal = true\n')
            os.chmod(d / "karb.toml", 0o600)
        (w.dir / "token").write_text("1:abc"); os.chmod(w.dir / "token", 0o600)
        (w.dir / "hub.toml").write_text(f'db_path = "{w.dir}/hub.db"\nbale_token_file = "{w.dir}/token"\nbale_api_base = "http://127.0.0.1:{w.bale}/"\n' +
            "".join(f'[[sites]]\nid = "{s}"\nbase_url = "http://127.0.0.1:{p}"\n' for s, p in w.sites.items()))
        os.chmod(w.dir / "hub.toml", 0o600)
    def serve(w, answer):
        class H(BaseHTTPRequestHandler):
            def log_message(self, *a): pass
            def do(self):
                body = self.rfile.read(int(self.headers.get("content-length") or 0))
                code, js = answer(self.path, json.loads(body) if body else None)
                b = json.dumps(js).encode()
                try:
                    self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
                except OSError: pass
            do_GET = do_POST = do
        h = ThreadingHTTPServer(("127.0.0.1", 0), H); h.daemon_threads = True
        threading.Thread(target=h.serve_forever, daemon=True).start()
        return h.server_address[1]
    def bale_answer(w, path, js):
        with w.lock:
            if "getUpdates" in path:
                w.polls += 1
                off = int(re.search(r"offset=(-?\d+)", path)[1])
                return 200, {"ok": True, "result": [u for u in w.updates if u["update_id"] >= off]}
            if w.fail_next: w.fail_next -= 1; w.sent.append((str(js["chat_id"]), "(Bale answered 500) " + js["text"])); return 500, {"ok": False, "description": "down"}
            w.sent.append((str(js["chat_id"]), js["text"])); return 200, {"ok": True, "result": {"message_id": len(w.sent)}}
    def ai_answer(w, path, js):
        site = path.split("/")[2]; ms = js["messages"]
        user = [m for m in ms if m["role"] == "user"][-1]["content"]; user = user if isinstance(user, str) else json.dumps(user, ensure_ascii=False)
        talk = [m["role"] for m in ms if m["role"] in ("user", "assistant", "tool")]
        with w.lock: w.seen.append((site, mask(user), len(talk), sorted(t["function"]["name"] for t in js.get("tools") or [])))
        if "آهسته" in user: w.slow.set(); time.sleep(4)
        if "تیتر" in user and talk[-1] != "tool":
            m = {"role": "assistant", "content": "", "tool_calls": [{"id": f"c{len(talk)}", "type": "function", "function": {"name": "page__set_block",
                 "arguments": json.dumps({"page_id": w.pages[site], "block_id": "hero", "props": {"title": "تیتر " + str(len(talk))}})}}]}
        else:
            m = {"role": "assistant", "content": f"**پاسخ {site}** پس از {len(talk)} پیام:\n\n- یک\n- دو" + ("\nسطر بلند." * 700 if "بلند" in user else "")}
        return 200, {"id": "x", "model": "x", "choices": [{"index": 0, "finish_reason": "stop", "message": m}], "usage": {"prompt_tokens": 100, "completion_tokens": 20, "total_tokens": 120}}
    def http(w, site, method, path, js=None, as_=""):
        h = {"content-type": "application/json", "sec-fetch-site": "same-origin"}
        if site + as_ in w.jar: h["cookie"] = w.jar[site + as_]
        r = urllib.request.Request(f"http://127.0.0.1:{w.sites[site]}{path}", json.dumps(js).encode() if js is not None else None, h, method=method)
        try:
            with urllib.request.urlopen(r, timeout=30) as a: b = a.read(); return a.status, a.headers, json.loads(b) if b[:1] in (b"{", b"[") else b
        except urllib.error.HTTPError as e: return e.code, e.headers, e.read().decode()
    def cli(w, which, site, *a, inp=None):
        r = subprocess.run([KARB[which], *a, "--config", w.dir / site / "karb.toml"], input=inp, capture_output=True, text=True)
        assert r.returncode == 0, (a, r.stderr[-600:])
    def start(w, what, which):
        log = open(w.dir / f"{what}.log", "a")
        cmd = [HUB[which], "--config", w.dir / "hub.toml"] if what == "hub" else [KARB[which], "serve", "--config", w.dir / what / "karb.toml"]
        if what == "hub":
            c = subprocess.run([HUB[which], "--config", w.dir / "hub.toml", "check"], capture_output=True, text=True); assert c.stdout.strip() == "ok", c.stderr
        w.procs[what] = subprocess.Popen(cmd, stdout=log, stderr=log); before = w.polls
        for _ in range(200):
            assert w.procs[what].poll() is None, (what, (w.dir / f"{what}.log").read_text()[-1500:])
            try:
                if (w.polls > before) if what == "hub" else w.http(what, "GET", "/healthz")[0] == 200: return
            except OSError: pass
            time.sleep(0.1)
        raise SystemExit(f"{what} does not come up")
    def stop(w, what, sig=signal.SIGTERM):
        p = w.procs.pop(what); p.send_signal(sig); p.wait(40)
    def say(w, user, text, chat="private", replies=1):
        """A person writes to the bot; waits until the hub has recorded an end for it and the replies are out."""
        with w.lock:
            w.next += 1; i = w.next; had = len(w.sent)
            w.updates.append({"update_id": i, "message": {"message_id": i, "from": {"id": int(user)}, "chat": {"id": int(user), "type": chat}, "text": text}})
        end = time.time() + 40
        while time.time() < end:
            if w.state(i) in ("done", "ignored") and len(w.sent) >= had + replies: break
            time.sleep(0.05)
        time.sleep(0.15)
        with w.lock: got = [t for _, t in w.sent[had:]]
        return got
    def q(w, sql, a=(), db=None):
        c = sqlite3.connect(f"file:{db or w.dir / 'hub.db'}?mode=ro", uri=True, timeout=10)
        try: return c.execute(sql, a).fetchall()
        finally: c.close()
    def state(w, i): r = w.q("SELECT state FROM update_log WHERE update_id = ?", (i,)); return r[0][0] if r else None
    def code(w, site, as_=""): s, _, b = w.http(site, "POST", "/v1/bot/link-codes", as_=as_); assert s == 200, (s, b); return b["code"]
    def stored(w):
        got = {"hub." + t: sorted(mask(repr(r)) for r in w.q(f"SELECT * FROM {t}")) for t in ("meta", "update_log", "link", "selection", "conversation")}
        got["hub.schema"] = sorted(repr(r) for r in w.q("SELECT type, name, sql FROM sqlite_master"))
        for s in w.sites:
            db = w.dir / s / "data" / "karb.db"
            for (t,) in w.q("SELECT name FROM sqlite_master WHERE type='table' AND (name LIKE 'bot_%' OR name LIKE 'agent_%' OR name LIKE 'wallet%' OR name IN ('changeset','event_log'))", db=db):
                cols = [c[1] for c in w.q(f"PRAGMA table_info({t})", db=db) if c[1] not in ("hash", "prev_hash", "duration_ms", "latency_ms", "code_hash", "token_hash", "seq")]
                got[f"{s}.{t}"] = sorted(mask(repr(r)) for r in w.q("SELECT " + ",".join(f'"{c}"' for c in cols) + f" FROM {t}", db=db))
        return got

    def interrupted(w, user):
        w.slow.clear()
        with w.lock: w.next += 1; i = w.next; w.updates.append({"update_id": i, "message": {"message_id": i, "from": {"id": int(user)}, "chat": {"id": int(user), "type": "private"}, "text": "آهسته بگو"}})
        assert w.slow.wait(20), ("the slow turn did not reach the model", w.sent[-6:])
        w.stop("hub", signal.SIGKILL); time.sleep(5)
        return w.state(i)

    def run(w, steps):
        """steps: four (hub, site) pairs of old/new."""
        A, B = "4242", "5151"; log = []
        def note(who, text, **k): got = w.say(who, text, **k); log.append((who, mask(text), [mask(g) for g in got])); return got
        for s in w.sites:
            w.cli(steps[0][1], s, "migrate"); w.cli(steps[0][1], s, "user", "add", "--username", "owner", "--role", "admin", inp="pw-1234567890\n")
            w.cli(steps[0][1], s, "user", "add", "--username", "second", "--role", "admin", inp="pw-1234567890\n")
            w.cli(steps[0][1], s, "wallet", "topup", "5000000", "--ref", "seed")
        for k, (hub, site) in enumerate(steps):
            for s in w.sites:
                w.cli(site, s, "migrate"); w.start(s, site)
                if k == 0:
                    st, h, _ = w.http(s, "POST", "/v1/auth/login", {"username": "owner", "password": "pw-1234567890"}); assert st == 204, st
                    w.jar[s] = h["set-cookie"].split(";")[0]
                    st, h, _ = w.http(s, "POST", "/v1/auth/login", {"username": "second", "password": "pw-1234567890"}, as_="2"); assert st == 204, st
                    w.jar[s + "2"] = h["set-cookie"].split(";")[0]
                    st, _, b = w.http(s, "POST", "/v1/entities/page", {"data": {"slug": "home", "title": "خانه", "published": True, "doc": {"sections": [{"blocks": [{"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]}]}}})
                    assert st == 200, b; w.pages[s] = b["id"]
            had = len(w.sent)
            w.start("hub", hub); time.sleep(0.5)
            log.append((f"start {k + 1}", "", [mask(t) for _, t in w.sent[had:]]))
            if k: check(f"{w.name} step {k + 1} ({hub} hub, {site} sites): the interrupted message is answered once with the ask to send it again", len(w.sent) - had == 1, w.sent[had:])
            if k == 0:
                note(A, "سلام"); note(A, "aftab-000000"); note(A, "سلام در گروه", chat="group", replies=0)
                fa = w.code("aftab").translate(str.maketrans("0123456789", "۰۱۲۳۴۵۶۷۸۹")); w.say(A, "\u200f" + fa)
                log.append((A, "link aftab", [mask(w.sent[-1][1])]))
                one = note(A, "چه خبر؟"); check(f"{w.name}: the first message is answered by the site", "پاسخ aftab پس از 1 پیام" in one[0].replace("*", ""), one)
                two = note(A, "تیتر را عوض کن", replies=2); check(f"{w.name}: a change is proposed with its link", len(two) == 2 and "aftab.example.com" in two[1], two)
                w.say(A, w.code("mahtab")); log.append((A, "link mahtab", [mask(w.sent[-1][1])]))
                note(A, "/sites"); note(A, "در سایت دوم"); note(A, "/use 1")
            elif k == 1:
                r = note(A, "ادامه بده"); check(f"{w.name} step 2: the conversation goes on with its history", re.search(r"پس از ([5-9]|\d\d) پیام", r[0]), r)
                note(A, "/sites"); note(A, "/use 2"); note(A, "بلند بگو", replies=2)
                w.say(B, w.code("aftab", "2")); log.append((B, "link aftab", [mask(w.sent[-1][1])]))
                note(B, "من تازه‌ام"); note(B, "تیتر تازه", replies=2)
                w.fail_next = 1; note(B, "این پاسخ نمی‌رسد")
            elif k == 2:
                r = note(B, "هنوز هستم؟"); check(f"{w.name} step 3: a link made after the update still works", "پاسخ aftab" in r[0], r)
                r = note(A, "و من؟"); check(f"{w.name} step 3: the site chosen after the update is still chosen", "پاسخ mahtab" in r[0], r)
                note(A, "/unlink"); note(A, "/sites"); note(A, "تیتر سوم", replies=1)
                if len(w.updates) and w.state(w.next) == "done": pass
                note(A, "/use 1"); note(A, "باز هم")
            else:
                note(A, "/sites"); note(B, "باز هم سلام"); note(B, "/unlink"); note(B, "کسی هست؟"); note(A, "پایان")
            if k < 3:
                st = w.interrupted(A); check(f"{w.name} step {k + 1}: the hub was killed in the middle of a message", st == "processing", st)
                if w.name != "control" and k == 1 and PLANT:
                    c = sqlite3.connect(w.dir / "hub.db")
                    n = {"link": "DELETE FROM link WHERE bale_user_id = '5151'", "offset": "UPDATE meta SET v = CAST(v AS INTEGER) - 3 WHERE k LIKE '%offset%'",
                         "conversation": "DELETE FROM conversation", "wrong-reply": "UPDATE selection SET link_id = (SELECT id FROM link WHERE site_id = 'aftab' AND bale_user_id = '4242')"}[PLANT]
                    rows = c.execute(n).rowcount; c.commit(); c.close(); print(f"INFO PLANTED {PLANT}: {rows} rows"); assert rows
            else: w.stop("hub")
            for s in w.sites: w.stop(s)
        for s in w.sites:
            r = subprocess.run([KARB[steps[-1][1]], "audit", "verify", "--config", w.dir / s / "karb.toml"], capture_output=True, text=True)
            check(f"{w.name}: the event chain of {s} verifies", r.returncode == 0, r.stderr[-300:])
        errors = [l for f in w.dir.glob("*.log") for l in f.read_text().splitlines() if " ERROR " in re.sub(r"\x1b\[\d+m", "", l) or "panicked" in l]
        check(f"{w.name}: no error or panic in the logs", not errors, errors[:3])
        return log, w.stored(), list(w.seen)

for v in ("old", "new"): print("INFO", v, subprocess.run([KARB[v], "--version"], capture_output=True, text=True).stdout.strip(), "|", subprocess.run([HUB[v], "--version"], capture_output=True, text=True).stdout.strip())
O, N = "old", "new"
PLANS = {"control": [(O, O)] * 4, "both together": [(O, O), (N, N), (O, O), (N, N)], "hub first": [(O, O), (N, O), (O, O), (N, N)], "sites first": [(O, O), (O, N), (O, O), (N, N)]}
if PLANT: PLANS = {k: PLANS[k] for k in ("control", "both together")}
got, worlds = {}, {}
def one(name, steps):
    w = worlds[name] = World(name.replace(" ", "-"))
    try: got[name] = w.run(steps)
    except BaseException as e: check(f"{name}: the run came to its end", False, repr(e))
    finally:
        for p in w.procs.values(): p.kill()
ts = [threading.Thread(target=one, args=x) for x in PLANS.items()]
for x in PLANS.items(): print(f"INFO {x[0]}: (hub, sites) {x[1]}")
for t in ts: t.start()
for t in ts: t.join()
if len(got) < len(PLANS): print(f"RESULT {n_ok} pass, {n_bad} fail"); sys.exit(1)
base = got["control"]
(out / "control.json").write_text(json.dumps([base[0], base[1], base[2]], ensure_ascii=False, indent=1))
for name in list(PLANS)[1:]:
    log, stored, seen = got[name]
    (out / f"{name.replace(' ', '-')}{'-' + PLANT if PLANT else ''}.json").write_text(json.dumps([log, stored, seen], ensure_ascii=False, indent=1))
    d = [(a, b) for a, b in zip(base[0], log) if a != b]
    check(f"{name}: {len(log)} exchanges, {sum(len(x[2]) for x in log)} messages, the same words as the control", not d and len(log) == len(base[0]), d[:2])
    d = {t: (sorted(set(base[1].get(t, [])) - set(stored.get(t, [])))[:2], sorted(set(stored.get(t, [])) - set(base[1].get(t, [])))[:2]) for t in set(base[1]) | set(stored) if base[1].get(t) != stored.get(t)}
    check(f"{name}: {len(stored)} tables, {sum(map(len, stored.values()))} rows stored by hub and sites, the same as the control", not d, d)
    check(f"{name}: the model was asked the same {len(seen)} times with the same history and tools", seen == base[2], [(a, b) for a, b in zip(base[2], seen) if a != b][:2])
for w in worlds.values(): shutil.rmtree(w.dir, True)
print(f"RESULT {n_ok} pass, {n_bad} fail"); sys.exit(1 if n_bad else 0)
