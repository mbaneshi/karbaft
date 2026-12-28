// Opens every dashboard route once on a throwaway local site with made-up
// data, and writes what the browser loaded and what axe-core found. How to
// run it is in ../10-base-line.md. No address outside this computer is asked.
//   KARB_BIN=<karb> node docs/operations/ui-count/10-base-line/measure.mjs <out.json> [pictures-dir]
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';

const DASH = resolve('web/dashboard');
const need = createRequire(join(DASH, 'package.json'));
const { chromium } = need('@playwright/test');
const AxeBuilder = need('@axe-core/playwright').default;
const [out, pictures] = process.argv.slice(2);
const bin = process.env.KARB_BIN;
if (!bin || !out) throw new Error('usage: KARB_BIN=<karb> node measure.mjs <out.json> [pictures-dir]');
if (pictures) mkdirSync(pictures, { recursive: true });

const PORT = 4392;
const ORIGIN = `http://127.0.0.1:${PORT}`;
const dir = mkdtempSync(join(tmpdir(), 'karb-base-line-'));
const config = join(dir, 'site.toml');
mkdirSync(join(dir, 'data'));
execFileSync('openssl', ['genpkey', '-algorithm', 'ed25519', '-outform', 'DER', '-out', join(dir, 'host.key')]);
// A control room, so /control and /fleet open. Its one host is a closed local port.
writeFileSync(
	config,
	`data_dir = "${join(dir, 'data')}"\nbind = "127.0.0.1:${PORT}"\nbase_url = "${ORIGIN}/"\n[control_room]\nsigning_key_file = "${join(dir, 'host.key')}"\n[[control_room.hosts]]\nid = "sample-host"\nbase_url = "http://127.0.0.1:9/"\n`
);
writeFileSync(join(dir, 'vars'), 'business_name=کسب‌وکار نمونه\ncity=شیراز\n');
const karb = (args, input) => {
	const r = spawnSync(bin, args, { encoding: 'utf8', input });
	if (r.status !== 0) throw new Error(`karb ${args.slice(0, 2).join(' ')}: ${r.stderr}`);
	return r.stdout.trim();
};
karb(['migrate', '--config', config]);
for (const pack of ['dental', 'mobile-shop']) karb(['pack', 'apply', '--config', config, '--pack', join('packs', pack), '--vars', join(dir, 'vars'), '--demo']);
const username = 'sample';
const password = `p-${process.pid}-${process.hrtime.bigint().toString(36)}`;
karb(['user', 'add', '--config', config, '--username', username], `${password}\n`);
const setupToken = karb(['user', 'create-owner', 'sample-owner', '--config', config, '--setup-link']).split('\n').pop();

const server = spawn(bin, ['serve', '--config', config], { stdio: ['ignore', 'ignore', 'ignore'] });
let browser;
const MODULES = ['crm', 'charges', 'studio', 'content', 'channels', 'work', 'mcp', 'seo', 'redirects', 'aliases', 'licenses', 'journeys'];
const notMade = [];

