import AxeBuilder from '@axe-core/playwright';
import { expect, MODES, open, SIZES, test } from './fixtures';

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`frame ${size.name} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await open(page, '/wallet', mode);
			await expect(page.getByText('نسخه')).toBeVisible();
			await expect(page).toHaveScreenshot(`frame-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

test('the side menu becomes a drawer under 768 px, and closes with Escape', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await open(page, '/wallet', 'light');
	const opener = page.getByRole('button', { name: 'باز کردن منو' });
	await expect(opener).toBeVisible();
	await expect(page.getByRole('navigation', { name: 'منوی اصلی' })).toBeHidden();
	await opener.click();
	const drawer = page.getByRole('dialog');
	await expect(drawer.getByRole('link', { name: 'نوشته‌ها' })).toBeVisible();
	await expect(page).toHaveScreenshot('drawer-360-light.png');
	await page.keyboard.press('Escape');
	await expect(drawer).toBeHidden();
	await expect(opener).toBeFocused();
});

test('desktop shows the side menu, marks the current page and has breadcrumbs', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	await expect(page.getByRole('button', { name: 'باز کردن منو' })).toBeHidden();
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('link', { name: 'کیف پول' })).toHaveAttribute('aria-current', 'page');
	const crumbs = page.getByRole('navigation', { name: 'مسیر صفحه' });
	await expect(crumbs.getByRole('link', { name: 'کافه نمونه' })).toHaveAttribute('href', '/admin/');
});

test('the colour mode toggle is stored and survives a reload', async ({ page, external }) => {
	void external;
	await page.goto('/admin/wallet');
	await page.waitForSelector('#main');
	await page.evaluate(() => localStorage.removeItem('ground.dashboard.mode'));
	await page.reload();
	await page.waitForSelector('#main');
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'light');
	await page.getByRole('button', { name: 'حالت تیره' }).click();
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'dark');
	expect(await page.evaluate(() => localStorage.getItem('ground.dashboard.mode'))).toBe('dark');
	await page.reload();
	await page.waitForSelector('#main');
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'dark');
});

test('the account menu opens with the keyboard and signs out', async ({ page, external }) => {
	void external;
	await open(page, '/wallet', 'light');
	await page.getByRole('button', { name: /حساب کاربری/ }).focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('menuitem', { name: 'تنظیمات حساب' })).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await expect(page.getByRole('menuitem', { name: 'خروج' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/admin\/login$/);
});

for (const mode of MODES) {
	test(`axe: frame ${mode}`, async ({ page, external }) => {
		void external;
		await open(page, '/wallet', mode);
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});
}
