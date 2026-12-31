// Old against new page of the sales numbers, in a browser; how to run it: ../sales-numbers-by-use.md
const { chromium } = require('playwright'); const fs = require('fs'); const { spawn, spawnSync, execFileSync } = require('child_process');
const S = process.env.BYUSE, D = S + '/sales'; const PW = 'made-up '.repeat(3);
const bin = (v) => `${S}/target-${v}/release/karb`; const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let port = 18200;
const conf = (dir, tz, p) => { fs.writeFileSync(`${dir}/karb.toml`, `data_dir = "${dir}"\nbind = "127.0.0.1:${p}"\nbase_url = "http://127.0.0.1:${p}/"\ntimezone = "${tz}"\n`); return `${dir}/karb.toml`; };
const db = (dir) => fs.readdirSync(dir).filter((f) => f.endsWith('.db'))[0];
const py = (code, ...a) => execFileSync('python3', ['-I', '-c', code, ...a]).toString();
async function serve(v, dir, tz, nowSec) {
  const p = port++; const c = conf(dir, tz, p);
  const env = { ...process.env }; if (nowSec) { env.LD_PRELOAD = D + '/shift.so'; env.SHIFT_TO = String(nowSec); }
  const log = fs.openSync(`${dir}/log`, 'a'); const h = spawn(bin(v), ['serve', '--config', c], { env, stdio: ['ignore', log, log] });
  for (let i = 0; i < 200; i++) { try { await fetch(`http://127.0.0.1:${p}/v1/auth/me`); return { h, url: `http://127.0.0.1:${p}` }; } catch { await sleep(50); } if (h.exitCode !== null) throw new Error('server ended: ' + fs.readFileSync(`${dir}/log`, 'utf8').slice(-800)); }
  throw new Error('no answer');
}
const stop = (s) => new Promise((r) => { s.h.on('exit', r); s.h.kill('SIGTERM'); setTimeout(() => s.h.kill('SIGKILL'), 4000); });
async function base() {
  const dir = D + '/base'; fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir); const c = conf(dir, 'Asia/Tehran', 18199);
  let s = await serve('old', dir, 'Asia/Tehran'); await stop(s);
  let o = spawnSync(bin('old'), ['user', 'create-owner', 'boss', '--config', c, '--setup-link']); if (o.status) throw new Error(o.stderr.toString());
  o = spawnSync(bin('old'), ['user', 'set-password', '--config', c, '--username', 'boss'], { input: PW + '\n' }); if (o.status) throw new Error(o.stderr.toString());
  py(`
import sqlite3,sys,json
c=sqlite3.connect(sys.argv[1]); cols=[r[1] for r in c.execute('pragma table_info(users)')]; row=dict(zip(cols,c.execute("select * from users where username='boss'").fetchone()))
for n,p in {'deals':['crm_opportunity:read'],'acts':['crm_activity:read'],'both':['crm_opportunity:read','crm_activity:read'],'none':['faq_item:read']}.items():
    r=dict(row,id='u-'+n,username=n)
    for k in ('phone','email'):
        if k in r: r[k]=None
    c.execute('insert into users (%s) values (%s)'%(','.join(cols),','.join('?'*len(cols))),[r[k] for k in cols]); c.execute('insert into roles (id,name,perms) values (?,?,?)',('r-'+n,'made-'+n,json.dumps(p))); c.execute('insert into user_roles values (?,?)',('u-'+n,'r-'+n))
c.commit()`, `${dir}/${db(dir)}`);
}
async function look(browser, url, user, now, shot) {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'fa-IR', timezoneId: 'Asia/Tokyo' }); const page = await ctx.newPage(); const bad = [];
  const r = await ctx.request.post(url + '/v1/auth/login', { data: { username: user, password: PW }, headers: { origin: url } }); if (!r.ok()) return { text: 'login ' + r.status() };
  let n = 0, bytes = 0; page.on('response', async (x) => { if (x.url().includes('/v1/')) { n++; try { bytes += (await x.body()).length; } catch {} if (x.status() >= 400) bad.push(x.status() + ' ' + x.url().replace(url, '')); } });
  if (now) await page.clock.setFixedTime(new Date(now));
  const t = Date.now(); await page.goto(url + '/admin/sales/numbers');
  await page.locator('main [data-testid=weekly], main .note, main [role=alert]').first().waitFor({ timeout: 90000 }); const ms = Date.now() - t; await sleep(400);
  const text = await page.locator('main').innerText(); if (shot) await page.screenshot({ path: shot, fullPage: true }); await ctx.close(); return { text, ms, n, bytes, bad: bad.sort() };
}
(async () => {
  const only = process.argv[2]; await base(); const browser = await chromium.launch(); const T = 'Asia/Tehran', L = 'Europe/Lisbon', out = {};
  const cases = [ ['0 deals', 0, '2026-12-31T09:00:00Z', T, ['boss']], ['3 deals', 3, '2026-12-31T09:00:00Z', T, ['boss']], ['3000 deals', 3000, '2026-12-31T09:00:00Z', T, ['boss', 'both', 'deals', 'acts', 'none']],
    ['300, last second of 1405 in Tehran', 300, '2027-03-20T20:29:50Z', T, ['boss']], ['300, first minute of 1406 in Tehran', 300, '2027-03-20T20:30:20Z', T, ['boss']],
    ['300, a month turns (1 Bahman)', 300, '2027-01-20T20:30:20Z', T, ['boss']], ['300, before midnight in Lisbon', 300, '2027-01-15T23:59:40Z', L, ['boss']], ['300, after midnight in Lisbon', 300, '2027-01-16T00:00:20Z', L, ['boss']],
    ['300, UTC day already new, Los Angeles not', 300, '2027-01-16T03:00:00Z', 'America/Los_Angeles', ['boss']], ['300, Saturday begins in Tehran', 300, '2027-01-15T20:30:10Z', T, ['boss']],
    ['300, crm off', 300, '2026-12-31T09:00:00Z', T, ['boss', 'deals'], 'off'], ['300, crm ended', 300, '2026-12-31T09:00:00Z', T, ['boss', 'deals', 'acts'], 'ended'] ];
  for (const [name, n, now, tz, users, how] of cases) { if (only && !name.includes(only)) continue; const at = Math.floor(Date.parse(now) / 1000);
    for (const v of ['old', 'new']) {
      const dir = `${D}/site`; fs.rmSync(dir, { recursive: true, force: true }); fs.cpSync(D + '/base', dir, { recursive: true });
      const f = `${dir}/${db(dir)}`; execFileSync('python3', ['-I', D + '/seed.py', f, String(n), now]); conf(dir, tz, 18199);
      if (how === 'off') py(`import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute("update site_modules set enabled=0 where module='crm'"); c.commit()`, f);
      if (how === 'ended') { fs.writeFileSync(`${dir}/p.toml`, `[[units]]\ncapability = "feature:module:crm"\nunit = "30d"\nrial_per_unit = 700\n`);
        const o = spawnSync(bin(v), ['wallet', 'prices', 'set', '--file', `${dir}/p.toml`, '--config', `${dir}/karb.toml`]); if (o.status) console.log('prices', o.stderr.toString().slice(0, 400));
        const g = spawnSync(bin(v), ['entitlement', 'grant', '--config', `${dir}/karb.toml`, '--feature', 'module:crm', '--until', '2027-06-01T00:00:00Z']); if (g.status) console.log('grant', g.stderr.toString().slice(0, 400));
        console.log(py(`import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute("update site_entitlement set expires_at='2026-12-01T00:00:00.000Z' where feature='module:crm'"); c.commit(); print(c.execute("select * from site_entitlement where feature='module:crm'").fetchall())`, f).trim()); }
      const s = await serve(v, dir, tz, at);
      try { for (const u of users) { const k = `${name} | ${u}`; (out[k] ??= {})[v] = await look(browser, s.url, u, Date.parse(now) + 5000, `${D}/${v}-${name.replace(/\W+/g, '_')}-${u}.png`);
          if (n === 3000 && u === 'boss') { const ms = []; for (let i = 0; i < 5; i++) ms.push((await look(browser, s.url, u, Date.parse(now) + 5000)).ms); out[k][v].again = ms; } } } finally { await stop(s); }
    } }
  await browser.close(); fs.writeFileSync(`${D}/out${only ? '-' + only.replace(/\W+/g, '_') : ''}.json`, JSON.stringify(out, null, 1));
  for (const [k, { old: a, new: b }] of Object.entries(out)) { console.log(`== ${k}: ${a.text === b.text ? 'SAME' : 'DIFFERS'} (${a.text.length} letters) old ${a.ms} ms ${a.n} calls ${a.bytes} bytes ${a.again ?? ''} | new ${b.ms} ms ${b.n} calls ${b.bytes} bytes ${b.again ?? ''}`); if (`${a.bad}` !== `${b.bad}`) console.log('   refused old', `${a.bad}`, '| new', `${b.bad}`);
    if (a.text !== b.text) { const x = a.text.split('\n'), y = b.text.split('\n'); let i = 0; for (const l of x) if (!y.includes(l) && i++ < 14) console.log('   -', l.slice(0, 160)); i = 0; for (const l of y) if (!x.includes(l) && i++ < 14) console.log('   +', l.slice(0, 160)); } }
})().catch((e) => { console.error(e); process.exit(1); });
