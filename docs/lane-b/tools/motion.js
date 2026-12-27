// usage: node shots.js <outdir> <site-dir>...
const { chromium } = require('playwright');
const { execFileSync, spawn } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const karb = '/home/user/karbaft-lb/target/debug/karb';
const [out, ...sites] = process.argv.slice(2);
const MOVES = {
  cafe: ['.l-steps', [0.8, 0.3]], guesthouse: ['.drawing', [0.8, 0.25]], gym: ['.l-box[data-radius="card"]', [0.93, 0.45]],
  translator: ['#work .l-grid', [0.9, 0.3]], plants: ['rail:.l-rail', [0, -600]] };
(async () => {
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch();
  let port = 18200;
  for (const site of sites) {
    const name = path.basename(site).replace('showcase-', '');
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'lb-'));
    const cfg = path.join(dir, 'site.toml');
    fs.writeFileSync(cfg, `data_dir = "${dir}/data"\nbind = "127.0.0.1:${++port}"\nbase_url = "http://127.0.0.1:${port}/"\n`);
    const args = ['pack', 'apply', '--config', cfg, '--pack', site];
    if (fs.existsSync(path.join(site, 'demo.json'))) args.push('--demo');
    try { execFileSync(karb, args, { stdio: 'pipe' }); }
    catch (e) { console.log(name, 'APPLY FAILED', String(e.stderr).slice(-600)); continue; }
    const srv = spawn(karb, ['serve', '--config', cfg], { stdio: 'ignore' });
    const url = `http://127.0.0.1:${port}/`;
    for (let i = 0; i < 100; i++) { try { if ((await fetch(url)).ok) break; } catch {} await new Promise(r => setTimeout(r, 200)); }
    const [sel, froms] = MOVES[name];
    const page = await browser.newPage({ viewport: { width: 960, height: 640 }, reducedMotion: 'no-preference' });
    await page.goto(url, { waitUntil: 'networkidle' });
    const frames = [];
    for (const from of froms) {
      if (sel.startsWith('rail:')) await page.evaluate(([q, x]) => { const r = document.querySelector(q); r.scrollIntoView({ block: 'center' }); r.scrollBy({ left: x, behavior: 'instant' }); }, [sel.slice(5), from]);
      else await page.evaluate(([q, f]) => { const r = document.querySelector(q).getBoundingClientRect(); scrollTo({ top: r.top + scrollY - innerHeight * f, behavior: 'instant' }); }, [sel, from]);
      await page.waitForTimeout(900);
      frames.push((await page.screenshot({ type: 'jpeg', quality: 80 })).toString('base64'));
    }
    await page.setViewportSize({ width: 1936, height: 640 });
    await page.setContent(`<style>body{margin:0;display:flex;gap:16px;background:#e33}img{width:960px}</style>` + frames.map(f => `<img src="data:image/jpeg;base64,${f}">`).join(''));
    await page.screenshot({ path: path.join(out, `${name}-motion.jpg`), type: 'jpeg', quality: 72 });
    console.log(name, 'motion ok');
    await page.close();
    srv.kill();
    fs.rmSync(dir, { recursive: true, force: true });
  }
  await browser.close();
})();
