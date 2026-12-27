const { chromium } = require('playwright');
(async () => {
  const e = process.env;
  const browser = await chromium.launch();
  async function signedIn(base, pw, lang) {
    const ctx = await browser.newContext({ viewport: { width: 1200, height: 800 } });
    if (lang) await ctx.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
    const r = await ctx.request.post(base + '/v1/auth/login', { data: { username: 'owner', password: pw }, headers: { origin: base } });
    if (!r.ok()) throw new Error('login ' + r.status());
    return ctx.newPage();
  }
  const a = await signedIn(e.A, e.APW);
  for (const t of ['article', 'place', 'stock', 'sale', 'purchase', 'goods_return']) {
    await a.goto(`${e.A}/admin/e/${t}`);
    await a.locator('table thead th').first().waitFor({ timeout: 15000 });
    const head = (await a.locator('table thead th').allInnerTexts()).map((s) => s.trim()).filter(Boolean);
    const menu = await a.locator(`nav a[href$="/e/${t}"]`).count();
    console.log(`R9     ${t}: menu=${menu > 0} columns=${head.join(' | ')}`);
    await a.screenshot({ path: `${e.OUT}/list-${t}.png` });
  }
  await a.goto(`${e.A}/admin/e/stock`);
  await a.locator('table tbody tr').first().waitFor();
  console.log('R9     first stock rows:', (await a.locator('table tbody tr').allInnerTexts()).slice(-2).map((s) => s.replace(/\s+/g, ' ').trim()).join(' || '));
  await a.goto(`${e.A}/admin/e/place`);
  await a.locator('table thead th').first().waitFor();
  await a.getByRole('button', { name: /جدید|افزودن|تازه/ }).or(a.getByRole('link', { name: /جدید|افزودن|تازه/ })).first().click();
  await a.getByLabel('نام').first().fill('ویترین نمونه');
  await a.getByRole('button', { name: /ذخیره|ساختن|ثبت/ }).first().click();
  await a.waitForTimeout(1500);
  const saved = await a.request.get(`${e.A}/v1/entities/place?q=${encodeURIComponent('ویترین')}`);
  console.log('R9     saved through the form:', (await saved.json()).items.length === 1);
  // the stock form, with its two references picked from a list
  await a.goto(`${e.A}/admin/e/stock`);
  await a.getByRole('button', { name: /موجودی تازه/ }).or(a.getByRole('link', { name: /موجودی تازه/ })).first().click();
  await a.waitForTimeout(1500);
  await a.screenshot({ path: `${e.OUT}/form-stock.png` });
  const n = async () => (await (await a.request.get(`${e.A}/v1/entities/stock?limit=100`)).json()).items.length;
  const before = await n();
  for (const [label, name] of [['کالا', 'پیچ نمونه'], ['جا', 'انبار نمونه']]) {
    const box = a.getByRole('combobox', { name: label, exact: false }).first();
    await box.click();
    await box.pressSequentially(name.slice(0, 3));
    await a.waitForTimeout(1200);
    if (!(await a.getByRole('option', { name }).count())) {
      await a.screenshot({ path: `${e.OUT}/pick-fail.png` });
      console.log('R9     options offered:', JSON.stringify(await a.getByRole('option').allInnerTexts()));
    }
    await a.getByRole('option', { name }).first().click();
  }
  await a.getByRole('spinbutton', { name: 'تعداد' }).or(a.getByLabel('تعداد', { exact: true })).first().fill('2');
  await a.getByRole('button', { name: /ذخیره|ساختن|ثبت/ }).first().click();
  await a.waitForTimeout(1500);
  console.log('R9     stock saved through the form, references picked by name:', (await n()) === before + 1);
  await a.goto(`${e.A}/admin/e/article`);
  await a.getByRole('button', { name: /تازه/ }).or(a.getByRole('link', { name: /تازه/ })).first().click();
  await a.waitForTimeout(1500);
  const money = (await a.locator('body').innerText()).split('\n').map((x) => x.trim()).filter((x) => /قیمت|تومان|ریال/.test(x));
  console.log('R5     price on the form:', JSON.stringify(money));
  await a.screenshot({ path: `${e.OUT}/form-article.png` });
  const b = await signedIn(e.Bb, e.BPW, 'en');
  await b.goto(`${e.Bb}/admin/e/article`);
  await b.locator('h1').first().waitFor();
  await b.waitForTimeout(1500);
  const h = (await b.locator('h1').first().innerText()).trim();
  console.log(`R10    English dashboard: page heading = ${h}; html lang = ${await b.locator('html').getAttribute('lang')}`);
  const headings = [];
  for (const t of ['article', 'place', 'stock', 'sale', 'purchase', 'goods_return']) {
    await b.goto(`${e.Bb}/admin/e/${t}`);
    await b.locator('table, h1').first().waitFor();
    await b.waitForTimeout(800);
    headings.push((await b.locator('h1').first().innerText()).trim());
  }
  console.log('R10    English dashboard headings:', headings.join(' | '));
  await b.goto(`${e.Bb}/admin/e/article`);
  await b.getByRole('button', { name: /New/i }).or(b.getByRole('link', { name: /New/i })).first().click();
  await b.waitForTimeout(1500);
  console.log('R10    English form labels:', JSON.stringify(await b.locator('form label').allInnerTexts()));
  await b.screenshot({ path: `${e.OUT}/b-article.png` });
  await browser.close();
})().catch((x) => { console.log('browser failed:', x.message.slice(0, 600)); process.exit(1); });
