"""Shared start of the .52 and .53 scripts: an invented site under a fake systemctl with karb-ctl, the two programs
(and v0.18.35 from KARB35), stand-ins for the SMS service, the model and the payment gateway, all on this machine.
TREE OUT OLD NEW."""
import sys, json, threading, time, urllib.parse, os, shutil, sqlite3, re, hashlib, subprocess
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
PLANT = None
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
globals().update({k: v for k, v in g.items() if not k.startswith("__")})
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"

sms, model_calls, counter = [], [], [0]
gateway, amounts = [], {}
class Far(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, js):
        b = json.dumps(js).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.answer({"ok": True, "result": []})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        if self.path.startswith("/zibal/"):
            body = json.loads(raw); what = self.path.rsplit("/", 1)[1]; gateway.append((what, body))
            if what == "request":
                track = 1000 + len(amounts); amounts[track] = body["amount"]
                return self.answer({"result": 100, "trackId": track, "message": "success"})
            return self.answer({"result": 100, "status": 1, "amount": amounts.get(int(body["trackId"]), 0), "refNumber": 7, "cardNumber": "603799******9993", "orderId": "", "message": "success"})
        if self.path.endswith("/chat/completions"):
            body = json.loads(raw)
            msgs, tools = body["messages"], body.get("tools") or []
            model_calls.append(body)
            text = json.dumps([m.get("content") for m in msgs], ensure_ascii=False)
            msg = {"role": "assistant", "content": "باشد."}
            question = None
            if msgs[-1]["role"] != "tool":
                asked = re.search(r"ASK:([A-Za-z0-9-]+)", str(msgs[-1].get("content")))
                if asked: question = "پرسش دستیار " + asked.group(1)
                elif "WFMARK" in text: counter[0] += 1; question = f"پرسش موتور {counter[0]}"
            tool = next((t["function"] for t in tools if "faq_item" in t["function"]["name"] and t["function"]["name"].endswith("create")), None)
            if question and tool:
                item = {"question": question, "answer": "پاسخ نمونه", "position": 1, "published": True}
                args = {"data": item} if "data" in (tool.get("parameters") or {}).get("properties", {}) else item
                msg = {"role": "assistant", "content": "", "tool_calls": [{"id": f"call{len(model_calls)}", "type": "function", "function": {"name": tool["name"], "arguments": json.dumps(args, ensure_ascii=False)}}]}
            return self.answer({"id": f"r{len(model_calls)}", "object": "chat.completion", "model": "m", "choices": [{"index": 0, "message": msg, "finish_reason": "stop"}], "usage": {"prompt_tokens": 10, "completion_tokens": 10, "total_tokens": 20}})
        if "/sms/" in self.path or "/verify/" in self.path:
            sms.append(urllib.parse.parse_qs(raw.decode()))
            return self.answer({"return": {"status": 200, "message": "ok"}, "entries": [{"messageid": len(sms), "status": 1}]})
        self.answer({"ok": True, "result": {"message_id": 1}})
far = ThreadingHTTPServer(("127.0.0.1", 0), Far)
far.daemon_threads = True
threading.Thread(target=far.serve_forever, daemon=True).start()
FAR = f"http://127.0.0.1:{far.server_address[1]}"

(top / "sms.key").write_text("invented-key\n"); (top / "sms.key").chmod(0o600)
def config_with_services(path, folder, port):
    path.write_text(f'data_dir = "{folder}"\nbind = "127.0.0.1:{port}"\nbase_url = "{BASE}/"\ntrust_proxy = true\n'
                    f'[[ai]]\nid = "p1"\napi_base = "{FAR}/v1"\nmodel = "m"\ntoken = "invented"\n'
                    f'[[sms]]\nprovider = "kavenegar"\nkey_file = "{top}/sms.key"\napi_base = "{FAR}/"\n'
                    f'[zibal]\nmerchant = "zibal"\napi_base = "{FAR}/zibal/"\n[end_users]\n[bot]\nsite_prefix = "example"\nrequire_wallet = false\n')
config_with_services(cfg, data, PORT)

def engine_folder():
    e = data / "engine"
    files = {"agents/asker.toml": 'role = "asker"\nmodel_class = "writer"\nnode = "hub"\ntools = ["faq_item.create"]\nmax_turns = 2\nper_run_usd = 0.05\nreads_untrusted = false\nreads_sensitive = false\n',
             "policy.toml": '[tiers]\n"faq_item.create" = "R3"\n', "routing.toml": '[classes.writer]\nhub = ["p1"]\n',
             "nodes.toml": 'this_node = "hub"\n[roles]\nhub = ["asker"]\n', "budgets.toml": "",
             "workflows/ask_q.toml": 'name = "ask_q"\nrole = "asker"\npack = "faq"\nmax_turns = 2\nbudget_usd = 0.05\n[[steps]]\nkind = "model"\nprompt = "ask_q"\n',
             "prompts/ask_q.toml": 'text = "WFMARK Add one question to the list."\n'}
    for name, body in files.items():
        (e / name).parent.mkdir(parents=True, exist_ok=True)
        (e / name).write_text(body)

