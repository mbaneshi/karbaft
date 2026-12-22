import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for pieces (UI primitives stage 5c, #670): one page
 * placing a site piece twice with different props and images in its slot,
 * a grid repeating its card over the blog's public source (the pack's one
 * published post: adding posts would change the other specs' pages, which
 * list the blog), and a piece
 * whose grid repeats over its own list prop, under the three brands ×
 * light/dark × 360/1280 px. Evidence: right-to-left, no sideways scroll,
 * axe clean, nothing loaded from another host, the same accessibility tree
 * for every brand. No screenshot baselines (as layout.spec.ts).
 *
 * The pieces and the page are made through the API with the
 * admin user serve.mjs makes for every brand's site.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const text = { type: 'string', maxLength: 300 };

const panel = {
	type: 'lib_e2e_panel',
	version: 1,
	label: 'کادر معرفی',
	region: 'page',
	schema: {
		type: 'object',
		additionalProperties: false,
		required: ['title'],
		properties: { title: { ...text, maxLength: 120, 'x-translatable': true }, body: text }
	},
	variants: [
		{
			id: 'card',
			label: 'کارت',
			body: {
				id: 'box',
				type: 'box',
				props: {},
				style: { surface: 'inverse', pad: 'l', radius: 'card', gap: 's' },
				children: [
					{ id: 'title', type: 'heading', props: { text: '{{props.title}}', level: 2 } },
					{ id: 'body', type: 'text', props: { markdown: '{{props.body}}' } },
					{ id: 'media', type: 'slot', props: { name: 'media' } }
				]
			}
		}
	],
	slots: [{ name: 'media', label: 'تصویر', accepts: ['image'], max: 1 }],
	fixtures: [{ title: 'نمونه', body: 'متن نمونه' }]
};

const cards = {
	type: 'lib_e2e_cards',
	version: 1,
	label: 'کارت‌ها',
	region: 'page',
	schema: {
		type: 'object',
		additionalProperties: false,
		required: ['cards'],
		properties: {
			cards: {
				type: 'array',
				maxItems: 8,
				items: { type: 'object', additionalProperties: false, required: ['title'], properties: { title: { ...text, maxLength: 80 } } }
			}
		}
	},
	variants: [
		{
			id: 'grid',
			label: 'شبکه',
			body: {
				id: 'list',
				type: 'grid',
				props: {},
				style: { columns: { base: '1', tablet: '2', desktop: '4' }, gap: 'm' },
				bind: { each: '{{props.cards}}' },
				children: [
					{
						id: 'card',
						type: 'box',
						props: {},
						style: { surface: 'muted', pad: 'm', radius: 'card' },
						children: [{ id: 'title', type: 'heading', props: { text: '{{item.title}}', level: 3 } }]
					}
				]
			}
		}
	],
	fixtures: [{ cards: [{ title: 'یک' }] }]
};

const image = (id: string, sample: string) => ({
	id,
	type: 'image',
	props: { image_src: `/static/samples/${sample}.svg`, image_alt: `نمونهٔ تصویر ${id}` }
});
const placed = (id: string, title: string, body: string, sample: string) => ({
	id,
	type: panel.type,
	version: 1,
	props: { title, body },
	children: [{ id: `${id}-media`, type: 'slot', props: { name: 'media' }, children: [image(`${id}-img`, sample)] }]
});

const sections = [
	[{ id: 'intro', type: 'heading', props: { text: 'قطعه‌های سایت', level: 1 } }],
	[placed('p1', 'خدمات ما', 'یک کادر از یک قطعه، با تصویر خودش.', 'room'), placed('p2', 'نمونه‌کارها', 'همان قطعه، با متن و تصویر دیگر.', 'smile')],
	[
		{
			id: 'posts',
			type: 'grid',
			props: {},
			style: { columns: { base: '1', tablet: '3' }, gap: 'm' },
			bind: { from: 'site.posts', limit: 3 },
			children: [
				{
					id: 'post',
					type: 'box',
					props: {},
					style: { surface: 'muted', pad: 'm', radius: 'card' },
					children: [{ id: 'post-title', type: 'heading', props: { text: '{{item.title}}', level: 3 } }]
				}
			]
		}
	],
	[{ id: 'c1', type: cards.type, version: 1, props: { cards: [{ title: 'نوبت' }, { title: 'پرونده' }, { title: 'پیامک' }, { title: 'پرداخت' }] } }]
].map((blocks) => ({ blocks }));

/** Sets a settings group; on a version conflict retries with the version the server names. */
async function setGroup(request: APIRequestContext, site: string, group: string, value: unknown) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${site}/v1/commands/settings.update`, { data: { group, value, version } });
		if (res.ok()) return;
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error(`${group} version kept changing`);
}

async function ensurePiecesPage(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${site}/pieces`)).status() === 200) return;
	await setGroup(request, site, 'layout', { enabled: true });
	for (const piece of [panel, cards]) {
		const res = await request.post(`${site}/v1/commands/composition.save`, { data: { piece, base_version: 0 } });
		expect(res.ok(), await res.text()).toBe(true);
	}
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'pieces', title: 'قطعه‌ها', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensurePiecesPage(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`pieces and repeats in RTL at 360 and 1280: ${mode}, ${width} px`, async ({ browser }) => {
			const trees: Record<string, string> = {};
			for (const id of BRANDS) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const page = await context.newPage();
				const external: string[] = [];
				await page.route(
					(url) => url.origin !== origin(id),
					(route) => {
						external.push(route.request().url());
						return route.abort();
					}
				);
				await page.goto(`${origin(id)}/pieces`);
				await page.evaluate(() => document.fonts.ready);
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);
				for (const c of ['p1-box', 'p1-img', 'p2-box', 'p2-img', 'posts', 'post-1', 'c1-list', 'c1-card-4'])
					await expect(page.locator(`#${c}`), `${id}: ${c} renders`).toBeVisible();
				await expect(page.locator('[id^="post-title-"]'), `${id}: one card per published post`).toHaveCount(1);
				await expect(page.locator('#p2-title'), `${id}: the second use's own props`).toHaveText('نمونه‌کارها');
				expect(await page.locator('main').innerText(), `${id}: no path left`).not.toContain('{{');
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				trees[id] = await page.locator('body').ariaSnapshot();
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
			for (const id of BRANDS) expect(trees[id], `${id}: accessibility tree`).toBe(trees.karbaft);
		});
