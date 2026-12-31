#!/usr/bin/env python3
"""Moves the view descriptions out of the server into crates/views (karb-views).

Run it in a clean tree on the head that is to be moved:

    python3 docs/handover/row-views-move.py --check   only the guards
    python3 docs/handover/row-views-move.py           the move, staged, not committed

It stops, changing nothing, on a view file it does not know, on a line of
views.rs that reaches anything but `karb_core::view`, or on a page it cannot
edit. A new view file: add its name to VIEWS. A new reach into the server or
the kernel: decide where it goes, then teach the script.
"""

import json
import os
import re
import subprocess
import sys

VIEWS = """bar-chart data-table donut-chart entity-form follow-status host-list
inbox-list line-chart list-detail report-panel request-list stat-card
view-footnote view-grid view-section view-stack view-tabs wallet-figures""".split()

SERVER = "crates/server/src"
CRATE = "crates/views"

# The one block of views.rs that reaches the module registry. It stays with the
# server; word for word, or the script stops.
REGISTRY_USE = "use karb_core::module::ModuleRegistry;\n"
BLOCK_START = "/// Lists the dashboard reads the modules declared (`NamedRead::screen`),\n"
BLOCK = BLOCK_START + """/// served at `GET /v1/reads/{name}`. A second declaration of a name that
/// differs from the first is refused.
pub fn install_module_reads(modules: &ModuleRegistry) -> anyhow::Result<()> {
    for r in modules.screen_reads().screens() {
        let decl = ReadDecl {
            name: r.name,
            label: r.label,
            shape: Shape::Scalar,
            filters: r.filters,
            fields: r.fields.leak(),
            route: MODULE_READ,
            permission: r.right,
        };
        view::register_read(&r.owner, decl)?;
    }
    Ok(())
}

pub(crate) const MODULE_READ: &str = "GET /v1/reads/{name}";

"""

MODULE_READS_HEAD = """//! The dashboard reads the modules declared, put into the views' registry.
//! It stays with the server: `karb-views` reaches the kernel by
//! `karb_core::view` only, and this asks the module registry.

use karb_core::module::ModuleRegistry;
use karb_core::view::{self, ReadDecl, Shape};

"""

MANIFEST = """[package]
name = "karb-views"
edition.workspace = true
license.workspace = true
version.workspace = true
authors.workspace = true

# The dashboard's view descriptions and reads. Of the kernel: `karb_core::view`.
[dependencies]
anyhow = "1.0.105"
karb-core = { path = "../core" }
serde_json = "1.0.154"

[lints.rust]
unsafe_code = "forbid"
"""

problems = []


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def run(*cmd, env=None):
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, check=True, env={**os.environ, **(env or {})})


def once(text, old, new, where):
    """`text` with the one `old` replaced; anything else is a problem."""
    if text.count(old) != 1:
        problems.append(f"{where}: expected once, found {text.count(old)}: {old!r}")
        return text
    return text.replace(old, new)


def guard_files():
    want = {f"{SERVER}/views.rs", f"{SERVER}/views_assistant.json"}
    want |= {f"{SERVER}/views/{v}.json" for v in VIEWS}
    tracked = subprocess.run(
        ["git", "ls-files", f"{SERVER}/views*"], capture_output=True, text=True, check=True
    ).stdout.split()
    problems.extend(f"new view file, not in this script: {f}" for f in sorted(set(tracked) - want))
    problems.extend(f"expected and gone: {f}" for f in sorted(want - set(tracked)))


def guard_lines(text):
    allowed = {f'    ("{v}", include_str!("views/{v}.json")),' for v in VIEWS}
    allowed |= {
        'pub const ASSISTANT: &str = include_str!("views_assistant.json");',
        '        let file = format!("crates/server/src/views/{type_}.json");',
        '    let file = "crates/server/src/views_assistant.json";',
    }
    reach = re.compile(r"\b(crate|super)::|\bkarb_(?!core::view::)|include\w*!|env!|#\[path|^\s*(pub\s+)?mod\s|crates/")
    use = re.compile(r"^\s*(pub\s+)?use\s")
    fine_use = re.compile(r"^use (karb_core::view::\{[\w, ]+\}|std::[\w:{}, ]+);$")
    for n, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("//") or line in allowed:
            continue
        if use.match(line):
            if not fine_use.match(line):
                problems.append(f"views.rs (as moved) line {n}, unexpected use: {line.strip()}")
        elif reach.search(line):
            problems.append(f"views.rs (as moved) line {n}, unexpected: {line.strip()}")


def leaves(page, module_reads):
    page = once(page, "`server/views_assistant.json`, ", "", "LEAVES.md")
    page = once(page, "`server/views.rs`, `server/views/`, ",
                "`server/module_reads.rs`, " if module_reads else "", "LEAVES.md")
    # The numbers are written by the counter below.
    row = ("| Dashboard views | `karb-views`, a crate of its own; it still asks the kernel "
           "through names no module may use | 0 | 0 | 0 |\n")
    page = once(page, "| Stays: server |", row + "| Stays: server |", "LEAVES.md")
    return once(page, "- **Stays: server**", "- **Dashboard views** `views/`\n- **Stays: server**",
                "LEAVES.md")


