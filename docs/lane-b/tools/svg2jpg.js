const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); for (const f of process.argv.slice(2)) {
  const s = fs.readFileSync(f, 'utf8'); const [, w, h] = s.match(/width="(\d+)" height="(\d+)"/);
  const p = await b.newPage({ viewport: { width: +w, height: +h } }); await p.setContent('<style>body{margin:0}svg{display:block}</style>' + s);
  await p.screenshot({ path: f.replace(/svg$/, 'jpg'), type: 'jpeg', quality: 82 }); await p.close(); fs.unlinkSync(f); } await b.close(); })();
