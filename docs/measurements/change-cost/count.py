#!/usr/bin/env python3
"""What did a change cost? Counted from the record of the run, the same on both sides.

Usage: count.py <record.jsonl> <tree> <started-commit>
  changed  files that differ from the start (new and deleted included; ignored build output not)
  opened   files of the tree the run looked INTO: read, edited, or named in a shell command that
           shows content (globs are expanded) or searches in that one named file. A search over a
           folder or a glob opens nothing by itself; what it finds counts only when it is then
           opened. Commands that build, test, list or format open nothing.
  places   changed plus opened, each file once: the plan's "places to know"
  crates   how many crates (or other top-level parts) those places lie in
  minutes  from the first act to the last entry of the record; green_after = until the last ALL GREEN;
           check = of those, spent in green.sh (the same for every task, so shown apart)
"""
import json, os, re, subprocess, sys, glob, datetime
rec, tree, start = sys.argv[1], os.path.realpath(sys.argv[2]), sys.argv[3]
git = lambda *a: subprocess.run(['git', '-C', tree, *a], capture_output=True, text=True, check=True).stdout
git('add', '-A', '-N')
changed = set(git('-c', 'core.quotepath=off', 'diff', '--no-renames', '--name-only', start).split('\n')) - {''}
lines = [l.split('\t') for l in git('diff', '--no-renames', '--numstat', start).splitlines()]
known = set(git('-c', 'core.quotepath=off', 'ls-tree', '-r', '--name-only', start).split('\n')) | changed
SHOW = re.compile(r'\b(cat|sed|head|tail|less|more|grep|egrep|rg|awk|diff|jq|wc|nl|perl|python3?|cp|mv)\b')
FIND = re.compile(r'^\s*(\w+=\S*\s+)*(e?grep|rg)\b')
SKIP = re.compile(r'^\s*(cargo|pnpm|npx|node|git\s+(status|add|stash|checkout)|ls|find|\S*green\.sh|\S*ci-test)\b')
opened, dirs, when, tools, green, outside = set(), {tree}, [], {}, None, set()
def look(token, where):
    if not token or len(token) > 300: return
    for base in where:
        p = token if token.startswith('/') else os.path.join(base, token)
        for q in (glob.glob(p) if any(c in p for c in '*?[') else [p]):
            r = os.path.relpath(os.path.realpath(q), tree)
            if r in known: opened.add(r)
for l in open(rec):
    e = json.loads(l)
    if when and e.get('timestamp'): when.append(e['timestamp'])
    m = e.get('message') or {}
    for c in m.get('content') if isinstance(m.get('content'), list) else []:
        if c.get('type') == 'tool_result' and 'ALL GREEN' in json.dumps(c.get('content')): green = e['timestamp']
        if c.get('type') != 'tool_use': continue
        if not when: when.append(e['timestamp'])
        i = c['input']; tools[c['name']] = tools.get(c['name'], 0) + 1
        for k in ('file_path', 'path', 'notebook_path'):
            if isinstance(i.get(k), str):
                p = os.path.realpath(i[k]); look(i[k], [tree])
                if not p.startswith((tree, '/tmp/claude-0/')): outside.add(p)
        cmd = i.get('command') if c['name'] == 'Bash' else None
        if not cmd: continue
        for p in re.findall(r'/home/user/[\w./-]+', cmd):
            if not os.path.realpath(p).startswith((tree, '/home/user/green.sh', '/home/user/target-', '/home/user/logs-', '/tmp/claude-0/')): outside.add(p)
        for d in re.findall(r'\bcd\s+([^\s;&|)]+)', cmd):
            for b in list(dirs):
                q = os.path.realpath(os.path.join(b, d))
                if q.startswith(tree) and os.path.isdir(q): dirs.add(q)
        body = re.sub(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b", lambda m: ' '.join(re.findall(r"""['"]([\w@./+\[\]()-]+/[\w@./+\[\]()-]+)['"]""", m.group(0))), cmd, flags=re.S)
        for part in re.split(r'&&|\|\||;|\n|\|', body):
            if SKIP.match(part) or not (SHOW.search(part) or '>' in part or body != cmd): continue
            finds = FIND.match(part)
            for t in re.split(r"[\s'\"=,:<>`]+", part):
                if finds and any(c in t for c in '*?[{'): continue
                look(re.sub(r'^\$?\(|\)$', '', t), dirs)
def check():
    # green.sh prints seconds per part into the record; the last full run counts
    text = ''.join(json.dumps(json.loads(l).get('message') or {}, ensure_ascii=False) for l in open(rec))
    last = text.rfind('ALL GREEN'); part_s = re.findall(r'(?:green|RED) +(\S+) (\d+) s', text[:last] if last > 0 else '')
    return round(sum({n: int(s) for n, s in part_s}.values()) / 60, 1)
T = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00'))
mins = lambda a, b: round((T(b) - T(a)).total_seconds() / 60, 1)
places = opened | changed
part = lambda p: '/'.join(p.split('/')[:3 if p.startswith(('crates/modules/', 'crates/providers/')) else 2])
print(json.dumps({'changed': len(changed), 'opened': len(opened), 'places': len(places), 'parts': len({part(p) for p in places}),
  'lines_added': sum(int(a) for a, _, _ in lines if a != '-'), 'lines_removed': sum(int(b) for _, b, _ in lines if b != '-'),
  'minutes': mins(when[0], when[-1]), 'green_after': green and mins(when[0], green), 'check_minutes': check(), 'tools': tools, 'outside': sorted(outside),
  'changed_files': sorted(changed), 'only_opened': sorted(opened - changed)}, ensure_ascii=False, indent=1))
