import AxeBuilder from '@axe-core/playwright';
import { expect, MODES, open, test } from './fixtures';

/**
 * The owner's first-password page (#201): opened from the one-time setup
 * link. Screenshotted at 360 and 1280 (light), axe clean in both modes; the
 * token leaves the address bar, is posted once, and the owner learns the
 * username to sign in with.
 */
const LINK = '/setup?token=tok-123';

for (const width of [360, 1280]) {
	test(`setup ${width} light`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width, height: 780 });
		await open(page, LINK, 'light');
		await page.waitForSelector('form');
		await expect(page).toHaveScreenshot(`setup-${width}-light.png`, { fullPage: true });
	});
}

for (const mode of MODES) {
	test(`setup is axe clean (${mode})`, async ({ page, external }) => {
		void external;
		await open(page, LINK, mode);
		await page.waitForSelector('form');
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('the token leaves the address bar and is posted once', async ({ page, external }) => {
	void external;
	const broke: string[] = [];
	page.on('pageerror', (e) => broke.push(e.message));
	const posted: unknown[] = [];
	await page.route('**/v1/auth/setup', (route) => {
		posted.push(route.request().postDataJSON());
		return route.fulfill({ json: { username: 'owner' } });
	});
	await open(page, LINK, 'light');
	await expect(page).toHaveURL(/\/admin\/setup$/);
	await page.getByLabel('رمز عبور تازه').fill('first-pass-1');
	await page.getByLabel('تکرار رمز عبور').fill('first-pass-1');
	await page.getByRole('button', { name: 'ذخیره و ورود' }).click();
	await expect(page.getByRole('heading', { name: 'رمز عبور ذخیره شد' })).toBeVisible();
	await expect(page.getByText('owner')).toBeVisible();
	expect(posted).toEqual([{ token: 'tok-123', password: 'first-pass-1' }]);
	expect(broke).toEqual([]);
});

test('mismatched passwords are caught before posting', async ({ page, external }) => {
	void external;
	let posts = 0;
	await page.route('**/v1/auth/setup', (route) => {
		posts++;
		return route.fulfill({ json: { username: 'owner' } });
	});
	await open(page, LINK, 'light');
	await page.getByLabel('رمز عبور تازه').fill('first-pass-1');
	await page.getByLabel('تکرار رمز عبور').fill('first-pass-2');
	await page.getByRole('button', { name: 'ذخیره و ورود' }).click();
	await expect(page.getByRole('alert')).toHaveText('دو رمز عبور یکی نیستند.');
	expect(posts).toBe(0);
});

test('an expired link says so', async ({ page, external }) => {
	void external;
	await page.route('**/v1/auth/setup', (route) =>
		route.fulfill({ status: 410, contentType: 'application/problem+json', json: { code: 'auth.link_expired', title: 'gone' } })
	);
	await open(page, LINK, 'light');
	await page.getByLabel('رمز عبور تازه').fill('first-pass-1');
	await page.getByLabel('تکرار رمز عبور').fill('first-pass-1');
	await page.getByRole('button', { name: 'ذخیره و ورود' }).click();
	await expect(page.getByRole('alert')).toContainText('مهلت این پیوند تمام شده است');
});

test('without a token the page says the link is incomplete', async ({ page, external }) => {
	void external;
	await open(page, '/setup', 'light');
	await expect(page.getByRole('alert')).toContainText('این پیوند کامل نیست');
	await expect(page.locator('form')).toHaveCount(0);
});
