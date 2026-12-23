import { expect, test } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

// The offer of a deal (#415), as the client reads it. Business, finding
// address and price are invented.
const base = `http://127.0.0.1:${brands['karbaft'].port}`;

test('the offer page at a phone and a desk width', async ({ page, request }) => {
	const post = async (url: string, data: object) => {
		const res = await request.post(base + url, { data, headers: { 'sec-fetch-site': 'same-origin' } });
		expect(res.ok(), url).toBeTruthy();
		const text = await res.text();
		return text ? JSON.parse(text) : {};
	};
	await post('/v1/auth/login', { username: 'admin', password: 'e2e-password-123' });
	const entity = async (type: string, data: object) => (await post(`/v1/entities/${type}`, { data })).id as string;
	const business = await entity('crm_business', { name: 'آرایشگاه نمونهٔ خیالی', category: 'salon', website: 'https://sample.example' });
	await entity('crm_site_audit', { business, status: 'ok', site: 'sample.example', https: true, mobile: false, booking: true, contact: true, score: 70, checked_at: new Date().toISOString() });
	const opportunity = await entity('crm_opportunity', { business, title: 'سایت نمونه', stage: 'responded', demo_url: 'https://sample.example/preview' });
	const { id } = await post('/v1/commands/crm.offer.save', {
		opportunity,
		what_we_do: 'برای آرایشگاه نمونه یک سایت فارسی می‌سازیم که روی گوشی درست دیده شود.\nمشتری از همان صفحه نوبت می‌گیرد.',
		included: 'صفحهٔ معرفی و خدمات\nنوبت‌گیری آنلاین\nآموزش کار با پنل',
		not_included: 'عکاسی\nتبلیغات',
		price_rial: 12_345_670,
		payment_terms: 'نیمی در شروع، نیمی هنگام تحویل (متن نمونه)',
		valid_days: 14
	});
	const { path } = await post('/v1/commands/crm.offer.ready', { id });

	for (const width of [360, 1280]) {
		await page.setViewportSize({ width, height: 800 });
		await page.goto(base + path);
		await page.evaluate(() => document.fonts.ready);
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
		// The date moves with the day the test runs.
		await expect(page).toHaveScreenshot(`offer-${width}.png`, { fullPage: true, mask: [page.getByText('معتبر است')] });
	}
});
