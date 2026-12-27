// usage: node shots.js <outdir> <site-dir>...
const { chromium } = require('playwright');
const { execFileSync, spawn } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const karb = '/home/user/karbaft-lb/target/debug/karb';
const [out, ...sites] = process.argv.slice(2);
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
    for (const w of [360, 1280]) {
      const page = await browser.newPage({ viewport: { width: w, height: w === 360 ? 740 : 800 }, reducedMotion: 'reduce' });
      await page.goto(url, { waitUntil: 'networkidle' });
      // wake lazy pictures, then measure sideways overflow
      await page.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 500) { scrollTo(0, y); await new Promise(r => setTimeout(r, 30)); } scrollTo(0, 0); });
      await page.waitForLoadState('networkidle');
      const m = await page.evaluate(() => ({ over: document.documentElement.scrollWidth - innerWidth, h: document.body.scrollHeight,
        broken: [...document.images].filter(i => !i.complete || !i.naturalWidth).map(i => i.getAttribute('src')) }));
      await page.screenshot({ path: path.join(out, `${name}-${w}.jpg`), type: 'jpeg', quality: 72, fullPage: true });
      console.log(name, w, 'height', m.h, 'overflow', m.over, m.broken.length ? 'broken ' + m.broken : '');
      await page.close();
    }
    srv.kill();
    fs.rmSync(dir, { recursive: true, force: true });
  }
  await browser.close();
})();
