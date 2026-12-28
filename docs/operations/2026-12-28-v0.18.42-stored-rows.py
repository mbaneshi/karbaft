"""2026-12-28-v0.18.42-stored-rows.py TREE OUT OLD NEW [PLANT]: the same input given to OLD and to NEW from the same starting database;
the rows each leaves are compared column by column, with types; then OLD reads what NEW wrote.
TREE: a checkout of the new version (its scripts/there-and-back and deploy/karb-ctl). OLD, NEW: programs built
with mcp,channels. PLANT: rows | answers | readback (a fault put in, to see the comparison turn red)."""
import sys
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["PLANT"], g["OUT"] = (rest[0] if rest else ""), Path(out)
body = Path(__file__).with_name('2026-12-28-v0.18.42-stored-rows-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
