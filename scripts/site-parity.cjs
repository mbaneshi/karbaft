#!/usr/bin/env node
// Site parity: compare two renderings of the same page (the original or the
// frozen preview, and a native build) and report what differs. Part of the
// native rebuild kit (#422).
//
//   NODE_PATH=web/dashboard/node_modules node scripts/site-parity.cjs \
//     <reference-base-url> <candidate-base-url> <out-dir> [path ...]
//
// For each path (default `/`) and each of two widths (1000 and 390 px) it
// reports scroll height, visible text length, broken images and console
// errors, and saves a screenshot of both sides.
//
// What "native parity" means here (#422): the same content, structure and
// brand colours in KarBaft's own look, not identical pixels. So the pass
// rule is CONTENT COVERAGE: at least 95 % of the reference's text lines must
// appear in the candidate (missing lines are listed), no new broken images,
// status 200. Height and text length are reported but only fail the run with
// STRICT=1 (3 % and 5 %), for comparing a build with its own frozen copy.
let chromium;
try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require('@playwright/test')); }
const fs = require('fs');
const path = require('path');

const [ref, cand, out, ...paths] = process.argv.slice(2);
if (!ref || !cand || !out) {
  console.error('usage: site-parity.cjs <reference-url> <candidate-url> <out-dir> [path ...]');
  process.exit(2);
}
const WIDTHS = [1000, 390];
const TOL = { height: 0.03, text: 0.05, coverage: 0.95 };
const STRICT = process.env.STRICT === '1';

async function measure(page, url) {
  const errors = [];
  page.removeAllListeners('console');
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 120)));
  const res = await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 20000 }).catch((e) => ({ failed: String(e).slice(0, 80) }));
  if (res && res.failed) return { failed: res.failed };
  await page.waitForTimeout(1500);
  const m = await page.evaluate(() => ({
    lines: [...new Set((document.body.innerText || '').split('\n').map((l) => l.replace(/\s+/g, ' ').trim()).filter((l) => l.length >= 8))],
    height: document.documentElement.scrollHeight,
    text: (document.body.innerText || '').replace(/\s+/g, ' ').trim().length,
    broken: [...document.images].filter((i) => i.complete && i.naturalWidth === 0).length,
    images: document.images.length,
  }));
  return { ...m, status: res ? res.status() : 0, errors: errors.length };
}

(async () => {
  fs.mkdirSync(out, { recursive: true });
  // The bundled browser if installed, else the machine's own Chrome.
  const browser = await chromium.launch().catch(() => chromium.launch({ channel: 'chrome' }));
  let bad = 0;
  const rows = [];
  for (const p of paths.length ? paths : ['/']) {
    for (const w of WIDTHS) {
      const ctx = await browser.newContext({ viewport: { width: w, height: 800 }, reducedMotion: 'reduce', colorScheme: 'light' });
      const page = await ctx.newPage();
      const name = (p === '/' ? 'home' : p.replace(/[^a-z0-9]+/gi, '-').replace(/^-|-$/g, '')) + '-' + w;
      const a = await measure(page, ref.replace(/\/$/, '') + p);
      await page.screenshot({ path: path.join(out, name + '-ref.jpg'), fullPage: true, type: 'jpeg', quality: 60 }).catch(() => {});
      const b = await measure(page, cand.replace(/\/$/, '') + p);
      await page.screenshot({ path: path.join(out, name + '-cand.jpg'), fullPage: true, type: 'jpeg', quality: 60 }).catch(() => {});
      await ctx.close();
      let verdict = 'ok';
      if (a.failed || b.failed) verdict = 'LOAD FAILED ' + (a.failed || b.failed);
      else {
        const dh = Math.abs(b.height - a.height) / Math.max(a.height, 1);
        const dt = Math.abs(b.text - a.text) / Math.max(a.text, 1);
        const notes = [];
        const have = new Set(b.lines);
        // A line counts as present when the candidate has it or contains it.
        const joined = b.lines.join('\n');
        // The same words can be one line in one page and two in another (a
        // footer note and its credit): compare with all whitespace removed too.
        const flat = joined.replace(/\s+/g, '');
        const missing = a.lines.filter((l) => !have.has(l) && !joined.includes(l) && !flat.includes(l.replace(/\s+/g, '')));
        const coverage = a.lines.length ? 1 - missing.length / a.lines.length : 1;
        b.missing = missing;
        if (coverage < TOL.coverage) notes.push(`coverage ${(coverage * 100).toFixed(0)} % (${missing.length} of ${a.lines.length} lines missing)`);
        if (STRICT && dh > TOL.height) notes.push(`height ${a.height}->${b.height}`);
        if (STRICT && dt > TOL.text) notes.push(`text ${a.text}->${b.text}`);
        if (b.broken > a.broken) notes.push(`broken images ${a.broken}->${b.broken}`);
        if (b.status !== 200) notes.push(`status ${b.status}`);
        if (notes.length) verdict = 'DIFF ' + notes.join(', ');
      }
      if (verdict !== 'ok') bad++;
      rows.push({ path: p, width: w, ref: a, cand: b, verdict });
      console.log(`${verdict === 'ok' ? 'ok  ' : 'FAIL'} ${p} @${w}: ${verdict}`);
      if (b.missing && b.missing.length && w === WIDTHS[0]) b.missing.slice(0, 8).forEach((l) => console.log(`       missing: ${l.slice(0, 90)}`));
    }
  }
  fs.writeFileSync(path.join(out, 'parity.json'), JSON.stringify(rows, null, 2));
  await browser.close();
  process.exit(bad ? 1 : 0);
})();
