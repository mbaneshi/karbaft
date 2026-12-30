"""Five idle minutes: SQL statements (from the program's own debug log) and CPU."""
import os, sys, time, threading, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import contentplan as c
S = os.environ['S']  # holds old/ (a checkout), bin-old/ and bin-new/
out = {}
def run(which, logging):
    s = c.S(f'{S}/old', f'{S}/bin-{which}/full', __import__('tempfile').mkdtemp())
    if logging:
        os.environ['RUST_LOG'] = 'info,sqlx=debug'
    s.up()
    os.environ.pop('RUST_LOG', None)
    s.channel()
    time.sleep(60)
    def ticks():
        f = open(f'/proc/{s.p.pid}/stat').read().rsplit(')', 1)[1].split()
        return int(f[11]) + int(f[12])
    def count():
        t = re.sub(r'\x1b\[[0-9;]*m', '', open(s.dir + '/serve.log').read())
        return [l for l in t.split('\n') if 'sqlx::query' in l]
    a, b = ticks(), len(count())
    time.sleep(300)
    lines = count()[b:]
    out[which, logging] = ((ticks() - a) / os.sysconf('SC_CLK_TCK'), len(lines), lines)
    s.down()
for logging in (False, True):
    for n in range(1):
        ts = [threading.Thread(target=run, args=(w, logging)) for w in ('old', 'new')]
        for t in ts: t.start(); time.sleep(2)
        for t in ts: t.join()
import collections
for (which, logging), (cpu, n, lines) in sorted(out.items()):
    print(f'{which} logging={logging}: cpu {cpu:.2f} s over 300 s, statements {n if logging else "-"}')
    if logging:
        k = collections.Counter(re.sub(r'.*summary="(.{0,90}).*', r'\1', l) for l in lines)
        for q, m in k.most_common(14):
            print(f'    {m:5d}  {q[:130]}')
