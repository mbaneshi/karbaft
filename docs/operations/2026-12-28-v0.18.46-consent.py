"""2026-12-28-v0.18.46-consent.py TREE OUT OLD NEW BASE [PLANT]: a shop order and a form sent in the base language and in a second
language of one made-up site, by the old program, by the new one (after karb-ctl upgrade) and by the old one again
(karb-ctl upgrade back). BASE: fa (second language en) | ar | en | pt (second language fa). PLANT: text | type |
lost | export (a fault put in, to see a check turn red)."""
import sys
from pathlib import Path
tree, out, old, new, base, *rest = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["PLANT"], g["OUT"], g["SITE"] = (rest[0] if rest else ""), Path(out), base
body = Path(__file__).with_name('2026-12-28-v0.18.46-consent-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
