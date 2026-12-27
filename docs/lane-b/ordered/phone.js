const { chromium } = require('playwright'); const fs = require('fs');
const ports = Object.fromEntries(fs.readFileSync('etc/instances', 'utf8').split('\n').filter(Boolean).map(l => { const [s, , p] = l.split(' '); return [s, p]; }));
(async () => {
  const b = await chromium.launch(), shots = [];
  for (const [site, port] of Object.entries(ports)) {
    const p = await b.newPage({ viewport: { width: 360, height: 740 }, reducedMotion: 'reduce' });
    const local = h => { const u = new URL(h, `http://127.0.0.1:${port}`); return `http://127.0.0.1:${port}${u.pathname}${u.search}`; };
    await p.route('**/*', async r => { if (r.request().url().startsWith('data:')) return r.continue(); let res = await r.fetch({ url: local(r.request().url()), maxRedirects: 0 }); for (let i = 0; i < 3 && res.status() >= 300 && res.status() < 400; i++) res = await r.fetch({ url: local(res.headers().location), maxRedirects: 0 }); await r.fulfill({ response: res }); });
    await p.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await p.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 500) { scrollTo(0, y); await new Promise(r => setTimeout(r, 60)); } scrollTo(0, 0); });
    await p.waitForTimeout(600);
    const m = await p.evaluate(() => {
      const w = document.documentElement.clientWidth;
      const cut = [...document.querySelectorAll('h1,h2,h3,p,a,.brand,address,button')].filter(e => { if (e.closest('.l-rail')) return false; const r = e.getBoundingClientRect(); return r.width && (r.right > w + 1 || r.left < -1 || e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline'); }).map(e => e.tagName + ':' + e.textContent.trim().slice(0, 30));
      return { over: document.documentElement.scrollWidth - w, cut: cut.slice(0, 3), broken: [...document.images].filter(i => !i.naturalWidth).length, nameCut: (() => { const b = document.querySelector('.site-nav .brand') || document.querySelector('.site-nav a'); return b ? [...[b], ...b.querySelectorAll('*')].some(e => e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 2) : null; })(), header: Math.round(document.querySelector('.site-nav').getBoundingClientRect().height) };
    });
    console.log(site, 'overflow', m.over, 'header', m.header, 'brokenImages', m.broken, 'nameCut', m.nameCut, m.cut.join(' | '));
    if (!site.endsWith('short')) shots.push([site, (await p.screenshot({ type: 'jpeg', quality: 80 })).toString('base64')]);
    await p.close();
  }
  for (const kind of ['main', 'long']) {
    const s = shots.filter(x => x[0].endsWith(kind));
    const p = await b.newPage({ viewport: { width: 5 * 368 + 8, height: 780 } });
    await p.setContent('<style>body{margin:0;padding:8px;background:#444;color:#fff;font:14px sans-serif;display:flex;gap:8px}img{width:360px;display:block}</style>' + s.map(([n, d]) => `<div>${n}<img src="data:image/jpeg;base64,${d}"></div>`).join(''));
    await p.screenshot({ path: `phone-${kind}.jpg`, type: 'jpeg', quality: 80, fullPage: true }); await p.close();
  }
  await b.close();
})();