def main():
    os.chdir(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True,
                            text=True, check=True).stdout.strip())
    if os.path.exists(CRATE):
        sys.exit(f"FAIL {CRATE} is there already: run this on a head before the move")
    check_only = "--check" in sys.argv[1:]
    if not check_only and subprocess.run(["git", "diff", "--quiet", "HEAD"]).returncode:
        sys.exit("FAIL the tree has changes: commit them first")
    guard_files()

    code = read(f"{SERVER}/views.rs")
    module_reads = REGISTRY_USE in code or BLOCK_START in code
    if module_reads:
        code = once(code, REGISTRY_USE, "", "views.rs")
        code = once(code, BLOCK, "", "views.rs, the module reads block (changed?)")
    guard_lines(code)
    for name in ("views/{type_}.json", "views_assistant.json"):
        code = once(code, f"{SERVER}/{name}", f"{CRATE}/src/{name}", "views.rs")

    edits = {}

    def edit(path, *pairs):
        text = edits.get(path) or read(path)
        for old, new in pairs:
            text = once(text, old, new, path)
        edits[path] = text

    edit("Cargo.toml", ('"crates/daftar", ', '"crates/views", "crates/daftar", '))
    edit("crates/server/Cargo.toml",
         ('karb-look = { path = "../look" }\n',
          'karb-look = { path = "../look" }\nkarb-views = { path = "../views" }\n'))
    if module_reads:
        edit(f"{SERVER}/lib.rs",
             ("pub mod views;\n",
              "mod module_reads;\npub mod views {\n    pub use crate::module_reads::*;\n"
              "    pub use karb_views::*;\n}\n"))
    else:
        edit(f"{SERVER}/lib.rs", ("pub mod views;\n", "pub use karb_views as views;\n"))
    edit("crates/server/tests/views.rs", ('.join("src/views")', '.join("../views/src/views")'))
    edit("crates/server/tests/answers.rs",
         ("`crates/server/src/views_assistant.json`", "`crates/views/src/views_assistant.json`"))
    edit(".github/CODEOWNERS",
         ("/crates/daftar/  @mbaneshi\n", "/crates/daftar/  @mbaneshi\n/crates/views/   @mbaneshi\n"))

    # Module ids written in views.rs leave the server's count with the file.
    ratchet = "crates/server/tests/boundary_ratchet.json"
    lines = read(ratchet).splitlines(keepends=True)
    mine = [l for l in lines if l.strip().startswith('"crates/server/src/views.rs":')]
    if len(mine) > 1:
        problems.append(f"{ratchet}: the views.rs count stands twice")
    elif mine:
        at = lines.index(mine[0])
        if not mine[0].rstrip().endswith(","):  # last of its list
            lines[at - 1] = lines[at - 1].rstrip().rstrip(",") + "\n"
        del lines[at]
    edits[ratchet] = "".join(lines)
    try:
        json.loads(edits[ratchet])
    except ValueError as e:
        problems.append(f"{ratchet}: not JSON after the edit: {e}")

    counter = "crates/core/tests/leaves_map.rs"
    text = read(counter)
    found = re.search(r"const CRATES: \[&str; (\d+)\] = \[(.*)\];", text)
    if found:
        edits[counter] = text.replace(
            found[0], f'const CRATES: [&str; {int(found[1]) + 1}] = [{found[2]}, "views"];')
    else:
        problems.append(f"{counter}: no CRATES list")
    edits["docs/architecture/LEAVES.md"] = leaves(read("docs/architecture/LEAVES.md"), module_reads)

    if problems:
        sys.exit("\n".join(f"FAIL {p}" for p in problems))
    print(f"ok: {len(VIEWS)} view files, module reads block: {'yes' if module_reads else 'no'}")
    if check_only:
        return

    os.makedirs(f"{CRATE}/src/views")
    run("git", "mv", f"{SERVER}/views.rs", f"{CRATE}/src/lib.rs")
    run("git", "mv", f"{SERVER}/views_assistant.json", f"{CRATE}/src/views_assistant.json")
    for v in VIEWS:
        run("git", "mv", f"{SERVER}/views/{v}.json", f"{CRATE}/src/views/{v}.json")
    write(f"{CRATE}/src/lib.rs", code)
    write(f"{CRATE}/Cargo.toml", MANIFEST)
    if module_reads:
        write(f"{SERVER}/module_reads.rs", MODULE_READS_HEAD + BLOCK.rstrip("\n") + "\n")
    for path, text in edits.items():
        write(path, text)
    run("cargo", "update", "--workspace", "--offline")
    run("cargo", "fmt", "--all")
    # First pass writes the page's numbers; the lines that named a module left
    # the server with views.rs, so their count in debt_guard.rs may have fallen.
    first = subprocess.run(["scripts/boundary-check"], capture_output=True, text=True,
                           env={**os.environ, "UPDATE_LEAVES": "1"})
    fell = re.search(r"module's table: (\d+), (\d+) listed\. It fell", first.stdout)
    if fell:
        guard = "crates/core/tests/debt_guard.rs"
        old = f"const SERVER_TO_MODULE_LINES: usize = {fell[2]};"
        write(guard, once(read(guard), old, old.replace(fell[2], fell[1]), guard))
        if problems:
            sys.exit("\n".join(f"FAIL {p}" for p in problems))
        print(f"server lines that name a module: {fell[2]} -> {fell[1]}")
    run("scripts/boundary-check")
    run("git", "add", "-A", "crates", "docs/architecture/LEAVES.md", "Cargo.toml", "Cargo.lock",
        ".github/CODEOWNERS")
    print("staged. Now run the proofs in docs/handover/row-views.md, then commit.")


if __name__ == "__main__":
    main()
