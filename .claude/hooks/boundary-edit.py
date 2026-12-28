#!/usr/bin/env python3
"""A warning while editing: this edit raises a count the boundary guards hold
(crates/core/tests/debt_guard.rs, architecture.rs, write_rule.rs).

It never refuses: it always exits 0 and takes no permission decision. It is a PreToolUse
hook for Edit, Write and MultiEdit; it builds the file as it would be after the edit, counts
in that one file what the guards count, before and after, and says one sentence per count
that rose, with the place where such code belongs. The guards decide, not this. It looks at
one file at a time: a line moved from one file to another is a rise in the second.

Tried by scripts/test-boundary-edit.
"""
import json, re, sys, os

SQLITE_ONLY = ["json_extract(", "json_each(", "json_set(", "strftime(", "datetime(", "julianday(",
               "INSERT OR ", "REPLACE INTO", "PRAGMA", "rowid", "GLOB ", "AUTOINCREMENT"]
INSTEAD = {
    "module raw sqlx::query": "put the query in the owning module's one function for that table and call it",
    "module SQLite types": "take the module's Db, Read or Tx from core::sdk; do not name the storage type",
    "module SQLite-only SQL": "use plain SQL a second database would run, or ask the owning kernel function",
    "page builder named in the kernel": "register what it offers through a door the page builder fills; the ties are listed in architecture.rs",
    "language named outside the kernel": "ask the kernel for the site's language; do not match on Lang here",
    "core::sdk names": "keep the type in the module that needs it; the sdk is a promise to every module (FD-69)",
    "ways to register in ModuleBuilder": "declare it through a way that exists; a new way is a decision for the kernel's owner",
    "write outside the queue": "begin every write with db::begin_write (crates/core/tests/write_rule.rs)",
    "server knows a module": "ask the module through a door it registers, so the server names no module",
}

def lex(src, keep_strings=False):
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]; two = src[i:i+2]
        if two == "//":
            while i < n and src[i] != "\n": i += 1
        elif two == "/*":
            d = 1; i += 2
            while i < n and d:
                if src[i:i+2] == "/*": d += 1; i += 2
                elif src[i:i+2] == "*/": d -= 1; i += 2
                else:
                    if src[i] == "\n": out.append("\n")
                    i += 1
        elif c == "r" and (i == 0 or not (src[i-1].isalnum() or src[i-1] == "_") or src[i-1] == "b") and re.match(r'r#*"', src[i:i+12]):
            h = re.match(r'r(#*)"', src[i:]).group(1); start = i
            i += 2 + len(h); end = '"' + h
            j = src.find(end, i); j = n if j < 0 else j + len(end)
            seg = src[start:j]; i = j
            out.append(seg if keep_strings else '""' + "\n" * seg.count("\n"))
        elif c == '"':
            start = i; i += 1
            while i < n and src[i] != '"':
                i += 2 if src[i] == "\\" else 1
            i += 1; seg = src[start:i]
            out.append(seg if keep_strings else '""' + "\n" * seg.count("\n"))
        elif c == "'":
            m = re.match(r"'(\\.[^']{0,8}|[^\\'])'", src[i:i+14])
            if m: out.append("''"); i += m.end()
            else: out.append(c); i += 1
        else:
            out.append(c); i += 1
    return drop_tests("".join(out))

def drop_tests(code):
    res, i = [], 0
    while True:
        j = code.find("#[cfg(test)]", i)
        if j < 0: res.append(code[i:]); break
        res.append(code[i:j]); k = j + len("#[cfg(test)]")
        while True:
            m = re.match(r"\s*#\[", code[k:])
            if not m: break
            d = 0; k += m.end() - 2
            while k < len(code):
                d += code[k] == "["; d -= code[k] == "]"; k += 1
                if d == 0: break
        depth = 0
        while k < len(code):
            ch = code[k]
            if ch in "([": depth += 1
            elif ch in ")]": depth -= 1
            elif ch == ";" and depth == 0: k += 1; break
            elif ch == "{" and depth == 0:
                d = 0
                while k < len(code):
                    d += code[k] == "{"; d -= code[k] == "}"; k += 1
                    if d == 0: break
                break
            k += 1
        res.append("\n" * code[j:k].count("\n")); i = k
    return "".join(res)

