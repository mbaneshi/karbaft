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
	// Flat: the current section's screens, and one row for each other section.
	await expect(drawer.getByRole('link', { name: 'کیف پول' })).toBeVisible();
	await expect(drawer.getByRole('link', { name: 'وبلاگ' })).toHaveCount(0);
	await expect(drawer.getByRole('link', { name: 'نوشته‌ها و صفحه‌ها' })).toBeVisible();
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
	// Home, the site overview, sits first and on its own.
	await expect(nav.getByRole('link').first()).toHaveAccessibleName('خانه');
	await expect(nav.getByRole('link', { name: 'خانه' })).toHaveAttribute('href', '/admin/');
	const crumbs = page.getByRole('navigation', { name: 'مسیر صفحه' });
	await expect(crumbs.getByRole('link', { name: 'کافه نمونه' })).toHaveAttribute('href', '/admin/');
});

test('each menu entry describes itself in one line on hover and keyboard focus (#177)', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	const wallet = nav.getByRole('link', { name: 'کیف پول' });
	await expect(wallet).toHaveAccessibleDescription('اعتبار پیش‌پرداخت سرویس‌ها.');
	await wallet.hover();
	await expect(page.locator('.kit-tooltip')).toHaveText('اعتبار پیش‌پرداخت سرویس‌ها.');
	await expect(page).toHaveScreenshot('menu-tip-1280-light.png');
	await page.mouse.move(640, 600);
	await expect(page.locator('.kit-tooltip')).toBeHidden();
	await nav.getByRole('link', { name: 'خانه' }).focus();
	await expect(page.locator('.kit-tooltip')).toHaveText('نمای کلی امروز کارتان.');
});

test('the menu is flat: one press on a section goes to its first screen and shows the rest', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('button')).toHaveCount(0);
	await expect(nav.getByRole('list', { name: 'درآمد و هزینه' }).getByRole('link', { name: 'کیف پول' })).toBeVisible();
	await nav.getByRole('link', { name: 'نوشته‌ها و صفحه‌ها' }).focus();
	await page.keyboard.press('Enter');
	await expect(nav.getByRole('list', { name: 'نوشته‌ها و صفحه‌ها' }).getByRole('link', { name: 'وبلاگ' })).toBeVisible();
	await expect(nav.getByRole('link', { name: 'کیف پول' })).toHaveCount(0);
	await expect(nav.getByRole('link', { name: 'درآمد و هزینه' })).toBeVisible();
});

test('the search field of the top bar and Ctrl+K both reach any screen', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	await page.getByRole('button', { name: 'رفتن به صفحه' }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.keyboard.press('Escape');
	await page.keyboard.press('Control+k');
	await page.getByRole('dialog').getByRole('combobox').fill('وبلاگ');
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/admin\/e\/post/);
});

test('the desktop menu folds into an icon rail by keyboard, with tooltips, and stays folded', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	await page.evaluate(() => localStorage.removeItem('karb.dashboard.rail'));
	await page.reload();
	await page.waitForSelector('#main');
	const fold = page.getByRole('button', { name: 'جمع کردن منو' });
	await fold.focus();
	await page.keyboard.press('Enter');
	const unfold = page.getByRole('button', { name: 'گسترش منو' });
	await expect(unfold).toHaveAttribute('aria-expanded', 'false');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	// Every entry is reachable as an icon, named for screen readers, with a tooltip on focus.
	await expect(nav.getByRole('link', { name: 'وبلاگ' })).toBeVisible();
	await unfold.focus();
	await page.keyboard.press('Tab');
	await expect(nav.getByRole('link', { name: 'خانه' })).toBeFocused();
	await expect(page.locator('.kit-tooltip')).toHaveText('خانه');
	await expect(page).toHaveScreenshot('rail-1280-light.png');
	await page.reload();
	await page.waitForSelector('#main');
	await expect(unfold).toBeVisible();
	// The phone drawer is unchanged: sections with names.
	await page.setViewportSize({ width: 360, height: 780 });
	await page.getByRole('button', { name: 'باز کردن منو' }).click();
	await expect(page.getByRole('dialog').getByRole('list', { name: 'درآمد و هزینه' })).toBeVisible();
	await page.keyboard.press('Escape');
	await page.setViewportSize({ width: 1280, height: 860 });
	await unfold.click();
	await expect(page.getByRole('button', { name: 'جمع کردن منو' })).toBeVisible();
	expect(await page.evaluate(() => localStorage.getItem('karb.dashboard.rail'))).toBe('0');
});

test('the colour mode toggle is stored and survives a reload', async ({ page, external }) => {
	void external;
	await page.goto('/admin/wallet');
	await page.waitForSelector('#main');
	await page.evaluate(() => localStorage.removeItem('karb.dashboard.mode'));
	await page.reload();
	await page.waitForSelector('#main');
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'light');
	await page.getByRole('button', { name: 'حالت تیره' }).click();
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'dark');
	expect(await page.evaluate(() => localStorage.getItem('karb.dashboard.mode'))).toBe('dark');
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

test('Ctrl+K right after Escape opens the search again, while the last one is still leaving', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	await page.keyboard.press('Control+k');
	const box = page.getByRole('dialog').getByRole('combobox');
	await expect(box).toBeFocused();
	await page.keyboard.press('Escape');
	await page.keyboard.press('Control+k');
	await expect(page.locator('[role=dialog][data-state=open]')).toBeVisible();
	await expect(box).toBeFocused({ timeout: 3000 });
	await box.fill('وبلاگ');
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/admin\/e\/post/);
});