async function seed(api) {
	const send = async (what, path, data) => {
		const r = await api.post(`${ORIGIN}${path}`, { data });
		if (!r.ok()) {
			notMade.push(`${what}: ${r.status()} ${(await r.text()).slice(0, 300)}`);
			return {};
		}
		return r.json().catch(() => ({}));
	};
	const make = async (type, data) => (await send(type, `/v1/entities/${type}`, { data })).id;
	const run = (name, data) => send(name, `/v1/commands/${name}`, data);
	const list = async (type) => (await (await api.get(`${ORIGIN}/v1/entities/${type}?limit=50`)).json()).items ?? [];
	const day = (n) => new Date(Date.now() + n * 86_400_000).toLocaleDateString('en-CA', { timeZone: 'Asia/Tehran' });
	const id = {};
	for (const module of MODULES) await run('modules.set_enabled', { module, enabled: true });

	id.building = await make('charges_building', { title: 'ساختمان نمونه', note: '' });
	id.unit = await make('charges_unit', { label: '1', building: id.building, area: 80, active: true });
	const tenant = await make('charges_tenant', { name: 'مستأجر ساختگی', unit: id.unit });
	const lease = await make('charges_lease', { unit: id.unit, tenant, from: day(-40), rent_rial: 85_000_000, deposit_rial: 0, pay_day: 1 });
	await run('charges.expense.add', { building: id.building, category: 'cleaning', title: 'نظافت نمونه', amount_rial: 3_000_000, spent_on: day(0), request_id: 'base-line-1' });
	const month = new Intl.DateTimeFormat('en-u-ca-persian', { timeZone: 'Asia/Tehran', year: 'numeric', month: '2-digit' }).formatToParts(new Date());
	const part = (t) => month.find((p) => p.type === t).value;
	await run('charges.charge.add', { lease, month: `${part('year')}-${part('month')}`, amount_rial: 1_000_000, title: 'شارژ نمونه', request_id: 'base-line-2' });

	id.delivery = await make('shop_delivery_method', { name: 'پیک نمونه', price_rial: 500_000, position: 1, active: true });
	await make('shop_settings', { key: 'site', on_delivery: true, card: false });
	const product = (await list('shop_product'))[0]?.id;
	id.product = product;
	id.category = (await list('shop_category'))[0]?.id;
	id.request = (await list('shop_request'))[0]?.id;

	const business = await make('crm_business', { name: 'کسب‌وکار ساختگی', city: 'شیراز', source: 'manual' });
	await make('crm_contact', { business, name: 'مخاطب ساختگی', role: 'مدیر' });
	const opportunity = await make('crm_opportunity', { business, title: 'فرصت نمونه', stage: 'qualified', next_action: 'تماس', next_follow_up: new Date().toISOString() });
	await run('crm.log_activity', { data: { opportunity, kind: 'note', occurred_at: new Date().toISOString(), summary: 'یادداشت نمونه' } });
	await make('work_task', { title: 'کار نمونه', due: day(0), kind: 'call' });
	id.lead = (await list('lead'))[0]?.id;

	const post = (await list('post'))[0]?.id;
	await run('content.plan.add', { post_id: post, channel: 'bale', day: day(0) });

	const tip = await api.get(`${ORIGIN}/v1/studio/templates/tip/starter?story=false`);
	id.studio = await make('studio_composition', { title: 'اسلاید نمونه', document: (await tip.json()).document });

	// One booking, on the next working day of a doctor.
	const rule = (await list('availability_rule')).find((r) => r.data.provider);
	const service = (await list('provider_service')).find((p) => p.data.provider === rule?.data.provider)?.data.service;
	const next = [1, 2, 3, 4, 5, 6, 7].find((n) => new Date(`${day(n)}T12:00:00Z`).toLocaleDateString('en-US', { weekday: 'short', timeZone: 'UTC' }).toLowerCase() === rule?.data.weekday);
	if (rule) await run('appointment.book', { service, provider: rule.data.provider, start: `${day(next)}T${rule.data.start.slice(0, 5)}:00+03:30`, name: 'مراجع ساختگی', mobile: '09120000000', idempotency_key: 'base-line-3' });
	if (!(await list('booking')).length) notMade.push('booking: none');
	return id;
}

/** One made-up order, sent through the shop's own public form. */
async function order(id, api) {
	const row = (await (await api.get(`${ORIGIN}/v1/entities/shop_product?limit=50`)).json()).items.find((p) => p.data.published && p.data.in_stock && p.data.price_rial > 0);
	const context = await browser.newContext({ javaScriptEnabled: false, locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
	const page = await context.newPage();
	page.setDefaultTimeout(8_000);
	try {
		await page.goto(`${ORIGIN}/products/${row.data.slug}`);
		await page.locator('main .shop-buy button[type="submit"]').first().click();
		await page.waitForURL((u) => u.pathname.startsWith('/checkout/'));
		await page.locator('main input[name="name"]').fill('خریدار ساختگی');
		await page.locator('main input[name="mobile"]').fill('09120000000');
		await page.locator('main select[name="province"]').selectOption('فارس');
		await page.locator('main input[name="city"]').fill('شیراز');
		await page.locator('main textarea[name="address"]').fill('خیابان نمونه، پلاک ۱');
		const ways = page.locator('main input[name="delivery"][type="radio"]');
		if (await ways.count()) await ways.first().check();
		const pay = page.locator('main input[name="payment_method"][type="radio"]');
		if (await pay.count()) await pay.first().check();
		const agree = page.locator('main input[name="agree"]');
		if (await agree.count()) await agree.check();
		await page.locator('main .shop-checkout button[type="submit"]').click();
		await page.waitForURL((u) => u.pathname.startsWith('/orders/'));
	} catch (e) {
		notMade.push(`shop_order: ${page.url()} ${String(e).split('\n')[0]}`);
	}
	await context.close();
	id.order = (await (await api.get(`${ORIGIN}/v1/entities/shop_order?limit=5`)).json()).items?.[0]?.id;
}

const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(join(d, e.name)) : [join(d, e.name)]));
const ROUTES = walk(join(DASH, 'src/routes'))
	.filter((f) => /\/\+page\.(svelte|ts)$/.test(f))
	.map((f) => '/' + relative(join(DASH, 'src/routes'), f).replace(/\/?\+page\.\w+$/, ''));
