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

test('an address the dashboard does not have says that, not that a part was lost', async ({ page, external: _ }) => {
	await page.goto('/admin/no-such-page');
	await expect(page.getByText('چنین صفحه‌ای در پیشخوان نیست.')).toBeVisible();
	await expect(page.getByText('بخشی از برنامه نرسید')).toHaveCount(0);
});
