"""2026-12-28-v0.18.42-run-one.py MODE TREE OUT OLD NEW REV PACK [PLANT]: one pack's run, with every file karb-ctl set
aside copied to OUT/aside-PACK before the script reads it. MODE: counted (capture.py's changes) | unchanged (none).
The made-up packs get their parts from the own-packs file beside this one. PLANT: one planted fault."""
import sys, runpy
from pathlib import Path
mode, tree, out, old, new, rev, pack, *plant = sys.argv[1:]
ops = Path(__file__).resolve().parent
sys.argv = ["x", tree, out, old, new, rev, pack]
g = runpy.run_path(str(ops / "2026-12-28-v0.18.42-capture.py"), run_name="capture")
subs = g["SUBS"] if mode == "counted" else []
if pack in ("bilingual-fa-en", "portuguese-base", "stage-plans-sample"):
    o = runpy.run_path(str(ops / "2026-12-28-v0.18.42-own-packs.py"), run_name="own")
    subs = subs + o["own_subs"](Path(tree), out)
ANCHOR = "    def set_aside(with_wal):\n"
subs = subs + [(ANCHOR, f'''    keep = Path({str(Path(out) / ("aside-" + pack) / "aside")!r}); keep.mkdir(parents=True, exist_ok=True)
    for f_ in data.glob("karb.db*.before-*"): shutil.copy(f_, keep / f_.name)
''' + ANCHOR)]
UP = '    same_pages("up", old_pages, crawl(), markup_may=True)\n'
def sql(db, query):
    return f'    k = sqlite3.connect({db}); n = k.execute({query!r}).rowcount; k.commit(); k.close(); info("PLANTED rows: %d" % n); assert n >= 1\n'
if plant:
    ROW = "DELETE FROM faq_faq_item WHERE rowid = (SELECT min(rowid) FROM faq_faq_item)"
    P = {
        "words": (UP, sql('data / "karb.db"', "UPDATE site_page SET data = json_set(data, '$.doc.sections[0].blocks[0].props.title', 'PLANTED') WHERE json_extract(data, '$.slug') = 'one'") + UP),
        "row-back": ('    restored = dump(data / "karb.db")\n', sql('data / "karb.db"', ROW) + '    restored = dump(data / "karb.db")\n'),
        "row-direct": ('    c, p, served, first, first_files = direct(top / "copy-upgraded", "direct")\n',
                       sql('top / "copy-upgraded" / "karb.db"', ROW) + '    c, p, served, first, first_files = direct(top / "copy-upgraded", "direct")\n'),
        "english": (UP, sql('data / "karb.db"', "DELETE FROM translation WHERE rowid = (SELECT min(rowid) FROM translation WHERE target_type = 'page' AND lang = 'en')") + UP),
        "plan": (UP, sql('data / "karb.db"', "UPDATE plan SET active = 0 WHERE rowid = (SELECT min(rowid) FROM plan)") + UP),
    }
    subs = subs + [P[plant[0]]]
g["main"](subs)
