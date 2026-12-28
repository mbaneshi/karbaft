"""2026-12-28-v0.18.50-rows.py TREE OUT OLD NEW: the rows of the visitor counts and of the owner notices, as the old program and as the
new one writes them for the same actions on copies of one made-up site, and the same rows carried through
karb-ctl upgrade and back. Bale is a stand-in server on this machine."""
import sys
from pathlib import Path
tree, out, old, new = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["OUT"] = Path(out)
body = Path(__file__).with_name('2026-12-28-v0.18.50-rows-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
