MARK = "LATER-VALUE"
def where():
    c = sqlite3.connect(f"file:{data / 'karb.db'}?mode=ro", uri=True)
    try:
        found = {}
        for (t,) in c.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND sql NOT LIKE 'CREATE VIRTUAL%'").fetchall():
            n = sum(1 for r in c.execute(f'SELECT * FROM "{t}"') if "later_" in repr(r) or MARK in repr(r))
            if n: found[t] = n
        return found
    finally: c.close()
def row(label):
    v, n = q('SELECT value, version FROM settings WHERE "group" = \'theme\'')[0]
    doc = [(ver, "later_" in b) for ver, b in q("SELECT version, body FROM document_version WHERE kind = 'settings:theme' ORDER BY version")]
    info(f"ROW [{label}] settings.theme v{n} = {v}")
    info(f"ROW [{label}] document_version theme (version, holds key): {doc}; rows holding the key, by table: {where()}")
    return json.loads(v)
def look(label):
    s, _, b = http("GET", "/v1/settings/theme", cookie=cookie)
    got = json.loads(b) if s == 200 else b[:200]
    info(f"SEE [{label}] GET /v1/settings/theme {s}: holds key: {'later_' in b}; primary {got['value'].get('primary') if s == 200 else got}")
    s, _, page = http("GET", "/", ip="198.51.100.9")
    text = page
    for u in re.findall(r'<link[^>]+href="([^"]+\.css[^"]*)"', page): text += http("GET", u.replace("&amp;", "&"), ip="198.51.100.9")[2]
    info(f"SEE [{label}] public / {s}: the owner's primary #7A1F5C drawn: {'#7a1f5c' in text.lower()}; page+css sha {hashlib.sha256(text.encode()).hexdigest()[:12]}")
    return got
def plant():
    systemctl("stop", "karb@site.service")
    k = sqlite3.connect(data / "karb.db")
    path = "$.later_key" if KIND == "top" else "$.palette.later_key"
    if KIND == "nested":
        info(f"palette stored: {k.execute(chr(83)+'ELECT json_extract(value, ?) FROM settings WHERE \"group\" = ?', ('$.palette', 'theme')).fetchone()}")
        k.execute('UPDATE settings SET value = json_set(value, \'$.palette\', json(\'{"mode":"auto"}\')) WHERE "group" = \'theme\' AND json_extract(value, \'$.palette\') IS NULL')
    n = k.execute('UPDATE settings SET value = json_set(value, ?, ?) WHERE "group" = \'theme\'', (path, MARK)).rowcount
    m = k.execute("UPDATE document_version SET body = json_set(body, ?, ?) WHERE kind = 'settings:theme' AND version = (SELECT max(version) FROM document_version WHERE kind = 'settings:theme')", (path, MARK)).rowcount
    k.commit(); k.close()
    info(f"PLANTED {path} in settings rows {n}, newest theme document_version {m}")
    systemctl("start", "karb@site.service"); wait_up()
def save(label):
    s, _, b = http("GET", "/v1/settings/theme", cookie=cookie)
    now = json.loads(b)
    s, _, b = http("PUT", "/v1/settings/theme", js={"value": now["value"], "version": now["version"]}, cookie=cookie)
    info(f"DO [{label}] PUT /v1/settings/theme with the value just read: {s} {b[:200]}")
def revert(label, version):
    head = q("SELECT version FROM settings WHERE \"group\" = 'theme'")[0][0]
    s, _, b = http("POST", "/v1/commands/document.revert", js={"kind": "settings:theme", "id": "theme", "version": version, "base": head}, cookie=cookie)
    info(f"DO [{label}] restore theme version {version} from history: {s} {b[:300]}")

info(f"CASE when={WHEN} way={WAY} key={KIND}; old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}")
shutil.copy(OLD, lib / "versions" / "karb-v0.18.35")
(lib / "sites" / "site").symlink_to(lib / "versions" / "karb-v0.18.35")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
assert run(OLD, "pack", "apply", "--config", str(cfg), "--pack", str(ROOT / "packs" / "salon"), "--demo").returncode == 0
systemctl("start", "karb@site.service"); wait_up(); cookie = login()
s, _, b = http("GET", "/v1/settings/theme", cookie=cookie); now = json.loads(b)
value = dict(now["value"], preset="custom", primary="#7A1F5C", accent="#2E6B4F")
s, _, b = http("PUT", "/v1/settings/theme", js={"value": value, "version": now["version"]}, cookie=cookie); assert s == 200, b
row("0 the owner's own look saved on old"); look("0 old")
if WHEN == "before": plant(); row("1 before the upgrade, key planted"); look("1 old with the key")
assert ctl("upgrade", "site", NEW, "new") == 0
# karb-ctl's lock is inherited by the site the stand-in systemctl starts; restart it (systemd would not inherit it).
systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); wait_up()
cookie = login()
if WHEN == "after": row("1 after the upgrade, before planting"); plant(); row("2 key planted while new runs")
else: row("2 after the upgrade")
planted_version = q("SELECT max(version) FROM document_version WHERE kind = 'settings:theme'")[0][0]
look("3 opened on new"); row("3 after opening")
if not NOSAVE:
    save("4 save on new"); row("4 after saving"); look("4 after saving")
    revert("4b history", planted_version); row("4b after the history restore")
code = ctl("rollback", "site") if WAY == "rollback" else ctl("upgrade", "site", OLD, "old")
info(f"DO karb-ctl exit code {code}")
ok_ = code == 0
info(f"DO way back {WAY}: succeeded {ok_}; program now {os.readlink(lib / 'sites' / 'site').rsplit('/', 1)[1]}")
assert ok_, "the way back failed"
cookie = login()
row("5 after going back"); look("5 old again")
info(f"audit verify (old): {audit(OLD)}")
for line in [x for x in (top / "serve.log").read_text().splitlines() if "theme settings unreadable" in x][-1:]: info("old program log: " + re.sub(r"\x1b\[[0-9;]*m", "", line)[:300])
if NOSAVE: save("6 extra: the owner saves on the old program"); row("6 after that save"); look("6 after that save")
