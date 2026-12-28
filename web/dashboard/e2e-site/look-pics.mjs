// Before-and-after pictures of one look, on invented data (the shipped dental pack: a sample clinic).
// usage (from web/dashboard): KARB_BIN=<path to karb built from this branch> node e2e-site/look-pics.mjs <feature> <port> <outdir>
// feature: shadow | connector | badge | textfill | mode | footer. See look-pics.README.md.
import { chromium, request } from '@playwright/test';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
const [feature, port, out] = process.argv.slice(2);
const DASH = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const O = `http://127.0.0.1:${port}`;
mkdirSync(out, { recursive: true });
const srv = spawn('node', ['e2e-site/serve-proof.mjs', 'dental', port], { cwd: DASH, env: process.env, stdio: 'ignore' });
const wait = async () => { for (let i = 0; i < 60; i++) { try { const r = await fetch(O + '/healthz'); if (r.ok) return; } catch {} await new Promise((r) => setTimeout(r, 500)); } throw new Error('no start'); };
await wait();
const api = await request.newContext();
const lg = await api.post(O + '/v1/auth/login', { data: { username: 'admin', password: 'e2e-password-123' } });
if (lg.status() !== 204) throw new Error('login ' + lg.status());
const mkpage = async (slug, sections) => {
	const r = await api.post(O + '/v1/entities/page', { data: { data: { slug, title: slug, published: true, doc: { sections } } } });
	if (!r.ok()) throw new Error(slug + ' ' + r.status() + ' ' + (await r.text()).slice(0, 300));
};
const setGroup = async (group, patch, replace = false) => {
	const cur = await (await api.get(`${O}/v1/settings/${group}`)).json();
	const value = replace ? patch : { ...cur.value, ...patch };
	const r = await api.post(`${O}/v1/commands/settings.update`, { data: { group, value, version: cur.version } });
	if (!r.ok()) throw new Error(group + ' ' + r.status() + ' ' + (await r.text()).slice(0, 400));
};
const h = (id, text, level = 2, style) => ({ id, type: 'heading', props: { text, level }, ...(style ? { style } : {}) });
const p = (id, text) => ({ id, type: 'text', props: { markdown: text } });
const box = (id, style, children) => ({ id, type: 'box', props: {}, style, children });
const grid = (id, style, children) => ({ id, type: 'grid', props: {}, style, children });
const stack = (id, style, children) => ({ id, type: 'stack', props: {}, style, children });
const card = (id, title, style = {}, extra = []) => box(id, { pad: 'm', radius: 'card', surface: 'muted', ...style }, [...extra, h(`${id}-h`, title, 3), p(`${id}-p`, 'متن نمونهٔ این کارت؛ فقط برای دیدن شکل آن.')]);
const T = ['معاینه', 'تصویربرداری', 'درمان'];

