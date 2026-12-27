// usage: node sheet.js <outfile> <picture>...  (columns side by side, first 2600px of each 1280 page)
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const [out, ...pics] = process.argv.slice(2);
(async () => {
  const cols = Math.min(pics.length, 5);
  const cell = p => `<figure><figcaption>${path.basename(p).replace(/-1280\.jpg$/, '')}</figcaption><div><img src="data:image/jpeg;base64,${fs.readFileSync(p).toString('base64')}"></div></figure>`;
  const b = await chromium.launch();
  const page = await b.newPage({ viewport: { width: cols * 420 + 16, height: 600 } });
  await page.setContent(`<style>body{margin:0;padding:8px;background:#444;font:16px sans-serif;display:grid;grid-template-columns:repeat(${cols},412px);gap:8px}figure{margin:0}figcaption{color:#fff;padding:4px}div{height:1100px;overflow:hidden;background:#fff}img{width:412px;display:block}</style>${pics.map(cell).join('')}`);
  await page.screenshot({ path: out, type: 'jpeg', quality: 80, fullPage: true });
  await b.close();
})();
