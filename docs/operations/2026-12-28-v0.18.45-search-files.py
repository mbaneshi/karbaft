"""2026-12-28-v0.18.45-search-files.py TREE OUT OLD NEW [PLANT]: robots.txt, sitemap.xml and rss.xml, byte for byte, of the old program,
the new one (after karb-ctl upgrade) and the old one again (karb-ctl upgrade back), on one made-up site with two
languages, hidden pages and posts, under several base addresses. TREE: a checkout of the new version. OLD, NEW:
programs built with mcp. PLANT: base | hidden | back (a fault put in, to see the comparison turn red)."""
import sys
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source[:source.index("\n# --- a booking through the public page")], str(script), "exec"), g)
g["PLANT"], g["OUT"] = (rest[0] if rest else ""), Path(out)
body = Path(__file__).with_name('2026-12-28-v0.18.45-search-files-body.py')
exec(compile(body.read_text(), str(body), 'exec'), g)
