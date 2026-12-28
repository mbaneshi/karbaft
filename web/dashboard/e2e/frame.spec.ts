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
	// The section holding the current page is open; the others start closed.
	await expect(drawer.getByRole('link', { name: 'کیف پول' })).toBeVisible();
	await expect(drawer.getByRole('link', { name: 'وبلاگ' })).toBeHidden();
	await drawer.getByRole('button', { name: 'نوشته‌ها و صفحه‌ها' }).click();
	await expect(drawer.getByRole('link', { name: 'وبلاگ' })).toBeVisible();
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

test('menu sections open and close by keyboard, remember their state, and the current one opens', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/wallet', 'light');
	await page.evaluate(() => localStorage.removeItem('karb.dashboard.nav'));
	await page.reload();
	await page.waitForSelector('#main');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	const money = nav.getByRole('button', { name: 'درآمد و هزینه' });
	const content = nav.getByRole('button', { name: 'نوشته‌ها و صفحه‌ها' });
	await expect(money).toHaveAttribute('aria-expanded', 'true');
	await expect(content).toHaveAttribute('aria-expanded', 'false');
	await expect(nav.getByRole('link', { name: 'وبلاگ' })).toBeHidden();
	await content.focus();
	await page.keyboard.press('Enter');
	await expect(content).toHaveAttribute('aria-expanded', 'true');
	await expect(nav.getByRole('link', { name: 'وبلاگ' })).toBeVisible();
	await money.focus();
	await page.keyboard.press('Space');
	await expect(money).toHaveAttribute('aria-expanded', 'false');
	// Stored: content stays open after a reload; the current page's section opens again.
	await page.reload();
	await page.waitForSelector('#main');
	await expect(content).toHaveAttribute('aria-expanded', 'true');
	await expect(money).toHaveAttribute('aria-expanded', 'true');
	expect(await page.evaluate(() => JSON.parse(localStorage.getItem('karb.dashboard.nav') ?? '{}'))).toMatchObject({ content: true, money: true });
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
	await expect(page.getByRole('dialog').getByRole('button', { name: 'درآمد و هزینه' })).toBeVisible();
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

for (const [lang, name] of [
	['fa', 'کلینیک تخصصی دندان‌پزشکی و زیبایی لبخند شهر'],
	['pt', 'Clínica Dentária e de Estética do Sorriso de Lisboa']
] as const)
	test(`a long business name ends in "…" in the top bar on a phone, and stays whole for everyone (${lang})`, async ({ page, external }) => {
		void external;
		await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
		await page.route('**/v1/site/info', (route) => route.fulfill({ json: { site_name: name, currency: 'IRR' } }));
		await page.setViewportSize({ width: 360, height: 780 });
		await open(page, '/wallet', 'light');
		const bar = page.locator('header.topbar');
		const brand = bar.getByRole('link', { name, exact: true });
		await expect(brand).toBeVisible();
		await bar.screenshot({ path: `test-results/brand-${lang}.png` });
		// The browser draws "…" only on a block that clips its own text, never on a flex box.
		const text = await brand.evaluate((el) => {
			const own = [el, ...el.querySelectorAll('*')].find((e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent?.trim()))!;
			const css = getComputedStyle(own);
			return { display: css.display, overflow: css.textOverflow, clipped: own.scrollWidth > own.clientWidth };
		});
		expect(text).toEqual({ display: 'block', overflow: 'ellipsis', clipped: true });
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360);
		// Hover says it whole; so does the page itself, for a finger.
		await expect(brand).toHaveAttribute('title', name);
		await expect(page.locator('.content').getByText(name, { exact: true })).toBeInViewport({ ratio: 1 });
	});
