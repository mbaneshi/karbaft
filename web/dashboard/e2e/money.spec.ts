import { expect, open, test } from './fixtures';

// A site that counts in euro: the rial-only screens leave the menu, and one
// opened by address says why in plain words. Text checks only, no picture, so
// no baseline is needed (ADR 0609).
test('a euro site has no wallet in its menu, and the wallet address says it counts in rial', async ({ page, external }) => {
	void external;
	await page.route('**/v1/site/info', (route) =>
		route.fulfill({ json: { site_name: 'کافه نمونه', currency: 'EUR', operator_name: 'ارائه‌دهندهٔ سرویس', bale_bot: false } })
	);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('link', { name: 'خانه' })).toBeVisible();
	await expect(nav.getByRole('link', { name: 'کیف پول' })).toHaveCount(0);
	await expect(page.getByRole('status').filter({ hasText: 'این بخش با ریال حساب می‌کند' })).toBeVisible();
});
