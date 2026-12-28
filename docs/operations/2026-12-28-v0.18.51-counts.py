"""2026-12-28-v0.18.51-counts.py TREE OUT OLD NEW [PLANT]: the morning brief (the dashboard's and the message itself), the first-run
checklist and what each sold module says it lacks, on one made-up site: the old program, the new one after
karb-ctl upgrade, the old one again after karb-ctl upgrade. PLANT: row | brief (a fault put in)."""
import sys
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["OUT"], g["PLANT"] = Path(out), (rest[0] if rest else "")
body = Path(__file__).with_name('2026-12-28-v0.18.51-counts-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
