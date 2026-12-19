// Per-page pixel check: live site vs the Karbaft preview, at 3 widths, EN and AR.
// Masks: hero video, consent banner, dates. Threshold per page: 0.5% of pixels.
// Usage: bun run pixel-check.ts --config <pixel.json> [--only home,about] [--widths 375,768,1280]
// pixel.json: {"live":"https://…","local":"http://localhost:PORT","threshold":0.5,"pages":[{"name":"home-en","live":"/en","local":"/"}]}
// Needs `sharp` (bun add sharp in this folder) and Google Chrome.
import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { readFileSync } from "node:fs";
import sharp from "sharp";

const args = process.argv.slice(2);
const arg = (k: string) => { const i = args.indexOf(k); return i >= 0 ? args[i + 1] : undefined; };
const cfgPath = arg("--config");
if (!cfgPath) { console.error("usage: --config <pixel.json>"); process.exit(2); }
const cfg = JSON.parse(readFileSync(cfgPath, "utf8"));
const LIVE: string = cfg.live;
const LOCAL: string = cfg.local;
const OUT = (arg("--out") ?? "./pixel-out") + "/";
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const THRESHOLD: number = cfg.threshold ?? 0.5; // percent of pixels
const CHANNEL_TOL = 24; // per-channel difference that counts as "different"

type Page = { name: string; live: string; local: string };
const PAGES: Page[] = cfg.pages;

const only = arg("--only")?.split(",");
const widths = (arg("--widths") ?? "375,768,1280").split(",").map(Number);

const MASK_CSS = `
video, [class*="consent" i], [id*="consent" i], [aria-label*="cookie" i], [role="dialog"], time { visibility: hidden !important; }
*, *::before, *::after { animation: none !important; transition: none !important; scroll-behavior: auto !important; }
`;

mkdirSync(OUT, { recursive: true });
const port = 9333;
const chrome = spawn(CHROME, [
  "--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${process.env.TMPDIR ?? "/tmp"}/pixel-check-profile`,
  "--hide-scrollbars", "--disable-gpu", "--no-first-run", "--force-device-scale-factor=1", "about:blank",
], { stdio: "ignore" });
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

async function wsUrl(): Promise<string> {
  for (let i = 0; i < 50; i++) {
    try { return (await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()).webSocketDebuggerUrl; }
    catch { await sleep(200); }
  }
  throw new Error("chrome did not start");
}

class Cdp {
  ws!: WebSocket; id = 0; pending = new Map<number, (v: any) => void>(); events: ((m: any) => void)[] = [];
  async open(url: string) {
    this.ws = new WebSocket(url);
    await new Promise((r) => (this.ws.onopen = r as any));
    this.ws.onmessage = (e) => {
      const m = JSON.parse(String(e.data));
      if (m.id && this.pending.has(m.id)) { this.pending.get(m.id)!(m); this.pending.delete(m.id); }
      else this.events.forEach((f) => f(m));
    };
  }
  send(method: string, params: any = {}, sessionId?: string): Promise<any> {
    const id = ++this.id;
    return new Promise((res, rej) => {
      this.pending.set(id, (m) => (m.error ? rej(new Error(method + ": " + m.error.message)) : res(m.result)));
      this.ws.send(JSON.stringify({ id, method, params, sessionId }));
    });
  }
}

async function shot(cdp: Cdp, url: string, width: number, file: string): Promise<{ w: number; h: number }> {
  const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
  const s = (m: string, p?: any) => cdp.send(m, p, sessionId);
  await s("Page.enable");
  await s("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: width < 500 });
  await s("Page.addScriptToEvaluateOnNewDocument", { source: `try{localStorage.setItem("dsup_consent","declined")}catch(e){}` });
  await s("Page.navigate", { url });
  await sleep(2500);
  await s("Runtime.evaluate", { expression: `(()=>{const st=document.createElement("style");st.textContent=${JSON.stringify(MASK_CSS)};document.head.appendChild(st)})()` });
  // scroll through so lazy images and reveal-on-scroll sections appear
  await s("Runtime.evaluate", { awaitPromise: true, expression: `(async()=>{const h=()=>document.documentElement.scrollHeight;for(let y=0;y<h();y+=400){window.scrollTo(0,y);await new Promise(r=>setTimeout(r,120))}window.scrollTo(0,0);await new Promise(r=>setTimeout(r,500))})()` });
  const m = await s("Page.getLayoutMetrics");
  const h = Math.min(Math.ceil(m.cssContentSize.height), 16000);
  const r = await s("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width, height: h, scale: 1 } });
  writeFileSync(file, Buffer.from(r.data, "base64"));
  await cdp.send("Target.closeTarget", { targetId });
  return { w: width, h };
}

async function diff(a: string, b: string, out: string) {
  const A = await sharp(a).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const B = await sharp(b).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const w = A.info.width, h = Math.max(A.info.height, B.info.height);
  const diffBuf = Buffer.alloc(w * h * 4);
  let bad = 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      const inA = y < A.info.height, inB = y < B.info.height;
      let different = !(inA && inB);
      if (!different) {
        const dr = Math.abs(A.data[o] - B.data[o]), dg = Math.abs(A.data[o + 1] - B.data[o + 1]), db = Math.abs(A.data[o + 2] - B.data[o + 2]);
        different = Math.max(dr, dg, db) > CHANNEL_TOL;
      }
      if (different) { bad++; diffBuf[o] = 255; diffBuf[o + 3] = 255; }
      else { diffBuf[o] = diffBuf[o + 1] = diffBuf[o + 2] = 235; diffBuf[o + 3] = 255; }
    }
  }
  await sharp(diffBuf, { raw: { width: w, height: h, channels: 4 } }).png().toFile(out);
  return { pct: (bad / (w * h)) * 100, hA: A.info.height, hB: B.info.height };
}

const cdp = new Cdp();
await cdp.open(await wsUrl());
const rows: any[] = [];
for (const p of PAGES) {
  if (only && !only.some((o) => p.name.startsWith(o))) continue;
  for (const w of widths) {
    const base = `${OUT}${p.name}-${w}`;
    try {
      const l = await shot(cdp, LIVE + p.live, w, base + "-live.png");
      const k = await shot(cdp, LOCAL + p.local, w, base + "-local.png");
      const d = await diff(base + "-live.png", base + "-local.png", base + "-diff.png");
      rows.push({ page: p.name, width: w, differ_pct: +d.pct.toFixed(2), live_h: d.hA, local_h: d.hB, pass: d.pct <= THRESHOLD });
      console.log(p.name.padEnd(12), String(w).padStart(5), `${d.pct.toFixed(2).padStart(6)}%`, `live ${d.hA}px / local ${d.hB}px`, d.pct <= THRESHOLD ? "PASS" : "fail");
    } catch (e: any) {
      rows.push({ page: p.name, width: w, error: String(e.message ?? e) });
      console.log(p.name.padEnd(12), String(w).padStart(5), "ERROR", String(e.message ?? e).slice(0, 80));
    }
  }
}
writeFileSync(OUT + "report.json", JSON.stringify(rows, null, 1));
const ok = rows.filter((r) => r.pass).length;
console.log(`\n${ok}/${rows.length} pass at ${THRESHOLD}% (tolerance ${CHANNEL_TOL}/255 per channel)`);
chrome.kill();
process.exit(0);
