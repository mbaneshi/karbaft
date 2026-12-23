import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * One message to clients: who (with why some cannot get it), the preview
 * with each channel's exact text, the count and cost, the confirm, and who
 * got the latest one. The API is mocked here; names are invented.
 */
const CLIENTS = {
	daily_cap: 20,
	sms_part_rial: 900,
	clients: [
		{ business: 'b1', name: 'کلینیک نمونهٔ الف', category: 'کلینیک', channel: 'sms', why: null },
		{ business: 'b2', name: 'فروشگاه نمونهٔ ب', category: 'فروشگاه', channel: 'bale', why: null },
		{ business: 'b3', name: 'دفتر نمونهٔ پ', category: 'دفتر', channel: null, why: 'do_not_contact' }
	]
};
const TEXT = 'سلام، کلینیک نمونهٔ الف عزیز. سرور شنبه ساعت ۲ بامداد ده دقیقه خاموش می‌شود.';
const PREVIEW = {
	daily_cap: 20,
	sms_parts: 2,
	cost_rial: 1800,
	recipients: [
		{ business: 'b1', name: 'کلینیک نمونهٔ الف', channel: 'sms', text: `${TEXT}\nلغو: ۱۱` },
		{ business: 'b2', name: 'فروشگاه نمونهٔ ب', channel: 'bale', text: 'سلام، فروشگاه نمونهٔ ب عزیز. سرور شنبه ساعت ۲ بامداد ده دقیقه خاموش می‌شود.' }
	],
	left_out: [{ name: 'دفتر نمونهٔ پ', why: 'do_not_contact' }]
};
const LATEST = {
	key: 'n1',
	messages: [
		{ name: 'کلینیک نمونهٔ الف', channel: 'sms', state: 'sent', why: null },
		{ name: 'فروشگاه نمونهٔ ب', channel: 'bale', state: 'waiting', why: null }
	]
};

async function show(page: Page, mode: (typeof MODES)[number]) {
	for (const [command, json] of Object.entries({ clients: CLIENTS, preview: PREVIEW, result: LATEST }))
		await page.route(`**/v1/commands/crm.notice.${command}`, (route) => route.fulfill({ json }));
	await open(page, '/crm/notice', mode);
	await page.getByRole('button', { name: 'انتخاب همهٔ این‌ها' }).click();
	await page.getByRole('textbox', { name: 'متن پیام' }).fill('سلام، {name} عزیز. سرور شنبه ساعت ۲ بامداد ده دقیقه خاموش می‌شود.');
	await page.getByRole('button', { name: 'پیش‌نمایش برای ۲ مشتری' }).click();
	await page.getByTestId('notice-preview').waitFor();
	await page.getByTestId('notice-result').waitFor();
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`client message ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await show(page, mode);
			await page.evaluate(() => scrollTo(0, 0));
			await expect(page).toHaveScreenshot(`notice-${size.width}-${mode}.png`, { fullPage: true });
			expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
		});
	}
}

for (const mode of MODES) {
	test(`axe: client message ${mode}`, async ({ page, external }) => {
		void external;
		await show(page, mode);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}
