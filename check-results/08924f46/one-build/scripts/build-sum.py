#!/usr/bin/env python3
"""build-sum.py make|check <tree> <folder of programs> <manifest.json>

make  (on the building machine) writes what the programs were built from and
      the sha256 of each of them.
check (on a runner, before the first test) works out the same from the
      RUNNER's own tree, toolchain and settings and refuses on any difference.
This finds a wrong or damaged build. It is not a signature: the manifest has to
come from the same place the runner trusts for the build."""
import glob, hashlib, json, os, platform, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ARGS = "test --no-run --workspace --locked --lib --bins --test *"
PREFIXES = ("CARGO_PROFILE_", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_INCREMENTAL", "KARB_VERSION", "KARB_BUILD")


def out(*cmd, cwd=None):
    return subprocess.check_output(cmd, text=True, cwd=cwd, stderr=subprocess.DEVNULL).strip()


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def claim(tree):
    """What this machine expects a build of <tree> to have been made from."""
    # Only the committed tree counts: a changed file means another tree.
    if out("git", "status", "--porcelain", "--untracked-files=no", cwd=tree):
        sys.exit("REFUSED: the tree has changed files")
    try:
        rustc = out("rustc", "-vV", cwd=tree)
    except (OSError, subprocess.CalledProcessError):
        sys.exit("REFUSED: no rustc here to say which toolchain is expected")
    return {
        "tree": out("git", "rev-parse", "HEAD^{tree}", cwd=tree),
        "rustc": rustc,
        "ci-cargo.toml": sha(os.path.join(tree, ".github/ci-cargo.toml")),
        "settings": {k: v for k, v in sorted(os.environ.items()) if k.startswith(PREFIXES)},
        "cargo": ARGS,
        "machine": platform.machine() + " " + " ".join(platform.libc_ver()),
        # The programs hold absolute paths of the tree and the target folder.
        "tree path": os.path.realpath(tree),
        "target path": os.environ.get("CARGO_TARGET_DIR", ""),
    }


def total(c):
    return hashlib.sha256(json.dumps(c, sort_keys=True).encode()).hexdigest()


def programs(folder):
    return sorted(os.path.relpath(p, folder) for p in glob.glob(folder + "/**", recursive=True) if os.path.isfile(p))


def hashes(folder, names):
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        return dict(zip(names, pool.map(lambda n: sha(os.path.join(folder, n)), names)))


def main():
    mode, tree, folder, manifest = sys.argv[1:5]
    mine = claim(tree)
    if mode == "make":
        m = {"sum": total(mine), "built from": mine, "files": hashes(folder, programs(folder))}
        with open(manifest, "w") as f:
            json.dump(m, f, indent=1, sort_keys=True)
        print(f"MADE sum {m['sum']} tree {mine['tree']}, {len(m['files'])} files")
        return
    if mode != "check":
        sys.exit("make or check")
    m = json.load(open(manifest))
    bad = [f"{k}: built with {m['built from'].get(k)!r}, expected {mine[k]!r}"
           for k in mine if m["built from"].get(k) != mine[k]]
    if not bad and m["sum"] != total(mine):
        bad.append("the sum in the manifest does not match its contents")
    if not bad:
        here = programs(folder)
        bad += [f"missing file {n}" for n in sorted(set(m["files"]) - set(here))]
        bad += [f"file that was not built {n}" for n in sorted(set(here) - set(m["files"]))]
        both = sorted(set(here) & set(m["files"]))
        bad += [f"changed file {n}" for n, h in hashes(folder, both).items() if h != m["files"][n]]
    if bad:
        print("REFUSED, no test is run:")
        for b in bad[:20]:
            print("  " + b)
        sys.exit(1)
    print(f"ACCEPTED sum {m['sum']} tree {mine['tree']}, {len(m['files'])} files")


if __name__ == "__main__":
    main()