const routes = [...new Set(ROUTES)].sort();

const address = (route, id) => {
	const fill = {
		'/charges/unit/[id]': id.unit,
		'/shop/categories/[id]': id.category,
		'/shop/delivery/[id]': id.delivery,
		'/shop/orders/[id]': id.order,
		'/shop/products/[id]': id.product,
		'/shop/requests/[id]': id.request,
		'/studio/[id]': id.studio,
		'/guide/[id]': 'website',
		'/dev-kit/catalog/[id]': id.entry
	};
	if (route === '/daftar/t/[table]') return '/daftar/t/leads_lead';
	if (route === '/e/[type]') return '/e/lead';
	if (route === '/e/[type]/[id]') return id.lead && `/e/lead/${id.lead}`;
	if (route === '/settings/[group]') return '/settings/theme';
	if (route === '/setup') return `/setup?token=${encodeURIComponent(setupToken)}`;
	return route in fill ? fill[route] && route.replace('[id]', fill[route]) : route;
};

const sizes = new Map();
const size = (path) => {
	if (!sizes.has(path)) {
		const file = join(DASH, 'build', path);
		const raw = readFileSync(file);
		// The .gz the build itself made is what a browser is sent.
		sizes.set(path, { raw: raw.length, gzip: existsSync(`${file}.gz`) ? readFileSync(`${file}.gz`).length : gzipSync(raw, { level: 9 }).length });
	}
	return sizes.get(path);
};

/** No request for 700 ms, or `most` ms at the most (a live screen keeps asking). */
async function quiet(page, most = 12_000) {
	let open = 0;
	let last = Date.now();
	const start = () => (open++, (last = Date.now()));
	const end = () => (open--, (last = Date.now()));
	page.on('request', start);
	page.on('requestfinished', end);
	page.on('requestfailed', end);
	return async () => {
		const from = Date.now();
		while (Date.now() - from < most && (open > 0 || Date.now() - last < 700)) await page.waitForTimeout(50);
	};
}

const VIEWS = [
	{ name: '1280-light', viewport: { width: 1280, height: 860 }, mode: 'light' },
	{ name: '360-dark', viewport: { width: 360, height: 780 }, mode: 'dark' }
];

async function look(route, path, view, state) {
	const signedOut = ['/login', '/setup'].includes(route);
	const context = await browser.newContext({
		viewport: view.viewport,
		colorScheme: view.mode,
		reducedMotion: 'reduce',
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran',
		serviceWorkers: 'block',
		storageState: signedOut ? undefined : state
	});
	await context.addInitScript((m) => localStorage.setItem('karb.dashboard.mode', m), view.mode);
	const refused = [];
	await context.route((u) => u.origin !== ORIGIN && u.protocol.startsWith('http'), (r) => (refused.push(r.request().url()), r.abort()));
	const page = await context.newPage();
	const loaded = new Set();
	const failed = [];
	page.on('response', (r) => {
		const u = new URL(r.url());
		if (u.pathname.startsWith('/admin/') && /\.(js|css)$/.test(u.pathname) && r.ok()) loaded.add(u.pathname.slice('/admin/'.length));
		if (u.pathname.startsWith('/v1/') && r.status() >= 400) failed.push(`${r.status()} ${u.pathname}`);
	});
	const settled = await quiet(page);
	await page.goto(`${ORIGIN}/admin${path}`, { waitUntil: 'load' });
	await settled();
	await page.evaluate(() => document.fonts.ready.then(() => {}));
	const seen = await page.evaluate(() => {
		const main = document.querySelector('main') ?? document.body;
		return {
			at: location.pathname,
			title: main.querySelector('h1')?.textContent?.trim() ?? '',
			text: main.innerText.trim().length,
			wider: document.documentElement.scrollWidth - document.documentElement.clientWidth,
			waiting: [...main.querySelectorAll('.skeleton, [aria-busy="true"]')].filter((e) => e.checkVisibility()).length,
			empty: [...main.querySelectorAll('.empty')].filter((e) => e.checkVisibility()).length,
			panels: [...main.querySelectorAll('.error-panel')].filter((e) => e.checkVisibility()).map((e) => e.innerText.replace(/\s+/g, ' ').slice(0, 120))
		};
	});
	if (pictures) await page.screenshot({ path: join(pictures, `${route.replace(/[^\w]+/g, '_')}-${view.name}.png`) });
	const checked = await new AxeBuilder({ page }).analyze();
	const axe = checked.violations.map((v) => ({ rule: v.id, impact: v.impact, elements: v.nodes.length, first: v.nodes[0].target.join(' ') }));
	await context.close();
	return { ...seen, files: [...loaded].sort(), failed: [...new Set(failed)], refused, axe, unsure: checked.incomplete.map((v) => `${v.id}:${v.nodes.length}`) };
}

