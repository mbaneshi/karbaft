#!/usr/bin/env python3
"""Do two builds of `karb` treat packs the same? (row "Packs and samples")

    tools/packs-same/same.py OLD NEW [--only TEXT] [--keep DIR]
    tools/packs-same/same.py OLD --record old.pickle     # then OLD may be that file

Both programs do the same work from empty folders: `pack apply` (dry, real,
again, over an owner's edits, with sample people), `pack demo-remove`,
`pack directions`, `home export`, recipes and refused packs. After every
command this compares the exit code, every line printed, the whole database as
text and every file of the site's folder.

Ids and hashes differ from run to run, so each is replaced by its number in the
order it first appears, in both alike; a time is only "a time". A file's own content is compared
by its real hash. Run it with OLD twice first: that must be the same too.
"""
import argparse, concurrent.futures, difflib, hashlib, itertools, json, os, pickle, re, shutil, sqlite3, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VARYING = re.compile(
    r"(?P<id>\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b)"
    r"|(?P<at>\b20\d\d-\d\d-\d\d[T ]\d\d:\d\d:\d\d(?:\.\d+)?(?:Z|\+00:00)?)"
    r"|(?P<hash>\b[0-9a-f]{64}\b)"
)
THEME = {"preset": "custom", "primary": "#1F4E79", "accent": "#D9822B", "look": "soft", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1}
SMALL = {"id": "same-small", "version": 1, "theme": THEME, "pages": [], "posts": []}
VARS = "business_name=کسب‌وکار آزمون\ncity=شیراز\nphone=071-00000000\nmobile=0917 000 0000\nopen=sat-wed 09:00-13:00,16:00-20:00; thu 09:00-12:00\ntagline=یک جملهٔ آزمون\n"
EDIT = "UPDATE site_page SET data = json_set(data, '$.title', 'edited by the owner'), version = version + 1"


class Site:
    """One site of one program; `log` holds what is compared."""

    def __init__(self, karb, home):
        self.karb, self.home, self.log, self.seen = karb, home, [], {}
        home.mkdir(parents=True)
        self.cfg = home / "site.toml"
        self.cfg.write_text(f'data_dir = "{home}/data"\nbind = "127.0.0.1:0"\nbase_url = "http://127.0.0.1/"\n')

    def plain(self, text):
        def number(m):
            kind = m.lastgroup
            if kind == "at":  # two may or may not fall in the same millisecond
                return "<at>"
            known = self.seen.setdefault(kind, {})
            return f"<{kind} {known.setdefault(m.group(), len(known) + 1)}>"
        return VARYING.sub(number, text.replace(str(self.home), "<site>").replace(f"Usage: {Path(self.karb).name} ", "Usage: karb "))

    def run(self, *args, config=True):
        args = [str(a) for a in args]
        cmd = [self.karb, *args, *(["--config", str(self.cfg)] if config else [])]
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=300, env={**os.environ, "RUST_LOG": "off"})
        said = f"exit {r.returncode}\n-- out\n{r.stdout}-- err\n{r.stderr}"
        self.note(" ".join(args), said)
        return r.returncode

    def edit(self, sql):
        with sqlite3.connect(self.database()) as db:
            db.execute(sql)
        self.note(f"by hand: {sql}", "")

    def database(self):
        found = sorted((self.home / "data").glob("*.db"))
        return found[0] if found else None

    def note(self, what, said):
        what, said, tables, files = self.plain(what), self.plain(said), "", []
        if (self.home / "data").exists() and self.database():
            with sqlite3.connect(self.database()) as db:
                db.text_factory = lambda b: b.decode("utf-8", "backslashreplace")
                tables = self.plain("\n".join(dump(db)))
        # After the tables: they give the ids their numbers, not the folder's order.
        for f in self.home.rglob("*"):
            if f.is_file() and not re.search(r"\.db(-wal|-shm)?$", f.name) and f != self.cfg:
                body = f.read_bytes()
                try:
                    body = self.plain(body.decode()).encode()
                except UnicodeDecodeError:
                    pass
                files.append(f"{self.plain(str(f))} {hashlib.sha256(body).hexdigest()[:16]}")
        self.log.append((what, said, tables, "\n".join(sorted(files))))


def dump(db):
    """Every table by name, its rows in the order they were written."""
    names = db.execute("SELECT name, sql FROM sqlite_master WHERE type IN ('table','index','trigger','view') ORDER BY type, name")
    for name, sql in names.fetchall():
        yield f"## {name}\n{sql}"
        if sql and sql.upper().startswith("CREATE TABLE"):
            order = "" if "WITHOUT ROWID" in sql.upper() else " ORDER BY rowid"
            for row in db.execute(f'SELECT * FROM "{name}"{order}'):
                # How long a migration took is not the site's.
                yield repr(row[:-1] if name == "_sqlx_migrations" else row)


