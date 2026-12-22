import { expect, open, test } from './fixtures';

/**
 * The switch of UI primitives stage 6b-2 reaches the app. Under the project
 * `chromium` a screen is drawn by its route's own markup; under
 * `chromium-tree` the same screen is drawn from its screen document, and
 * the gallery draws a composable entry through the tree. The other specs of
 * the tree project compare pictures; this one says who drew them.
 */
const OVERVIEW = {
	range: { from: '2026-12-07', to: '2026-12-08' },
	totals: { visitors: 210, views: 512, avg_seconds: 75, bounce_rate: 0.4 },
	trend: [
		{ day: '2026-12-07', visitors: 100, views: 250 },
		{ day: '2026-12-08', visitors: 110, views: 262 }
	],
	previous: null
};

test('the switch decides who draws the Bazdid overview', async ({ page, external, tree }) => {
	void external;
	await page.route('**/v1/bazdid/**', (route) => route.fulfill({ json: OVERVIEW }));
	await open(page, '/bazdid', 'light');
	await expect(page.getByRole('article', { name: 'بازدیدکنندگان', exact: true })).toBeVisible();
	await expect(page.locator('.view-grid')).toHaveCount(tree ? 1 : 0);
	await expect(page.locator('[data-testid="totals"]')).toHaveCount(tree ? 0 : 1);
	expect(await page.evaluate(() => localStorage.getItem('karb.screens.tree'))).toBe(tree ? '1' : null);
});

test('the switch decides how the gallery draws a composable entry', async ({ page, external, tree }) => {
	void external;
	await open(page, '/dev-kit/catalog/stat-card', 'light');
	await expect(page.locator('[data-fixture]').first()).toBeVisible();
	await expect(page.locator('section.fixture')).toHaveCount(3);
	await expect(page.locator('section.fixture[data-view="tree"]')).toHaveCount(tree ? 3 : 0);
	// the address still wins over the switch, both ways
	await open(page, '/dev-kit/catalog/stat-card?view=tree', 'light');
	await expect(page.locator('section.fixture[data-view="tree"]')).toHaveCount(3);
	await open(page, '/dev-kit/catalog/stat-card?view=plain', 'light');
	await expect(page.locator('section.fixture')).toHaveCount(3);
	await expect(page.locator('section.fixture[data-view]')).toHaveCount(0);
});
