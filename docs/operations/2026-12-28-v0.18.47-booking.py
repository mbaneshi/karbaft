"""2026-12-28-v0.18.47-booking.py TREE OUT OLD NEW CLINIC: what the old and the new program answer about free hours, and the rows their
bookings leave, on copies of one made-up site. CLINIC: big (four locations in four time zones, three providers each,
rooms) | solo (one small clinic, one doctor)."""
import sys
from pathlib import Path
tree, out, old, new, clinic = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["OUT"], g["CLINIC"] = Path(out), clinic
body = Path(__file__).with_name('2026-12-28-v0.18.47-booking-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
