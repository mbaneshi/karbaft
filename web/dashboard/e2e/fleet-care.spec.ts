import type { Page } from '@playwright/test';
import { expect, NOW, open, SIZES, test } from './fixtures';

/**
 * The control room's site rows as the owner of 25 sites meets them: the ones
 * that need a person first, then the ones to look at, then the rest. The API
 * is mocked.
 */
const ago = (hours: number) => new Date(NOW.getTime() - hours * 3_600_000).toISOString();
const GOOD = {
	backup_timer: true,
	backup_has_files: true,
	check_ok: true,
	checked_at: ago(48),
	restored_at: ago(500),
	cert_not_after: '2027-03-01T00:00:00Z',
	errors_24h: 0
};

const sites = Array.from({ length: 25 }, (_, i) => {
	const name = `site-${String(i + 1).padStart(2, '0')}`;
	const site = { site: name, domain: `${name}.example.ir`, unit: 'active', version: '0.18.26', ready: true, newest_backup_at: ago(8), care: GOOD };
	// Late in the host's own order, so that only the sorting can bring them up.
	if (i === 17) return { ...site, care: { ...GOOD, backup_timer: false } };
	if (i === 20) return { ...site, newest_backup_at: ago(75), care: { ...GOOD, check_ok: false } };
	if (i === 23) return { ...site, care: { ...GOOD, cert_not_after: '2026-12-13T00:00:00Z' } };
	if (i === 11) return { ...site, care: { ...GOOD, errors_24h: 14 } };
	if (i === 14) return { ...site, care: { ...GOOD, errors_24h: 2, restored_at: null } };
	return site;
});

const STATUS = {
	stale_after_secs: 900,
	zone: 'example.ir',
	hosts: [
		{
			host_id: 'host-1',
			received_at: ago(0.02),
			ok: true,
			error: null,
			last_ok_at: ago(0.02),
			report: {
				protocol: 'v1',
				agent_version: '0.18.26',
				host_id: 'host-1',
				generated_at: ago(0.02),
				disk_free_bytes: 60 * 1024 ** 3,
				disk_total_bytes: 200 * 1024 ** 3,
				sites,
				offsite: null
			}
		}
	]
};

async function show(page: Page) {
	await page.route('**/v1/site/info', (route) =>
		route.fulfill({ json: { site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true } })
	);
	await page.route('**/v1/fleet/status', (route) => route.fulfill({ json: STATUS }));
	const items = (rows: { id: string; data: Record<string, unknown> }[]) => ({ items: rows.map((r) => ({ ...r, version: 1 })), next: null });
	await page.route('**/v1/entities/fleet_customer_site**', (route) =>
		route.fulfill({
			json: items(
				sites.map((s, i) => ({
					id: `c${i}`,
					data: { site_id: s.site, host_id: 'host-1', brand: 'karbaft', domain: s.domain, business_id: `b${i}` }
				}))
			)
		})
	);
	await page.route('**/v1/entities/crm_business**', (route) =>
		route.fulfill({ json: items(sites.map((s, i) => ({ id: `b${i}`, data: { name: `کسب‌وکار نمونه ${new Intl.NumberFormat('fa').format(i + 1)}` } }))) })
	);
	await open(page, '/fleet', 'light');
	await page.getByTestId('care-no_backup_timer').waitFor();
}

for (const size of SIZES) {
	test(`fleet care rows ${size.width}`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width: size.width, height: 1000 });
		await show(page);
		expect(await page.evaluate(() => document.documentElement.scrollWidth), 'no sideways page scroll').toBeLessThanOrEqual(size.width);
		const rows = page.getByTestId('sites').locator('tbody > tr');
		await expect(rows).toHaveCount(25);
		// Three red, then two yellow, then the rest.
		await expect(rows.nth(0)).toContainText('site-18');
		await expect(rows.nth(1)).toContainText('site-21');
		await expect(rows.nth(2)).toContainText('site-24');
		await expect(rows.nth(3)).toContainText('site-12');
		await expect(rows.nth(4)).toContainText('site-15');
		// The status cell of one row of each shade; the words are asserted, so a
		// picture of the wrong place cannot pass.
		for (const [shade, n, word, reason] of [
			['red', 0, 'نیاز به رسیدگی', 'care-no_backup_timer'],
			['yellow', 3, 'نگاهی لازم است', 'care-errors'],
			['good', 5, 'آماده', null]
		] as const) {
			const cell = rows.nth(n).locator('td').nth(1);
			await expect(cell.getByTestId('site-state')).toHaveText(word);
			if (reason) await expect(cell.getByTestId(reason)).toBeVisible();
			await cell.scrollIntoViewIfNeeded();
			await expect(cell).toHaveScreenshot(`fleet-care-${shade}-${size.width}.png`);
		}
		await rows.nth(0).scrollIntoViewIfNeeded();
		await expect(rows.nth(0).getByTestId('client')).toBeInViewport();
		await expect(page).toHaveScreenshot(`fleet-care-list-${size.width}.png`);
	});
}