def pack_life(folder):
    def go(s):
        apply = ["pack", "apply", "--pack", folder]
        (s.home / "vars").write_text(VARS)
        s.run("pack", "directions", "--pack", folder, config=False)
        s.run(*apply, "--dry-run")
        s.run(*apply, "--vars", s.home / "vars", "--dry-run")
        s.run(*apply, "--vars", s.home / "vars")
        s.run(*apply)
        s.edit(EDIT)
        s.run(*apply)
        s.run("home", "export", "--dir", s.home / "tree")
        s.run("home", "export", "--dir", s.home / "tree")
    return go


def sample_life(folder):
    def go(s):
        apply = ["pack", "apply", "--pack", folder]
        s.run(*apply, "--demo", "--dry-run")
        s.run(*apply, "--demo", "--public-sample")
        s.run(*apply, "--demo")
        remove = ["pack", "demo-remove", "--pack", folder]
        s.run(*remove, "--dry-run")
        s.run(*remove)
        s.edit(EDIT)
        s.run(*remove, "--accept-kept")
        s.run(*remove)
        s.run("home", "export", "--dir", s.home / "tree", "--dry-run")
    return go


def looks(folder):
    def go(s):
        pack = json.loads((folder / "pack.json").read_text())
        for d in pack.get("directions", []):
            s.run("pack", "apply", "--pack", folder, "--direction", d["id"], "--primary", "#225588", "--dry-run")
        s.run("pack", "apply", "--pack", folder, "--direction", "no-such-look")
        s.run("pack", "apply", "--pack", folder, "--primary", "blue")
    return go


def written(changes, files=()):
    """A made-up pack, `SMALL` with `changes`, applied."""
    def go(s):
        (s.home / "pack").mkdir()
        (s.home / "pack/pack.json").write_text(json.dumps({**SMALL, **changes}, ensure_ascii=False))
        for name, text in files:
            (s.home / "pack" / name).parent.mkdir(exist_ok=True)
            (s.home / "pack" / name).write_text(text)
        s.run("pack", "apply", "--pack", s.home / "pack", "--dry-run")
        s.run("pack", "apply", "--pack", s.home / "pack")
        s.run("pack", "apply", "--pack", s.home / "pack", "--demo")
        s.run("pack", "demo-remove", "--pack", s.home / "pack")
    return go


def recipe(path):
    def go(s):
        s.run("pack", "apply", "--recipe", path, "--dry-run")
        s.run("pack", "apply", "--recipe", path)
        s.run("pack", "apply", "--recipe", path, "--demo", "--dry-run")
        s.run("pack", "apply", "--recipe", path, "--demo", "--public-sample")
        s.run("pack", "apply", "--recipe", path, "--public-sample")
    return go


def branded(names):
    """A site with a `brand/` folder of its own; `{brand}` is filled from it."""
    def go(s):
        (s.home / "data/brand").mkdir(parents=True)
        (s.home / "data/brand/brand.toml").write_text(names)
        s.run("pack", "apply", "--pack", "professional", "--dry-run")
        s.run("pack", "apply", "--pack", "professional", "--demo")
        s.run("pack", "apply", "--pack", ROOT / "packs/showcase", "--demo")
        s.run("home", "export", "--dir", s.home / "tree")
    return go


def details(text):
    def go(s):
        (s.home / "vars").write_text(text)
        s.run("pack", "apply", "--pack", "professional", "--vars", s.home / "vars", "--dry-run")
    return go


def helps(s):
    for c in (["pack", "apply"], ["pack", "demo-remove"], ["pack", "directions"], ["home", "export"]):
        s.run(*c, "--help", config=False)
    s.run("pack", "apply", "--pack", "professional")
    s.run("pack", "apply", "--pack", "professional", "--demo")
    s.run("pack", "demo-remove")
    s.run("pack", "apply", "--pack", "nope")


