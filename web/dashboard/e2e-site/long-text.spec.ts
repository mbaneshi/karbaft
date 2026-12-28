import { expect, test } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Long text on a phone: at 360 px the page never scrolls sideways. A long
 * word (an address, a list of names) breaks onto the next line, a wide table
 * and a block of code scroll in their own frame, and a table that fits stays
 * as wide as its own words. `/whats-new` is checked too: the release notes
 * are full of long names.
 */
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${(brands as Record<string, { port: number }>)[id].port}`;

const LONG = 'leads,appointments,shop,licenses,journeys,redirects,seo,aliases';
const MARKDOWN = [
	`نشانی: https://example.com/${'a'.repeat(140)}`,
	`این بخش‌ها: \`${LONG}\``,
	'| راه | پرداخت اول | پرداخت دوره‌ای | چطور ساخته می‌شود | نوبت |\n|---|---|---|---|---|\n| سایت‌ساز (اشتراکی) | ندارد | ماهی یا سالی | خودتان، با قالب | با برنامه‌نویسی سفارشی |',
	`\`\`\`\n${'let x = 1; '.repeat(30)}\n\`\`\``,
	'| روز | ساعت |\n|---|---|\n| شنبه | ۹ |'
].join('\n\n');

for (const id of BRANDS)
	test(`long words and wide tables keep to a 360 px page: ${id}`, async ({ browser, request }) => {
		const login = await request.post(`${origin(id)}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
		expect(login.status()).toBe(204);
		// `/whats-new` is served only where the control room is on.
		const fleet = await request.post(`${origin(id)}/v1/commands/modules.set_enabled`, { data: { module: 'fleet', enabled: true } });
		expect(fleet.ok(), await fleet.text()).toBe(true);
		if ((await request.get(`${origin(id)}/long-text`)).status() !== 200) {
			const doc = { sections: [{ blocks: [{ id: 'long', type: 'text', props: { markdown: MARKDOWN } }] }] };
			const made = await request.post(`${origin(id)}/v1/entities/page`, { data: { data: { slug: 'long-text', title: 'متن بلند', published: true, doc } } });
			expect(made.ok(), await made.text()).toBe(true);
		}
		const context = await browser.newContext({ viewport: { width: 360, height: 800 }, locale: 'fa-IR' });
		const page = await context.newPage();
		await page.route((url) => url.origin !== origin(id), (route) => route.abort());
		for (const path of ['/long-text', '/whats-new']) {
			expect((await page.goto(`${origin(id)}${path}`))?.status()).toBe(200);
			await page.evaluate(() => document.fonts.ready);
			expect(await page.evaluate(() => document.documentElement.scrollWidth), `${path}: sideways`).toBeLessThanOrEqual(360);
		}
		await page.goto(`${origin(id)}/long-text`);
		const [wide, small, code] = await page.evaluate(() =>
			[...document.querySelectorAll('#long table, #long pre')]
				.sort((a, b) => ['TABLE', 'PRE'].indexOf(a.tagName) - ['TABLE', 'PRE'].indexOf(b.tagName))
				.map((e) => ({ box: e.clientWidth, content: e.scrollWidth }))
		);
		expect(wide.content, 'the wide table scrolls in its frame').toBeGreaterThan(wide.box);
		expect(code.content, 'the code scrolls in its frame').toBeGreaterThan(code.box);
		expect(small.box, 'a small table is not stretched').toBeLessThan(200);
		await context.close();
	});
