#!/usr/bin/env python3
"""2026-12-28-v0.18.37-capture.py TREE OUT OLD NEW PACK: runs TREE/scripts/there-and-back for one pack, unchanged, and keeps the
two sets of pages each of its comparisons was given, in OUT/PACK-<n>.pickle (up, back, restore, direct)."""
import pickle, runpy, sys
from pathlib import Path
tree, out, old, new, pack = sys.argv[1:]
tree, out = Path(tree), Path(out)
out.mkdir(parents=True, exist_ok=True)
sys.dont_write_bytecode = True
sys.path.insert(0, str(tree / "scripts"))
import upgrade_owner
real, seen = upgrade_owner.compare, []
def compare(before, after):
    seen.append(1)
    (out / f"{pack}-{len(seen)}.pickle").write_bytes(pickle.dumps((before[0], after[0])))
    return real(before, after)
upgrade_owner.compare = compare
script = str(tree / "scripts/there-and-back")
sys.argv = [script, f"--one={pack}", f"--old={old}", f"--new={new}", f"--work={out}"]
runpy.run_path(script, run_name="__main__")
