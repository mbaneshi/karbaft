#!/usr/bin/env python3
"""The steps of deploy/rehearsal that happen on a machine: `first` and `second`."""
import datetime, html, http.client, json, re, secrets, shutil, subprocess, sys, time, urllib.parse
from pathlib import Path

SITE, HOST = "shokufeh", "shokufeh.rehearsal.test"
CARRY = Path("/opt/carry")
ORDER = {"order": 1, "site": SITE, "trade": "salon", "sample": True,
         "business": {"business_name": "سالن شکوفهٔ آزمایشی", "city": "شهر نمونه", "mobile": "09120000009",
                      "address": "خیابان ساختگی، پلاک ۹", "hours": "هر روز ۱۰ تا ۱۸ (ساختگی)"}}
CHANGE, TAGLINE = "ساعت کاری تازه (تغییر آزمایشی)", "شعار تازه (تغییر آزمایشی)"
LISTS = CARRY / "lists.json"
lists = json.loads(LISTS.read_text()) if LISTS.exists() else {"itself": [], "hand": []}


def step(n, ok, words):
    print(f"STEP {n} {'PASS' if ok else 'FAIL'}  {words}", flush=True)
    return ok


def itself(words, ok):
    """Seen by a visitor or the owner: either it came back, or a person has to bring it."""
    lists["itself" if ok else "hand"].append(words if ok else f"NOT BACK: {words}")


def hand(words):
    lists["hand"].append(words)


