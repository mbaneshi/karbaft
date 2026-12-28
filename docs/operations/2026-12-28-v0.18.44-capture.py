#!/usr/bin/env python3
"""2026-12-28-v0.18.44-capture.py TREE OUT OLD NEW OLD_REV PACK: runs TREE/scripts/there-and-back for one pack
with two changes made in memory (the file is not written), and keeps what each page comparison was given, as
served and as the script normalises it, in OUT/PACK-<comparison>.pickle.
The changes: the old version's name (TAG, where the script takes its packs from and looks for names in the old
code) is OLD_REV; and the second `karb-ctl upgrade` (step 5) gets a page comparison of its own, "up again"."""
import pickle, sys
from pathlib import Path
tree, out, old, new, rev, pack = sys.argv[1:]
tree, out = Path(tree), Path(out)
out.mkdir(parents=True, exist_ok=True)
sys.dont_write_bytecode = True
sys.path.insert(0, str(tree / "scripts"))
import upgrade_owner

SUBS = [
    ('TAG, WORK, OLD, NEW = "v0.18.35",', f'TAG, WORK, OLD, NEW = "{rev}",'),
    ('    check("5: karb-ctl upgrade succeeds again",', '    before_again = crawl()\n    check("5: karb-ctl upgrade succeeds again",'),
    ('    own = cfg.read_text()\n', '    same_pages("up again", before_again, crawl(), markup_may=True)\n    own = cfg.read_text()\n'),
]
real_crawl, real_compare, served = upgrade_owner.crawl, upgrade_owner.compare, {}
def crawl(http, seeds, base):
    raw = {}
    def keeping(method, path, *a, **k):
        status, headers, body = http(method, path, *a, **k)
        raw.setdefault(path, (status, body))
        return status, headers, body
    pages, assets = real_crawl(keeping, seeds, base)
    served[id(pages)] = (pages, {p: raw[p] for p in pages})
    return pages, assets
def compare(before, after):
    name = sys._getframe(1).f_locals["name"].replace(" ", "-")
    (out / f"{pack}-{name}.pickle").write_bytes(pickle.dumps((before, after, served[id(before[0])][1], served[id(after[0])][1])))
    return real_compare(before, after)
upgrade_owner.crawl, upgrade_owner.compare = crawl, compare

def main(subs):
    script = tree / "scripts/there-and-back"
    source = script.read_text()
    for find, put in subs:
        assert source.count(find) == 1, f"not found exactly once: {find!r}"
        source = source.replace(find, put)
    sys.argv = [str(script), f"--one={pack}", f"--old={old}", f"--new={new}", f"--work={out}"]
    exec(compile(source, str(script), "exec"), {"__name__": "__main__", "__file__": str(script)})

if __name__ == "__main__": main(SUBS)
