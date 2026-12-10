import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * The dashboard home, the site overview (polish note 65): screenshotted at
 * 360/1280 × light/dark and axe clean. The API is mocked here, on top of
 * `fixtures.ts` (its clock is 17 Azar 1405, 2026-12-08).
 */
const DAYS = ['2026-12-02', '2026-12-03', '2026-12-04', '2026-12-05', '2026-12-06', '2026-12-07', '2026-12-08'];
const VISITORS = [42, 55, 38, 61, 70, 48, 57];

const API: Record<string, unknown> = {
	'/v1/overview': {
		health: {
			level: 'degraded',
			checks: ['write_probe', 'migrations', 'audit', 'tasks'].map((name) => ({ name, state: 'ok' }))
		},
		version: { version: '0.11.0', build: 'abc123def456' },
		migrations: { applied: 21, carried: 21, last_version: 21, last_at: '2026-12-07T08:15:00.000Z' },
		backup: { last_at: '2026-12-08T02:00:00.000Z', overdue: false },
		services: {
			ai: { configured: true, providers: ['avalai'] },
			sms: { configured: false, providers: [] },
			bale: { own_bot: false, linked: true },
			payments: { configured: true, test_mode: true }
		},
		outbox: { pending: 0, failed: 2, failed_24h: 1, stuck: false },
		spend: { month_from: '2026-11-22', month_rial: 48000 }
	},
	'/v1/wallet': {
		mode: 'prepaid',
		balance_rial: 250000,
		held_rial: 0,
		available_rial: 250000,
		holds: [],
		totals: [],
		prices: { ai_hold_rial: 0, min_charge_rial: 0, ai_markup_percent: 0, ai_models: [], units: [] },
		prices_source: 'default'
	},
	'/v1/bazdid/overview': {
		range: { from: DAYS[0], to: DAYS[6] },
		totals: { visitors: 371, views: 890, avg_seconds: 80, bounce_rate: 0.4 },
		trend: DAYS.map((day, i) => ({ day, visitors: VISITORS[i], views: VISITORS[i] * 2 })),
		previous: null
	}
};

async function mock(page: Page) {
	for (const [path, json] of Object.entries(API)) {
		await page.route(`**${path}?*`, (route) => route.fulfill({ json }));
		await page.route(`**${path}`, (route) => route.fulfill({ json }));
	}
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`overview ${size.name} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await mock(page);
			await open(page, '/', mode);
			await expect(page.getByTestId('services')).toBeVisible();
			await expect(page.getByTestId('today')).toContainText('۵۷');
			await expect(page).toHaveScreenshot(`overview-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`overview is axe clean (${mode})`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width: 1280, height: 860 });
		await mock(page);
		await open(page, '/', mode);
		await expect(page.getByTestId('services')).toBeVisible();
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});
}
