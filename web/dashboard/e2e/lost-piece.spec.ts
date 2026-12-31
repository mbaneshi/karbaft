import { expect, test } from './fixtures';

/**
 * A part of the program that is lost on the way says so in the person's language, with a way to load
 * the page again. Three places it can be lost: a page's own files, the frame's, and the first ones.
 */
const LOSSES = [
	['a page’s own file', /\/_app\/immutable\/nodes\/(?![01]\.)\d+\.[^/]*\.js$/],
	['the frame', /\/_app\/immutable\/nodes\/0\.[^/]*\.js$/],
	['the first file', /\/_app\/immutable\/entry\/start\.[^/]*\.js$/]
] as const;
const SAID = {
	fa: ['بخشی از برنامه نرسید', 'تازه کردن صفحه'],
	en: ['A part of the program did not arrive', 'Load again'],
	pt: ['Uma parte do programa não chegou', 'Carregar novamente']
} as const;

for (const [what, files] of LOSSES) {
	for (const [lang, [sentence, button]] of Object.entries(SAID)) {
		test(`${what} lost: ${lang}`, async ({ page, external: _ }, info) => {
			await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
			await page.route(files, (route) => route.abort());
			await page.goto('/admin/guide');
			await expect(page.getByText(sentence)).toBeVisible();
			await expect(page.getByText('Internal Error')).toHaveCount(0);
			const load = page.getByRole('button', { name: button });
			await expect(load).toBeVisible();
			if (process.env.LOST_SHOTS)
				await page.screenshot({ path: `${process.env.LOST_SHOTS}/${lang}-${what.includes('page') ? 'page' : what.includes('frame') ? 'frame' : 'first'}.png` });
			// The button loads the page again, and with it the part that did not arrive.
			await page.unroute(files);
			await load.click();
			await expect(page.getByText(sentence)).toHaveCount(0);
		});
	}
}

// Both lost at once: the words' file and a page's own. One sentence stands, in the reader's language,
// and the line about the words is not shown beside it.
for (const [lang, [sentence, button]] of Object.entries(SAID).filter(([l]) => l !== 'fa')) {
	test(`the words and a page’s file lost: ${lang}`, async ({ page, external: _ }, info) => {
		await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
		// The words' file is the big one of its language: found by a sentence only it holds.
		let words = 0;
		await page.route(/\/_app\/immutable\/chunks\/[^/]*\.js$/, async (route) => {
			const answer = await route.fetch();
			if ((await answer.text()).includes(sentence)) {
				words++;
				return route.abort();
			}
			return route.fulfill({ response: answer });
		});
		await page.route(LOSSES[0][1], (route) => route.abort());
		await page.goto('/admin/guide');
		await expect(page.getByText(sentence)).toBeVisible();
		expect(words).toBeGreaterThan(0);
		await expect(page.locator('#karb-lost-words')).toHaveCount(1);
		await expect(page.locator('#karb-lost-words')).toBeHidden();
		await expect(page.getByRole('alert')).toHaveCount(1);
		await expect(page.getByRole('button', { name: button })).toBeVisible();
		if (process.env.LOST_SHOTS) await page.screenshot({ path: `${process.env.LOST_SHOTS}/${lang}-both-${info.project.name}.png` });
	});
}

// A file that never answers rejects nothing: after twenty seconds the same window stands, and it goes
// by itself if the file arrives after all.
for (const [what, files] of LOSSES) {
	test(`${what} never answers`, async ({ page, external: _ }) => {
		let arrive = () => {};
		const held = new Promise<void>((done) => (arrive = done));
		await page.route(files, async (route) => {
			await held;
			await route.continue();
		});
		await page.clock.install();
		await page.goto('/admin/guide', { waitUntil: 'commit' });
		await page.locator('template#karb-lost-panel').waitFor({ state: 'attached' });
		await page.clock.fastForward(19_000);
		await expect(page.getByText(SAID.fa[0])).toHaveCount(0);
		await page.clock.fastForward(2_000);
		await expect(page.getByText(SAID.fa[0])).toBeVisible();
		// Nothing of the program stands behind the window, so there is no field to have typed in.
		await expect(page.locator('input, textarea, select')).toHaveCount(0);
		// The line brings the file after twenty-five seconds: the window goes by itself, and the
		// document is the same one, never loaded again.
		await page.evaluate(() => Object.assign(window, { sameDocument: true }));
		await page.clock.fastForward(4_000);
		arrive();
		await expect(page.getByText(SAID.fa[0])).toHaveCount(0);
		await expect(page.locator('h1')).toBeVisible();
		await page.clock.fastForward(60_000);
		await expect(page.getByText(SAID.fa[0])).toHaveCount(0);
		expect(await page.evaluate(() => (window as Window & { sameDocument?: boolean }).sameDocument)).toBe(true);
	});
}

test('an address the dashboard does not have says that, not that a part was lost', async ({ page, external: _ }) => {
	await page.goto('/admin/no-such-page');
	await expect(page.getByText('چنین صفحه‌ای در پیشخوان نیست.')).toBeVisible();
	await expect(page.getByText('بخشی از برنامه نرسید')).toHaveCount(0);
});

test('a page that came in time is never covered, and what was typed stays', async ({ page, external: _ }) => {
	await page.clock.install();
	await page.goto('/admin/account');
	const field = page.locator('input').first();
	await field.fill('nimeh');
	await page.clock.fastForward(120_000);
	await expect(page.getByText(SAID.fa[0])).toHaveCount(0);
	await expect(field).toHaveValue('nimeh');
});
