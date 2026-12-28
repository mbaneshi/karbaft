#!/usr/bin/env python3
"""The steps of deploy/rehearsal that happen on a machine: `first` and `second`."""
import datetime, html, http.client, json, os, re, secrets, shutil, subprocess, sys, time, urllib.parse
from pathlib import Path

SITE, HOST = "shokufeh", "shokufeh.rehearsal.test"
CARRY = Path("/opt/carry")
ORDER = {"order": 1, "site": SITE, "trade": "salon", "sample": True,
         "business": {"business_name": "سالن شکوفهٔ آزمایشی", "city": "شهر نمونه", "mobile": "09120000009",
                      "address": "خیابان ساختگی، پلاک ۹", "hours": "هر روز ۱۰ تا ۱۸ (ساختگی)"}}
CHANGE, TAGLINE = "ساعت کاری تازه (تغییر آزمایشی)", "شعار تازه (تغییر آزمایشی)"
LATER = "ساعت کاری پس از به‌روزرسانی (تغییر آزمایشی)"
LISTS = CARRY / "lists.json"
lists = json.loads(LISTS.read_text()) if LISTS.exists() else {"itself": [], "hand": []}


failed = []  # what makes this half of the run red
BREAK = os.environ.get("REHEARSAL_BREAK", "")  # for deploy/test-rehearsal: a step number, or "lost"
# What one step back is known to lose, and the founder has been told: named here, or the run is red.
ACCEPTED_LOSSES = (r"booking: 1 made after the update", r"the page change made after the update")


def step(n, ok, words):
    ok = ok and BREAK != str(n)
    print(f"STEP {n} {'PASS' if ok else 'FAIL'}  {words}", flush=True)
    if not ok:
        failed.append(n)
    return ok


def lose(n, what):
    accepted = any(re.fullmatch(a, what) for a in ACCEPTED_LOSSES)
    print(f"STEP {n} LOST  {what}", flush=True)
    if not accepted and what != "nothing":
        print(f"STEP {n} FAIL  lost and not named as accepted: {what}", flush=True)
        failed.append(n)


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
    if not Path(f"/etc/karb/{SITE}.toml").exists():
        return ""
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
    # cell-spec's check: appointment, order and enquiry, by a visitor and the owner, over HTTP
    Path("/root/pw").write_text(password)
    rc, out = sh("python3", "/opt/karb/scripts/day-one-check", f"--url=http://127.0.0.1:{port()}", "--owner=owner",
                 "--password-file=/root/pw", f"--host={HOST}")
    for line in out.strip().splitlines():
        print(f"STEP 3 {line}")
    if rc:
        failed.append(3)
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
    # step 7, the way back: more happens after the update, then one step back
    kept = seen(cookie)
    for item in records("page", cookie):
        if item["data"].get("slug") == "contact":
            req("POST", "/v1/commands/page.change", cookie=cookie, js={"page_id": item["id"], "version": item["version"],
                "ops": [{"op": "set", "id": "hours", "props": {"title": LATER}}]})
    booked, why = visitor_books(cookie)
    after = seen(cookie)
    step(7, booked and LATER in page("/contact"), f"after the update the owner changes a page and a visitor books ({why})")
    rc, out = sh("karb-ctl", "rollback", SITE)
    cookie = sign_in(password)
    back = seen(cookie) if cookie else {}
    step(7, rc == 0 and cookie is not None and CHANGE in page("/contact"), "one step back: the site runs the old program, the owner signs in")
    lost = [f"{kind}: {after[kind] - back.get(kind, 0)} made after the update" for kind in after if after[kind] != back.get(kind)]
    if LATER not in page("/contact"):
        lost.append("the page change made after the update")
    if BREAK == "lost":
        lost.append("something invented, for the test of this script")
    if back != kept:
        lost.append(f"not as before the change: {back} against {kept}")
    for line in lost or ["nothing"]:
        lose(7, line)
    rc, out = sh("karb-ctl", "upgrade", SITE, "/opt/karb-new", "new")
    cookie = sign_in(password)
    step(7, rc == 0 and cookie is not None and CHANGE in page("/contact"), "updated again")
    before = seen(cookie)
    shown = {p: page(p) for p in ("/", "/services", "/contact", "/nobat")}
    total, _ = pictures()
    (CARRY / "was.json").write_text(json.dumps(
        {"password": password, "records": before, "pictures": total, "tagline": TAGLINE in shown["/"],
         "fold": "data-fold" in shown["/"]}))
    # steps 5 and 8: everything that must leave the machine, in one encrypted file, by one command
    rc, out = sh("/opt/karb/deploy/karb-carry", "pack", SITE, str(CARRY / "bundle.tar"), "--recipient", "/opt/operator.pub.asc")
    made = (CARRY / "bundle.tar.gpg").exists()
    step(5, rc == 0 and made and not (CARRY / "bundle.tar").exists(), "one command makes one encrypted bundle")
    if rc:
        print(out[-1500:])
        return 1
    hand("ran karb-carry pack with the operator's public key")
    hand("moved the one bundle file off the machine (where it goes is not decided)")
    LISTS.write_text(json.dumps(lists, ensure_ascii=False))
    return 3 if failed else 0  # 3: red, and the run can go on


def second():
    was = json.loads((CARRY / "was.json").read_text())
    hand("decrypted the bundle where the private key is")
    hand("brought a checkout of the deploy files and the program to an empty machine")
    hand("ran karb-carry unpack")
    step(5, ORDER["business"]["business_name"] in page("/"), "the same business on an empty machine")
    step(8, CHANGE in page("/contact"), "the owner's page change is there")
    step(8, not Path("/root/message").exists(), "no setup link was sent: the accounts are the backup's")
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
    out = ["", "== came back on the empty machine"] + [f"  - {x}" for x in lists["itself"]] \
        + ["== a person did by hand (written in this script, not observed)"] + [f"  {i}. {x}" for i, x in enumerate(lists["hand"], 1)]
    (CARRY / "lists.txt").write_text("\n".join(out) + "\n")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit({"first": first, "second": second}[sys.argv[1]]())
