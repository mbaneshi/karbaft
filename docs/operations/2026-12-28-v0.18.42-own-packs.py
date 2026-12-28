#!/usr/bin/env python3
"""2026-12-28-v0.18.42-own-packs.py TREE OUT OLD NEW OLD_REV PACK: capture.py for one of the made-up packs of
395f6765a (bilingual-fa-en, portuguese-base, stage-plans-sample), run on TREE's own scripts/there-and-back and
deploy/karb-ctl. The packs and the script parts that seed and check what only they hold are read from that commit
and added in memory; no file of TREE and nothing of that branch is changed. OLD_REV "v0.18.35" leaves the old
version's name as the script has it."""
import runpy, subprocess, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
THEIRS = "395f6765a"

def own_subs(tree, out):
    src = subprocess.run(["git", "show", f"{THEIRS}:scripts/there-and-back"], cwd=tree, capture_output=True, text=True, check=True).stdout
    packs = Path(out) / "theirs"
    packs.mkdir(parents=True, exist_ok=True)
    tar = subprocess.run(["git", "archive", THEIRS, "scripts/there-and-back-packs"], cwd=tree, capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", str(packs)], input=tar, check=True)
    part = lambda start, end: src[src.index(start):src.index(end, src.index(start))]
    helpers = part("language_seeds, language_words = [], {}\n", "def same_pages(")
    seeding = part("    own = OWN_PACKS / PACK\n", '    systemctl("start", "karb@site.service")\n')
    head_crawl = 'def crawl(more=()): return owner.crawl(http, ["/one", "/two", *more], BASE)\n'
    apply_old = '    r = run(OLD, "pack", "apply", "--config", str(cfg), "--pack", str(packs / "packs" / PACK), "--demo")\n    check(f"old: the {PACK} pack and its demo data are applied", r.returncode == 0, r.stderr[-300:])\n'
    start = '    systemctl("start", "karb@site.service")\n    if not wait_up(): raise SystemExit("there-and-back: the old program does not serve")\n    cookie = login()\n'
    after = lambda line, step, program: (line, line + f'    check_own("{step}", {program})\n')
    return [
        (head_crawl, f"sample_port = free_port()\nOWN_PACKS = Path({str(packs / 'scripts' / 'there-and-back-packs')!r})\n" + helpers),
        (apply_old + start, seeding + start + "    put_on_sale()\n"),
        after('    check("old: a kept-back change is not on the site", not shows("one") and not shows("two") and not questions() & {"پرسش تأییدشده", "پرسش ردشده"})\n', "old", "OLD"),
        after('    same_pages("up", old_pages, crawl(), markup_may=True)\n', "2", "NEW"),
        after('    same_pages("back", old_pages, crawl())\n', "back", "OLD"),
        after('    same_pages("restore", old_pages, crawl())\n', "restore", "OLD"),
    ]

def load(tree):
    return runpy.run_path(str(HERE / "2026-12-28-v0.18.42-capture.py"), run_name="capture")

if __name__ == "__main__":
    tree, out, old, new, rev, pack = sys.argv[1:]
    g = load(tree)
    g["main"]([s for s in g["SUBS"] if rev != "v0.18.35" or not s[0].startswith("TAG,")] + own_subs(tree, out))
