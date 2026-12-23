import { expect, MODES, open, SIZES, test } from './fixtures';

/** Pressing a button of the toggle group must not move or widen any button (#377). */
for (const size of SIZES) {
	test(`toggle group ${size.width}: a press moves nothing`, async ({ page, external }) => {
		void external;
		await page.setViewportSize(size);
		await open(page, '/dev-kit/catalog/toggle-group', MODES[0]);
		// The fixture with nothing pressed.
		const buttons = page.locator('[data-fixture=none]').getByRole('button');
		const rects = () => buttons.evaluateAll((all) => all.map((b) => [b.offsetLeft, b.offsetTop, b.offsetWidth, b.offsetHeight]));
		await expect(buttons.first()).toBeVisible();
		await page.evaluate(() => document.fonts.ready);
		const before = await rects();
		await buttons.nth(1).click();
		await expect(buttons.nth(1)).toHaveAttribute('aria-pressed', 'true');
		expect(await rects()).toEqual(before);
		await buttons.nth(1).click();
		await expect(buttons.nth(1)).toHaveAttribute('aria-pressed', 'false');
		expect(await rects()).toEqual(before);
	});
}