link = lib / "sites" / "site"
PROG, SOURCE = {}, {"52": old, "53": new, "35": os.environ.get("KARB35", "")}
for v_, file_ in SOURCE.items():
    if not file_: continue
    PROG[v_] = lib / "versions" / f"karb-v0.18.{v_}"
    shutil.copy(file_, PROG[v_])
def point(v):
    if link.is_symlink(): link.unlink()
    link.symlink_to(PROG[v])
def down(): systemctl("stop", "karb@site.service")
def keep(name):
    shutil.rmtree(top / name, True); shutil.copytree(data, top / name, symlinks=True)
def restore(name):
    shutil.rmtree(data); shutil.copytree(top / name, data, symlinks=True)
def cli(v, *a, inp=None):
    r = run(PROG[v], *a, "--config", str(cfg), inp=inp)
    return r.returncode, (r.stdout + r.stderr)
def write(sql, args=()):
    k = sqlite3.connect(data / "karb.db"); n = k.execute(sql, args).rowcount; k.commit(); k.close(); return n

def seed(pack, v="52", rev="HEAD"):
    """An invented site made by .v: the pack of that version with its demo data, and the owner. Server not started."""
    point(v)
    for a, inp in ((("migrate",), None), (("user", "add", "--username", "owner", "--role", "admin"), PW + "\n")):
        rc, said = cli(v, *a, inp=inp); assert rc == 0, said[-300:]
    packs = top / "old-tag"; shutil.rmtree(packs, True); packs.mkdir()
    archive = subprocess.run(["git", "archive", rev, "packs"], cwd=ROOT, capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", str(packs)], input=archive, check=True)
    r = run(PROG[v], "pack", "apply", "--config", str(cfg), "--pack", str(packs / "packs" / pack), "--demo")
    assert r.returncode == 0, r.stderr[-300:]
turns = [0]
def switch(v, label=""):
    """karb-ctl upgrade to program .v (up or back is the same command), then the server started and the owner in."""
    global cookie
    down()
    turns[0] += 1
    # the program is named anew each time: karb-ctl keeps what it installed
    rc = ctl("upgrade", "site", SOURCE[v], f"v0.18.{v}-t{turns[0]}")
    check(f"{label or 'switch'}: karb-ctl upgrade to .{v} succeeds", rc == 0)
    down(); point(v); systemctl("start", "karb@site.service"); assert wait_up(), (top / "serve.log").read_text()[-1500:]
    cookie = login()
def start(v):
    global cookie
    down(); boot(v); cookie = login()
def chain(where, programs=("52", "53")):
    down()
    got = {v: audit(PROG[v]) for v in programs}
    check(f"{where}: audit verify holds under {', '.join('.' + v for v in programs)}", all(a[0] == 0 for a in got.values()), got)
    systemctl("start", "karb@site.service"); assert wait_up()

cookie = None
def boot(v):
    global cookie
    point(v)
    systemctl("start", "karb@site.service"); assert wait_up(), (top / "serve.log").read_text()[-1500:]
def req(method, path, js=None, who=None, bearer=None, ip="198.51.100.9"):
    s, h, b = http(method, path, js, cookie=who, bearer=bearer, ip=ip)
    try: b = json.loads(b) if b else None
    except ValueError: pass
    return s, h, b
def must(method, path, js=None, who=None, bearer=None):
    s, h, b = req(method, path, js, who or cookie, bearer)
    assert s in (200, 201, 202, 204), (method, path, s, str(b)[:300])
    return b
def cmd(name, js, who=None): return must("POST", f"/v1/commands/{name}", js, who)
def session(h): return h.get_all("set-cookie")[0].split(";")[0]
def sign_in(user, password):
    s, h, _ = req("POST", "/v1/auth/login", {"username": user, "password": password})
    return session(h) if s in (200, 204) else None
def modules_on(*names):
    for m in names:
        if not q("SELECT 1 FROM site_modules WHERE module = ? AND enabled = 1", (m,)):
            cmd("modules.set_enabled", {"module": m, "enabled": True})
def end(code=None):
    print(f"TOTAL {counts}", flush=True)
    sys.exit(1 if counts["FAIL"] else 0)
