from karb import *
import re, glob
s = Site().start(); seen = {}
for m in s.api('GET', '/v1/modules')[1]:
    for e in m['entities']:
        k = e.get('keeps') or ''; seen.setdefault(k, []).append(e['type'])
        if not (10 <= len(k) <= 200 and re.search('[\u0600-\u06ff]', k)): check(f"{e['type']} says why", False, k)
check('every type says why', '' not in seen, seen.get('')); check('no two share one', all(len(v) == 1 for v in seen.values()), [v for v in seen.values() if len(v) > 1][:3]); s.stop()
f = TREE + '/crates/modules/faq/src/lib.rs'; src = open(f).read(); cut = re.sub(r'(?:[ \t]*///[^\n]*\n)*[ \t]*const KEEPS\b.*?;\n', '', src, count=1, flags=re.S)
check('faq declares KEEPS', cut != src)
def cargo(): return subprocess.run(['cargo', 'check', '-q', '--locked', '-p', 'karb-module-faq'], cwd=TREE, capture_output=True, text=True)
try: open(f, 'w').write(cut); r = cargo()
finally: open(f, 'w').write(src)
check('without it, no build, and the message names it', cut != src and r.returncode != 0 and 'KEEPS' in r.stderr, r.stderr[-300:])
check('the scaffold has it', 'KEEPS' in open(TREE + '/scripts/new-karb').read()); check('the guide has it', 'KEEPS' in open(TREE + '/docs/guides/new-karb.md').read())
check('the dashboard reads it', any('keeps' in open(x).read() for x in glob.glob(TREE + '/web/dashboard/src/**/*.svelte', recursive=True))); end()
