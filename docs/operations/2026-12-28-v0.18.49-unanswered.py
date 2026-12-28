"""2026-12-28-v0.18.49-unanswered.py TREE OUT OLD NEW [PLANT]: Bale messages whose send ran to its time limit with no answer, written by the new program, then
read by the old one after karb-ctl upgrade with the old program. Bale is a stand-in server on this machine that
takes the request and never answers. PLANT: queued | delivery (a fault put in, to see the check turn red)."""
import sys
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["OUT"], g["PLANT"] = Path(out), (rest[0] if rest else "")
body = Path(__file__).with_name('2026-12-28-v0.18.49-unanswered-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