def sdk_names(code):
    n = 0
    for m in re.finditer(r"pub use ([^;]*);", code):
        tree = m.group(1)
        n += len(re.findall(r"[A-Za-z_][A-Za-z0-9_]*(?=\s*(?:,|\}|$))", tree)) if "{" in tree else (0 if tree.strip().endswith("self") else 1)
    return n + len(re.findall(r"pub mod ", code))

def ways(code):
    at = code.find("impl ModuleBuilder {")
    if at < 0: return 0
    body = code[at + len("impl ModuleBuilder {"):]
    d, n = 1, 0
    for i, ch in enumerate(body):
        if ch == "{": d += 1
        elif ch == "}":
            d -= 1
            if d == 0: break
        elif d == 1 and body.startswith("pub fn ", i): n += 1
    return n

def counts(path, text):
    p = path.replace("\\", "/")
    c = {}
    if "/tests/" in p or p.endswith("/tests.rs") or "/target/" in p or not p.endswith(".rs"):
        return c
    m = re.search(r"crates/(?:modules|providers)/[^/]+/src/|crates/([^/]+)/src/", p)
    if not m: return c
    code, with_strings = lex(text), lex(text, True)
    in_module = "crates/modules/" in p
    in_core = "crates/core/src/" in p
    if in_module:
        c["module raw sqlx::query"] = code.count("sqlx::query")
        c["module SQLite types"] = code.count("SqliteConnection") + code.count("SqlitePool")
        c["module SQLite-only SQL"] = sum(1 for l in with_strings.split("\n") if any(k in l for k in SQLITE_ONLY))
    if in_core:
        rel = p.split("crates/core/src/")[1]
        if not (rel.startswith(("site/", "theme/")) or rel == "view.rs"):
            c["page builder named in the kernel"] = len(re.findall(r"crate::(?:site|theme|view)\b", code))
        if rel == "sdk.rs": c["core::sdk names"] = sdk_names(code)
        if rel == "module.rs": c["ways to register in ModuleBuilder"] = ways(code)
    if not in_core:
        c["language named outside the kernel"] = sum(1 for l in code.split("\n") if re.search(r"Lang::[A-Z]", l))
    if "crates/server/src/" in p:
        c["server knows a module"] = sum(1 for l in with_strings.split("\n") if "karb_module_" in l)
    if not p.endswith("crates/core/src/db.rs"):
        c["write outside the queue"] = len(re.findall(r"begin_with\(|\"BEGIN IMMEDIATE\"", with_strings))
    return c

def after_edit(tool, ti, old):
    if tool == "Write": return ti.get("content", "")
    edits = ti.get("edits") if tool == "MultiEdit" else [ti]
    text = old
    for e in edits:
        o, nw = e.get("old_string", ""), e.get("new_string", "")
        if not o: continue
        text = text.replace(o, nw) if e.get("replace_all") else text.replace(o, nw, 1)
    return text

def main():
    try:
        call = json.load(sys.stdin)
    except ValueError:
        return 0  # not a tool call we understand: nothing to say
    tool, ti = call.get("tool_name", ""), call.get("tool_input", {})
    if tool not in ("Edit", "Write", "MultiEdit"): return 0
    path = ti.get("file_path", "")
    try: old = open(path).read()
    except OSError: old = ""
    new = after_edit(tool, ti, old)
    a, b = counts(path, old), counts(path, new)
    rose = [(k, a.get(k, 0), v) for k, v in b.items() if v > a.get(k, 0)]
    if not rose: return 0
    says = "\n".join(
        f"boundary warning: {k} rises from {x} to {y} in {os.path.basename(path)}. "
        f"Better: {INSTEAD[k]}." for k, x, y in rose)
    says += "\nThe edit goes through. If the rise stays, scripts/boundary-check is red until the number is raised with a reason."
    print(json.dumps({"systemMessage": says, "hookSpecificOutput": {
        "hookEventName": "PreToolUse", "additionalContext": says}}))
    return 0

if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass  # a warning that breaks must not stand in the way of an edit
    sys.exit(0)