def works():
    out = {"help and the built-in pack": helps}
    for f in sorted([*ROOT.glob("packs/*/pack.json"), *ROOT.glob("showcases/*/pack.json"), *ROOT.glob("sites/*/pack.json")]):
        d = f.parent
        out[f"pack {d.name}"] = pack_life(d)
        if (d / "demo.json").exists():
            out[f"sample {d.name}"] = sample_life(d)
        if json.loads(f.read_text()).get("directions"):
            out[f"looks {d.name}"] = looks(d)
    for f in sorted(ROOT.glob("packs/recipes/*.json")):
        out[f"recipe {f.stem}"] = recipe(f)
    block = {"id": "b1", "type": "text", "props": {"markdown": "متن"}}
    page = {"slug": "one", "title": "یک", "published": True, "doc": {"sections": [{"blocks": [block]}]}}
    seed = {"type": "faq_item", "key": "q1", "data": {"question": "س؟", "answer": "ج", "position": 1, "published": True}}
    out |= {
        "made up: small": written({}),
        "made up: two languages": written({"languages": {"base": "en", "enabled": ["fa"]}, "posts_in": {"fa": [{"slug": "p", "title": "ن", "body": "م", "published": True}]}}),
        "made up: phone, plan, builder": written({
            "phone": {}, "layout": True, "pages": [page],
            "plans": [{"slug": "p1", "name": "طرح", "description": "شرح", "price_rial": 50000, "duration_days": 30, "position": 1}]}),
        "made up: seed": written({"seed": [seed]}, [("demo.json", json.dumps({"seed": []}))]),
        "made up: brain and bar": written({"phone": {"fold_menu": True}, "brain": {
            "name": "آزمون", "industry": "", "area": "", "hours": "", "tone": "", "audience": "",
            "services": [{"name": "یک"}], "faqs": [{"q": "س", "a": "ج"}]}}),
        "refused: a brain that is none": written({"brain": {"name": "x", "no_such": 1}}),
        "refused: a bar that is none": written({"phone": {"no_such": True}}),
        "refused: unknown module": written({"modules": ["no_such"]}),
        "refused: unknown type": written({"seed": [{**seed, "type": "no_such"}]}),
        "refused: key twice": written({"seed": [seed, seed]}),
        "refused: a picture that is not there": written({"pages": [{**page, "doc": {"sections": [{"blocks": [{**block, "props": {"markdown": "![x](media/none.webp)"}}]}]}}]}),
        "refused: only a demonstration": written({"demo_only": True}),
        "refused: an import that is none": written({"imports": [{"key": "i", "command": "no.import", "input": {}}]}),
        "refused: not a pack": written({"pages": 1}),
        "brand: a partner's": branded('name = "Partner"\n[names]\nfa = "همکار آزمون"\nar = "شريك"\n'),
        "brand: one name only": branded('name = "Partner"\n'),
        "brand: a broken file": branded("name = \n"),
        "details: unknown key": details("no_such=1\n"),
        "details: twice": details("city=a\ncity=b\n"),
        "details: hours that are none": details("open=always\n"),
        "details: all": details(VARS),
    }
    return out


def lived(name, go, side, karb, keep):
    s = Site(karb, keep / side / re.sub(r"\W+", "-", name))
    go(s)
    return s.log


def differs(old, new):
    for (what, *a), (_, *b) in zip(old, new, strict=True):
        for part, x, y in zip(("printed", "database", "files"), a, b):
            if x != y:
                lines = [l for l in difflib.unified_diff(x.splitlines(), y.splitlines(), lineterm="", n=0) if l[:2] not in ("--", "++", "@@")]
                gone, came = ([l[1:] for l in lines if l[0] == sign] for sign in "-+")
                out = [f"after `{what}`: {part}, {len(gone)} lines gone, {len(came)} new"]
                for g, c in list(itertools.zip_longest(gone, came, fillvalue=""))[:6]:
                    at = max(0, len(os.path.commonprefix([g, c])) - 60)
                    out += [f"- {g[at:at + 200]}", f"+ {c[at:at + 200]}"]
                return out
    return []


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("old", type=Path)
    p.add_argument("new", type=Path, nargs="?")
    p.add_argument("--record", type=Path)
    p.add_argument("--only", default="")
    p.add_argument("--keep", type=Path)
    p.add_argument("--jobs", type=int, default=os.cpu_count())
    p.add_argument("--show", action="store_true", help="what was printed, too")
    a = p.parse_args()
    if not (a.new or a.record):
        p.error("NEW or --record is needed")
    keep = a.keep or Path(tempfile.mkdtemp(prefix="packs-same-"))
    before = pickle.loads(a.old.read_bytes()) if a.old.suffix == ".pickle" else {}
    record, red, commands = {}, 0, 0

    def both(work):
        name, go = work
        old = before.get(name) or lived(name, go, "old", str(a.old.resolve()), keep)
        return name, old, a.new and differs(old, lived(name, go, "new", str(a.new.resolve()), keep))

    todo = [w for w in works().items() if a.only in w[0]]
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as pool:
        for name, log, wrong in pool.map(both, todo):
            record[name] = log
            commands += len(log)
            red += bool(wrong)
            codes = " ".join(m.group(1) if (m := re.match(r"exit (-?\d+)", said)) else "hand" for _, said, *_ in log)
            print(f"{'DIFFERENT' if wrong else 'recorded' if wrong is None else 'same'} {name}: {codes}", flush=True)
            for line in wrong or ():
                print("    " + line)
            if a.show:
                for what, said, *_ in log:
                    print(f"  $ {what}\n    " + said.replace("\n", "\n    ")[:1500])
    if a.record:
        a.record.write_bytes(pickle.dumps(record))
    if not a.keep:
        shutil.rmtree(keep)
    print(f"{len(todo)} works, {commands} commands, {red} different")
    sys.exit(1 if red else 0)


main()