const shots = [];
async function snap(name, slug, { hover, mode = 'light' } = {}) {
	for (const [dev, w] of [['phone', 390], ['desktop', 1280]]) {
		const ctx = await browser.newContext({ viewport: { width: w, height: 900 }, colorScheme: mode, reducedMotion: 'reduce', locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
		const pg = await ctx.newPage();
		await pg.route((u) => u.origin !== O, (r) => r.abort());
		await pg.goto(O + slug);
		await pg.evaluate(() => document.fonts.ready);
		if (hover) { await pg.locator(hover).first().hover(); await pg.waitForTimeout(400); }
		const file = `${out}/${name}-${dev}.png`;
		await pg.screenshot({ path: file, fullPage: !hover });
		shots.push(file);
		await ctx.close();
	}
}
const browser = await chromium.launch();
try {
	if (feature === 'shadow') {
		const s = (shadow, more = {}) => ({ ...(shadow ? { shadow } : {}), pad: 'm', radius: 'card', ...more });
		const mk = (on) => [{ blocks: [h('t', 'کادرها', 1), grid('g', { columns: { base: '1', tablet: '3' }, gap: 'm' }, [
			card('soft', 'نرم', s(on && 'soft')), card('deep', 'عمیق (روی موس: بزرگ‌تر می‌شود)', s(on && 'deep', on ? { hover: 'grow' } : {})), card('hard', 'سخت', s(on && 'hard')),
			card('under', 'زیرخط (روی موس)', s(on && 'soft', on ? { hover: 'underline' } : {})), card('bar', 'نوار (روی موس)', s(on && 'soft', on ? { hover: 'bar' } : {}))])] }];
		await mkpage('p-before', mk(false)); await mkpage('p-after', mk(true));
		await snap('before', '/p-before'); await snap('after', '/p-after'); await snap('after-hover-deep', '/p-after', { hover: '#deep' });
	} else if (feature === 'connector') {
		const steps = (id, n) => [...Array(n)].map((_, i) => box(`${id}${i}`, { pad: 'm', radius: 'card', surface: 'muted' }, [h(`${id}${i}h`, `گام ${i + 1}`, 3), p(`${id}${i}p`, T[i % 3] + ': مدارک را می‌گیریم و راه پیش رو را می‌گوییم.')]));
		const mk = (on) => [{ blocks: [h('t', 'مراحل درمان', 1), stack('case', { direction: 'column', gap: 'm', ...(on ? { connector: 'line' } : {}) }, steps('c', 4)), grid('ans', { columns: { base: '1', tablet: '3' }, gap: 'l', ...(on ? { connector: 'line' } : {}) }, steps('a', 3))] }];
		await mkpage('p-before', mk(false)); await mkpage('p-after', mk(true));
		await snap('before', '/p-before'); await snap('after', '/p-after');
	} else if (feature === 'badge') {
		const bd = (id, text, variant, fill, style = {}) => ({ id, type: 'badge', variant, props: { text, fill }, style });
		const num = (on, i) => on ? bd(`n${i}`, ['۱', '۲', '۳'][i], 'number', 'full') : h(`n${i}`, ['۱', '۲', '۳'][i], 3);
		const mk = (on) => [{ blocks: [h('t', 'سه گام تا لبخند', 1), grid('g', { columns: { base: '1', tablet: '3' }, gap: 'm' }, [0, 1, 2].map((i) => card(`s${i}`, T[i], {}, [num(on, i)]))),
			on ? bd('free', 'مشاورهٔ اول رایگان', 'sticker', 'full') : p('free', 'مشاورهٔ اول رایگان'), on ? bd('new', 'جدید', 'default', 'outline') : p('new', 'جدید')] }];
		await mkpage('p-before', mk(false)); await mkpage('p-after', mk(true));
		await snap('before', '/p-before'); await snap('after', '/p-after');
	} else if (feature === 'textfill') {
		const theme = await (await api.get(O + '/v1/settings/theme')).json();
		await setGroup('theme', { palette: { tones: { 'tone-1': '#E8A33D', 'tone-2': '#C8553D', 'tone-3': '#2E8B8B', 'tone-4': '#16235A', 'tone-5': '#7A3E8D', 'tone-6': '#3C7A3C' }, blends: { 'blend-1': { from: 'tone-4', to: 'tone-5' } } } });
		const mk = (on) => [{ blocks: [h('big', 'لبخند شما، کار ما', 1, { size: 'display', ...(on ? { text_fill: 'blend-1' } : {}) }), p('x', 'تیتر بالا با رنگ‌های آمیزهٔ سایت پر می‌شود.')] },
			...(on ? [{ blocks: [{ id: 'pal', type: 'palettes', props: { title: 'رنگ‌بندی', choices: [{ name: 'گرم', primary: 'tone-1', accent: 'tone-2' }, { name: 'دریایی', primary: 'tone-3', accent: 'tone-4' }, { name: 'بنفش', primary: 'tone-5', accent: 'tone-6' }] } }] }] : [])];
		await mkpage('p-before', mk(false)); await mkpage('p-after', mk(true));
		await snap('before', '/p-before'); await snap('after', '/p-after');
	} else if (feature === 'mode') {
		await mkpage('p-mode', [{ blocks: [h('t', 'کلینیک نمونه', 1), grid('g', { columns: { base: '1', tablet: '3' }, gap: 'm' }, T.map((x, i) => card(`m${i}`, x)))] }]);
		await snap('before-auto', '/p-mode'); await setGroup('theme', { mode: 'dark' }); await snap('after-pinned-dark', '/p-mode');
		await setGroup('theme', { mode: 'light' }); await snap('after-pinned-light-on-dark-browser', '/p-mode', { mode: 'dark' });
	} else if (feature === 'footer') {
		await snap('before', '/');
		const site = await (await api.get(O + '/v1/settings/site')).json();
		await setGroup('footer', { groups: true, address: 'شیراز، خیابان نمونه، ساختمان پزشکان، طبقهٔ سوم', phone: '071 3200 0000', hours: [{ days: 'شنبه تا چهارشنبه', hours: '۹ تا ۱۳ و ۱۶ تا ۲۰' }, { days: 'پنجشنبه', hours: '۹ تا ۱۳' }],
			link_groups: [{ title: 'بیماران', links: [{ label: 'نوبت‌دهی', href: '/nobat' }, { label: 'مراقبت پس از درمان', href: '/care' }] }, { title: 'خدمات', links: [{ label: 'ایمپلنت', href: '/implant' }, { label: 'ارتودنسی', href: '/ortho' }] }],
			social: [{ network: 'instagram', href: 'https://instagram.com/sample' }] });
		await snap('after', '/');
	}
	console.log('OK', feature, shots.length, 'pictures in', out);
} catch (e) { console.log('FAILED', feature, String(e).slice(0, 500)); }
await browser.close(); srv.kill('SIGTERM');