def sh(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def port():
    return next(int(l.split()[2]) for l in open("/etc/karb/instances") if l.split()[0] == SITE)


def req(method, path, js=None, form=None, cookie=None, ip="198.51.100.7"):
    headers = {"host": HOST, "x-forwarded-proto": "https", "x-forwarded-for": ip, "origin": f"https://{HOST}"}
    body = None
    if js is not None:
        body, headers["content-type"] = json.dumps(js), "application/json"
    if form is not None:
        body, headers["content-type"] = urllib.parse.urlencode(form), "application/x-www-form-urlencoded"
    if cookie:
        headers["cookie"] = cookie
    c = http.client.HTTPConnection("127.0.0.1", port(), timeout=30)
    c.request(method, urllib.parse.quote(path, safe="/?&=%-._"), body, headers)
    r = c.getresponse()
    return r.status, r.getheader("location") or "", r.getheader("set-cookie") or "", r.read().decode("utf-8", "replace")


def page(path):
    status, _, _, body = req("GET", path)
    return html.unescape(body) if status == 200 else ""


def sign_in(password):
    status, _, cookie, _ = req("POST", "/v1/auth/login", js={"username": "owner", "password": password})
    return cookie.split(";")[0] if status in (200, 204) else None


def records(kind, cookie):
    status, _, _, body = req("GET", f"/v1/entities/{kind}?limit=200", cookie=cookie)
    return json.loads(body).get("items", []) if status == 200 else None


def blocks(doc, kind):
    if isinstance(doc, dict):
        if doc.get("type") == kind and doc.get("id"):
            yield doc["id"]
        for v in doc.values():
            yield from blocks(v, kind)
    elif isinstance(doc, list):
        for v in doc:
            yield from blocks(v, kind)


def visitor_books(cookie):
    """One booking through the public booking page, as a visitor without scripts."""
    services = [i["id"] for i in records("service", cookie) or []]
    providers = [i["id"] for i in records("provider", cookie) or []]
    for item in records("page", cookie) or []:
        slug = item["data"].get("slug")
        for block in blocks(item["data"].get("doc"), "booking"):
            for service in services[:4]:
                for provider in providers[:3]:
                    for ahead in range(2, 22):
                        day = (datetime.date.today() + datetime.timedelta(days=ahead)).isoformat()
                        shown = page(f"/{slug}?s={service}&p={provider}&d={day}")
                        token = re.search(r'<button name="token" value="([^"]+)"', shown)
                        if not token:
                            continue
                        status, location, _, _ = req("POST", f"/b/{slug}/{block}/hold", ip="203.0.113.41", form={
                            "token": token.group(1), "name": "مشتری آزمایشی", "mobile": "09120000077",
                            "s": service, "p": provider, "d": day, "website": ""})
                        return status == 303 and "/done/" in location, f"answered {status}"
    return False, "no page offers a time"


def visitor_writes(cookie):
    """An enquiry through the first public form; says why not when there is none."""
    for item in records("page", cookie) or []:
        slug = item["data"].get("slug")
        for block in blocks(item["data"].get("doc"), "form"):
            shown = req("GET", "/" if slug == "home" else f"/{slug}")[3]
            form = re.search(rf'(?is)<form[^>]*action="/f/{slug}/{block}"[^>]*>(.*?)</form>', shown)
            if not form:
                continue
            fields = {}
            for name, value in re.findall(r'<input[^>]*name="([^"]+)"(?:[^>]*value="([^"]*)")?', form.group(1)):
                fields[name] = html.unescape(value) or "آزمایش"
            fields.update({"website": "", "name": "پرسنده آزمایشی", "phone": "09120000078"})
            status, _, _, _ = req("POST", f"/f/{slug}/{block}", form=fields, ip="203.0.113.42")
            return status == 303, f"answered {status}"
    return None, "the trade's pack puts no enquiry form on a page"


def seen(cookie):
    """What the business needs, as the owner's dashboard lists it."""
    found = {}
    for kind in ("appointment", "booking", "lead", "service", "provider"):
        rows = records(kind, cookie)
        if rows is not None:
            found[kind] = len(rows)
    return found


def pictures():
    found = set()
    for path in ("/", "/gallery", "/services", "/contact", "/nobat"):
        found |= set(re.findall(r'(?:src|srcset)="(/media/[^" ,?&]+)', page(path)))
    missing = 0
    for p in found:
        status, location, _, _ = req("GET", p)
        missing += status not in (200, 301, 302)
    return len(found), missing


def order(*extra):
    (CARRY / "order.json").write_text(json.dumps(ORDER, ensure_ascii=False))
    Path("/root/sender").write_text("#!/bin/sh\ncat > /root/message\n")
    Path("/root/sender").chmod(0o700)
    started = time.monotonic()
    rc, out = sh("/opt/karb/deploy/karb-order", str(CARRY / "order.json"), "--send", "/root/sender", *extra)
    return rc, out, time.monotonic() - started


def token():
    link = json.loads(Path("/root/message").read_text())["link"]
    return urllib.parse.parse_qs(urllib.parse.urlparse(link).query)["token"][0]


def first():
    (CARRY / "bad.json").write_text(json.dumps(dict(ORDER, business={"business_name": "x", "mobile": "123"})))
    rc, out = sh("/opt/karb/deploy/karb-order", str(CARRY / "bad.json"), "--send", "/bin/true")
    step(1, rc == 2 and not Path(f"/etc/karb/{SITE}.toml").exists(), "a wrong description is refused and nothing is made")
    rc, out, took = order()
    home = page("/")
    built = step(2, rc == 0 and ORDER["business"]["business_name"] in home,
                 f"built by the released program in {took:.1f}s; a visitor sees the business name")
    if not built:
        print(out[-1500:])
        return 1
    password = secrets.token_urlsafe(18)
    status, _, _, body = req("POST", "/v1/auth/setup", js={"token": token(), "password": password})
    cookie = sign_in(password)
    step(3, status < 300 and cookie is not None, "the owner opens the link, chooses a password and signs in (own check)")
    booked, why = visitor_books(cookie)
    step(3, booked, f"a visitor books a time on the public page (own check; cell-spec's script is not available) ({why})")
    wrote, why = visitor_writes(cookie)
    if wrote is None:
        print(f"STEP 3 NOT DONE  an enquiry from a visitor: {why}")
    else:
        step(3, wrote, f"a visitor sends an enquiry ({why})")
    have = seen(cookie)
    total, missing = pictures()
    step(4, have.get("service", 0) > 0 and have.get("appointment", have.get("booking", 0)) > 0 and total > 0 and not missing,
         f"a working demo: the owner sees {have}; {total - missing} of {total} pictures open")
    # step 6: the owner's own changes, through the dashboard's doors
    ok = False
    for item in records("page", cookie):
        if item["data"].get("slug") == "contact":
            status, _, _, body = req("POST", "/v1/commands/page.change", cookie=cookie, js={
                "page_id": item["id"], "version": item["version"],
                "ops": [{"op": "set", "id": "hours", "props": {"title": CHANGE}}]})
            ok = status < 300
    _, _, _, body = req("GET", "/v1/settings/site", cookie=cookie)
    site = json.loads(body)
    status, _, _, _ = req("PUT", "/v1/settings/site", cookie=cookie,
                          js={"value": dict(site["value"], tagline=TAGLINE), "version": site["version"]})
    step(6, ok and status < 300 and CHANGE in page("/contact"), "the owner changes a page and a setting; a visitor sees it")
    # step 7: the update of this very site
    before = seen(cookie)
    rc, out = sh("karb-ctl", "upgrade", SITE, "/opt/karb-new", "new")
    cookie = sign_in(password)
    step(7, rc == 0 and CHANGE in page("/contact") and cookie is not None and seen(cookie) == before,
         f"updated to the new program; the change, the sign-in and the records are there {seen(cookie) if cookie else ''}")
    if rc:
        print(out[-1500:])
    # what a person keeps outside the machine: the home and a backup
    rc, out = sh("karb-ctl", "home", "init", SITE)
    sh("systemctl", "start", f"karb-home-commit@{SITE}.service")
    rc, out = sh("git", "-c", "safe.directory=*", "clone", "-q", f"/var/lib/karb-home-out/{SITE}/head.bundle", "-b", "main", str(CARRY / "home"))
    if rc:
        print("STEP 5 NOT DONE  no home repository: " + out[-600:])
    rc, out = sh("karb-ctl", "backup", SITE)
    shutil.copytree(f"/var/lib/private/karb-backups/{SITE}", CARRY / "backup")
    hand("copied the home repository off the machine (no remote is set up by the order)")
    hand("copied the backup off the machine (database and files)")
    hand("kept the order file, to give it again on the new machine")
    shown = {p: page(p) for p in ("/", "/services", "/contact", "/nobat")}
    (CARRY / "was.json").write_text(json.dumps(
        {"password": password, "records": before, "pictures": total, "tagline": TAGLINE in shown["/"],
         "fold": "data-fold" in shown["/"]}))
    LISTS.write_text(json.dumps(lists, ensure_ascii=False))
    return 0


def second():
    was = json.loads((CARRY / "was.json").read_text())
    hand("installed karb-ctl, the job runner, its settings, the program and the packs on the new machine")
    # the new machine builds with the new program
    sh("bash", "-c", "install -m755 /opt/karb-new /usr/local/share/karb/versions/karb-new && ln -sfn ../versions/karb-new /usr/local/share/karb/releases/new-sites")
    hand("pointed new sites at the newer program")
    rc, out, took = order("--home", str(CARRY / "home"))
    hand("ran the order again with --home")
    if not step(5, rc == 0 and ORDER["business"]["business_name"] in page("/"),
                f"the same business built from its home on a clean machine in {took:.1f}s"):
        print(out[-1500:])
        return 1
    step(5, CHANGE in page("/contact"), "the owner's page change is back from the home alone")
    total, missing = pictures()
    step(5, total > 0 and not missing, f"pictures from the home alone: {total - missing} of {total} open")
    db = sorted((CARRY / "backup").glob("karb-*.db"))[-1]
    Path(f"/var/lib/private/karb-backups/{SITE}").mkdir(parents=True, exist_ok=True)
    shutil.copytree(CARRY / "backup", f"/var/lib/private/karb-backups/{SITE}", dirs_exist_ok=True)
    rc, out = sh("karb-ctl", "restore", SITE, f"/var/lib/private/karb-backups/{SITE}/{db.name}")
    hand("put the backup on the new machine and ran karb-ctl restore")
    if not step(8, rc == 0, "the backup is restored over the rebuilt site"):
        print(out[-2000:])
    cookie = sign_in(was["password"])
    have = seen(cookie) if cookie else {}
    total, missing = pictures()
    shown = page("/")
    itself("the owner signs in with the same password", cookie is not None)
    for kind, n in was["records"].items():
        itself(f"{kind}: {n} records in the owner's lists", have.get(kind) == n)
    itself("the business name on the home page", ORDER["business"]["business_name"] in shown)
    itself("the owner's page change", CHANGE in page("/contact"))
    itself("the owner's setting (the tagline)", sign_in(was["password"]) is not None and TAGLINE in json.dumps(
        json.loads(req("GET", "/v1/settings/site", cookie=cookie)[3]), ensure_ascii=False) if cookie else False)
    itself(f"pictures ({total - missing} of {total} open)", total > 0 and not missing and total >= was["pictures"])
    itself("the phone menu as it was", ("data-fold" in shown) == was["fold"])
    step(8, not any(x.startswith("NOT BACK") for x in lists["hand"]), "what the business needs is back")
    out = ["", "== came back by itself (from the home and the backup)"] + [f"  - {x}" for x in lists["itself"]] \
        + ["== a person did by hand"] + [f"  {i}. {x}" for i, x in enumerate(lists["hand"], 1)]
    (CARRY / "lists.txt").write_text("\n".join(out) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit({"first": first, "second": second}[sys.argv[1]]())