try {
	browser = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {});
	for (let i = 0; ; i++) {
		if (await fetch(`${ORIGIN}/admin/`).then((r) => r.ok, () => false)) break;
		if (i > 100) throw new Error('the site did not start');
		await new Promise((r) => setTimeout(r, 200));
	}
	const owner = await browser.newContext();
	const login = await owner.request.post(`${ORIGIN}/v1/auth/login`, { data: { username, password } });
	if (!login.ok()) throw new Error(`sign-in: ${login.status()}`);
	const id = await seed(owner.request);
	await order(id, owner.request);
	// A few page views, so the visit report has numbers.
	// The site leaves robots out of its count, and the test browser's own name says it is one.
	const visitor = await browser.newContext({ locale: 'fa-IR', userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36' });
	const visit = await visitor.newPage();
	for (const p of ['/', '/products', '/blog', '/']) await visit.goto(ORIGIN + p, { waitUntil: 'networkidle' });
	await visitor.close();
	const state = await owner.storageState();
	const shelf = await owner.newPage();
	await shelf.goto(`${ORIGIN}/admin/dev-kit/catalog`);
	const entry = shelf.locator('main a[href*="/dev-kit/catalog/"]').first();
	id.entry = await entry.getAttribute('href', { timeout: 10_000 }).then((h) => decodeURIComponent(h.split('/').pop()), () => undefined);

	// A control: axe must find a fault put there on purpose, or a zero means nothing.
	await shelf.evaluate(() => document.querySelector('main').insertAdjacentHTML('beforeend', '<img src="/admin/favicon.svg"><button></button>'));
	const control = (await new AxeBuilder({ page: shelf }).analyze()).violations.map((v) => v.id).sort();
	if (!control.includes('image-alt') || !control.includes('button-name')) throw new Error(`axe missed the control: ${control}`);
	await shelf.close();

	const result = {};
	const todo = routes.flatMap((route) => VIEWS.map((view) => ({ route, view })));
	const worker = async () => {
		for (let job; (job = todo.shift()); ) {
			const { route, view } = job;
			const path = address(route, id);
			result[route] ??= { path: path?.replace(/token=.*/, 'token=…'), views: {} };
			result[route].views[view.name] = path ? await look(route, path, view, state).catch((e) => ({ problem: String(e).split('\n')[0] })) : { problem: 'no sample record' };
		}
	};
	await Promise.all([worker(), worker(), worker(), worker()]);

	for (const r of Object.values(result)) {
		const files = r.views[VIEWS[0].name].files ?? [];
		for (const kind of ['js', 'css']) {
			const own = files.filter((f) => f.endsWith(`.${kind}`));
			r[kind] = { files: own.length, raw: own.reduce((n, f) => n + size(f).raw, 0), gzip: own.reduce((n, f) => n + size(f).gzip, 0) };
		}
	}
	const all = Object.values(result).map((r) => r.views[VIEWS[0].name].files ?? []).filter((f) => f.length);
	const framed = Object.entries(result).filter(([r]) => !['/login', '/setup'].includes(r)).map(([, r]) => r.views[VIEWS[0].name].files ?? []).filter((f) => f.length);
	const common = (sets) => {
		const files = sets[0].filter((f) => sets.every((s) => s.includes(f)));
		return Object.fromEntries(['js', 'css'].map((k) => [k, files.filter((f) => f.endsWith(`.${k}`)).reduce((t, f) => ({ files: t.files + 1, raw: t.raw + size(f).raw, gzip: t.gzip + size(f).gzip }), { files: 0, raw: 0, gzip: 0 })]));
	};
	// File names change with every build; the sums are what is compared.
	for (const r of Object.values(result)) for (const v of Object.values(r.views)) delete v.files;
	writeFileSync(out, JSON.stringify({ chromium: browser.version(), notMade, shared: { everyRoute: common(all), signedIn: common(framed) }, routes: Object.fromEntries(routes.map((r) => [r, result[r]])) }, null, '\t') + '\n');
	console.log(`${routes.length} routes; sample data not made: ${notMade.length ? `\n${notMade.join('\n')}` : 'none'}`);
} finally {
	await browser?.close();
	server.kill('SIGTERM');
	rmSync(dir, { recursive: true, force: true });
}
