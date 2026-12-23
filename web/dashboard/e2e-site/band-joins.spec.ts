import { expect, test } from '@playwright/test';

/**
 * Coloured bands leave no strip of the page's own surface between them, or
 * between the last one and the footer. One page on the dental pack: a dark
 * opening, a grey band, a dark band at the end. Its own site (port 4315).
 */
const ORIGIN = 'http://127.0.0.1:4315';

const text = (id: string, markdown: string) => ({ id, type: 'text', props: { markdown } });
const lines = 'یک خط متن برای این بخش.\n\n'.repeat(4);
const SECTIONS = [
	{ band: 'brand', blocks: [text('a', `## نوبت امروز\n\n${lines}`)] },
	{ band: 'muted', blocks: [text('b', `## کجا و کی\n\n${lines}`)] },
	{ band: 'brand', blocks: [text('c', `## همین امروز نوبت بگیرید\n\n${lines}`)] }
];

test.beforeAll(async ({ playwright }) => {
	const admin = await playwright.request.newContext();
	const login = await admin.post(`${ORIGIN}/v1/auth/login`, {
		data: { username: 'admin', password: 'e2e-password-123' }
	});
	expect(login.status()).toBe(204);
	const res = await admin.post(`${ORIGIN}/v1/commands/page.create`, {
		data: { data: { slug: 'bands', title: 'نوارها', published: true, doc: { sections: SECTIONS } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
	await admin.dispose();
});

test('bands touch each other and the footer at 360 and 1280', async ({ page }) => {
	for (const width of [360, 1280]) {
		await page.setViewportSize({ width, height: 800 });
		await page.goto(`${ORIGIN}/bands`);
		await page.evaluate(() => document.fonts.ready);
		await expect.soft(page).toHaveScreenshot(`bands-${width}.png`, { fullPage: true });
		const gaps = await page.evaluate(() => {
			const parts = [...document.querySelectorAll('main > section'), document.querySelector('.site-footer')!];
			return parts.slice(1).map((next, i) => Math.round(next.getBoundingClientRect().top - parts[i].getBoundingClientRect().bottom));
		});
		expect.soft(gaps, `${width}`).toEqual([0, 0, 0]);
	}
});
