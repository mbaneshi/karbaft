import AxeBuilder from '@axe-core/playwright';
import { expect, MODES, open, SIZES, test } from './fixtures';

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`gallery ${size.name} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await open(page, '/dev-kit', mode);
			await expect(page.getByRole('heading', { name: 'کیت داشبورد' })).toBeVisible();
			await expect(page).toHaveScreenshot(`gallery-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`axe: gallery ${mode}`, async ({ page, external }) => {
		void external;
		await open(page, '/dev-kit', mode);
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});

	test(`axe: gallery overlays ${mode}`, async ({ page, external }) => {
		void external;
		await open(page, '/dev-kit', mode);
		await page.getByRole('button', { name: 'تاریخ' }).click();
		await expect(page.getByRole('grid')).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		await page.keyboard.press('Escape');
		await page.getByRole('button', { name: 'باز کردن گفتگو' }).click();
		await expect(page.getByRole('dialog')).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('every control is at least 44 px tall at 360 px', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await open(page, '/dev-kit', 'light');
	const small = await page.evaluate(() =>
		[...document.querySelectorAll('#main :is(button, a, input:not([type=checkbox]), [role=switch], [role=tab], [role=combobox])')]
			.filter((el) => (el as HTMLElement).offsetParent !== null)
			.filter((el) => !el.closest('p')) // inline links in running text are exempt (WCAG 2.5.8)
			.map((el) => ({ el: el.outerHTML.slice(0, 80), h: el.getBoundingClientRect().height }))
			.filter((x) => x.h < 44)
	);
	expect(small).toEqual([]);
});

test('Jalali date picker: Persian month and digits, RTL arrows, picks a day', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit', 'light');
	const trigger = page.getByRole('button', { name: 'تاریخ' });
	await expect(trigger).toContainText('۱۷ آذر ۱۴۰۵');
	await trigger.click();
	const grid = page.getByRole('grid');
	await expect(page.getByText('آذر ۱۴۰۵', { exact: true })).toBeVisible();
	const focused = grid.locator('button[data-focused="true"]');
	await expect(focused).toHaveText('۱۷');
	await focused.focus();
	await page.keyboard.press('ArrowLeft'); // RTL: Arrow Left is the next day
	await expect(grid.locator('button[data-focused="true"]')).toHaveText('۱۸');
	await expect(grid.locator('button[data-focused="true"]')).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await expect(grid.locator('button[data-focused="true"]')).toHaveText('۲۵');
	await page.keyboard.press('PageDown');
	await expect(page.getByText('دی ۱۴۰۵', { exact: true })).toBeVisible();
	await page.keyboard.press('Enter');
	await expect(trigger).toContainText('۲۵ دی ۱۴۰۵');
	await expect(trigger).toBeFocused();
});

test('date range picker picks two days, in either order', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit', 'light');
	const trigger = page.getByRole('button', { name: 'بازهٔ گزارش' });
	await trigger.click();
	await page.getByRole('button', { name: /^\S+ ۲۰ آذر ۱۴۰۵$/ }).click();
	await page.getByRole('button', { name: /^\S+ ۵ آذر ۱۴۰۵$/ }).click();
	await expect(trigger).toContainText('از ۵ آذر ۱۴۰۵ تا ۲۰ آذر ۱۴۰۵');
});

test('tabs follow RTL arrows; select and combobox work from the keyboard', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit', 'light');
	await page.getByRole('tab', { name: 'نمای کلی' }).focus();
	await page.keyboard.press('ArrowLeft');
	await expect(page.getByRole('tab', { name: 'صفحه‌ها' })).toBeFocused();
	await page.keyboard.press('End');
	await expect(page.getByRole('tab', { name: 'منبع‌ها' })).toBeFocused();

	const city = page.getByRole('combobox', { name: 'شهر' });
	await city.focus();
	await page.keyboard.press('Enter');
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	await expect(city).toContainText('اصفهان');
	await expect(city).toBeFocused();

	const prov = page.getByRole('combobox', { name: 'استان' });
	await prov.fill('کرم');
	await expect(page.getByRole('option')).toHaveCount(2);
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	await expect(prov).toHaveValue(/کرمان/);
});

test('dialog traps focus and returns it; toast is announced', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit', 'light');
	const opener = page.getByRole('button', { name: 'باز کردن گفتگو' });
	await opener.click();
	const dialog = page.getByRole('dialog', { name: 'حذف این مورد؟' });
	await expect(dialog).toBeVisible();
	for (let i = 0; i < 5; i++) {
		await page.keyboard.press('Tab');
		expect(await dialog.evaluate((d) => d.contains(document.activeElement))).toBe(true);
	}
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	await expect(opener).toBeFocused();

	await page.getByRole('button', { name: 'اعلان موفق' }).click();
	await expect(page.getByRole('status').filter({ hasText: 'ذخیره شد.' })).toBeVisible();
});

test('sheet is a bottom sheet on phones', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await open(page, '/dev-kit', 'light');
	await page.getByRole('button', { name: 'باز کردن برگه' }).click();
	const sheet = page.getByRole('dialog', { name: 'پالایه‌ها' });
	await expect(sheet).toBeVisible();
	const box = (await sheet.boundingBox())!;
	expect(Math.round(box.y + box.height)).toBe(780);
	expect(Math.round(box.width)).toBe(360);
	await expect(page).toHaveScreenshot('sheet-360-light.png');
});
