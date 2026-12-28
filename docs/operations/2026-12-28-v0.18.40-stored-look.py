"""2026-12-28-v0.18.40-stored-look.py TREE OUT OLD NEW WHEN WAY [KEY]: salon site; a stored look with a key the program does not know.
WHEN: before (planted while OLD runs) | after (planted while NEW runs). WAY: upgrade-old | rollback. KEY: top | nested."""
import sys, re, json, hashlib
from pathlib import Path
tree, out, old, new, when, way, *rest = sys.argv[1:]
NOSAVE = "nosave" in rest
rest = [r for r in rest if r != "nosave"]
kind = rest[0] if rest else "top"
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
head = source[:source.index("\n# --- a booking through the public page")]
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(head, str(script), "exec"), g)
g.update(WHEN=when, WAY=way, KIND=kind, NOSAVE=NOSAVE)
body = Path(__file__).with_name('2026-12-28-v0.18.40-stored-look-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
