import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

// The offer of a deal (#415), as the client reads it. Business, finding
// address and price are invented.
const base = `http://127.0.0.1:${brands['karbaft'].port}`;

test('the offer page at a phone and a desk width, light and dark', async ({ page, request }) => {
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
	// The sample's first screen, taken here from the test site itself, and
	// uploaded as one of the site's own images.
	await page.setViewportSize({ width: 390, height: 780 });
	await page.goto(base + '/');
	await page.evaluate(() => document.fonts.ready);
	const shot = await page.screenshot();
	const headers = { 'sec-fetch-site': 'same-origin' };
	const plan = await post('/v1/storage/uploads', { kind: 'media', filename: 'sample.png', content_type: 'image/png', size_bytes: shot.length });
	const part = await request.put(new URL(plan.parts[0].url, base).href, { data: shot, headers: { ...headers, ...Object.fromEntries(plan.parts[0].headers) } });
	expect(part.ok(), 'part').toBeTruthy();
	await post(`/v1/storage/uploads/${plan.file.id}/complete`, { parts: [{ part_number: 1, etag: part.headers().etag }] });
	const { id } = await post('/v1/commands/crm.offer.save', {
		opportunity,
		what_we_do: 'برای آرایشگاه نمونه یک سایت فارسی می‌سازیم که روی گوشی درست دیده شود.\nمشتری از همان صفحه نوبت می‌گیرد.',
		included: 'صفحهٔ معرفی و خدمات\nنوبت‌گیری آنلاین\nآموزش کار با پنل',
		not_included: 'عکاسی\nتبلیغات',
		price_rial: 12_345_670,
		payment_terms: 'نیمی در شروع، نیمی هنگام تحویل (متن نمونه)',
		valid_days: 14,
		picture: `/media/${plan.file.id}`
	});
	const { path } = await post('/v1/commands/crm.offer.ready', { id });

	for (const mode of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme: mode, reducedMotion: 'reduce' });
		for (const width of [360, 1280]) {
			await page.setViewportSize({ width, height: 800 });
			await page.goto(base + path);
			await page.evaluate(() => document.fonts.ready);
			await expect(page.getByRole('img', { name: 'دیدن نمونهٔ سایت شما' })).toHaveJSProperty('complete', true);
			expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
			await expect(page.locator('h1')).toHaveCount(1);
			const axe = await new AxeBuilder({ page }).analyze();
			expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`), `${mode} ${width}: axe`).toEqual([]);
			// The date moves with the day the test runs: a fixed one for the picture.
			await page.locator('.offer-chip').evaluate((el) => (el.textContent = 'معتبر تا ۱۶ دی ۱۴۰۵'));
			await expect(page).toHaveScreenshot(`offer-${width}-${mode}.png`, { fullPage: true });
		}
	}
});
