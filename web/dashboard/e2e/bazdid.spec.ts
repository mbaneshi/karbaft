import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * Bazdid (W2-C2): overview and places screenshotted at 360/1280 × light/dark,
 * every screen axe clean, and the range control and charts reachable and
 * usable by keyboard. The API is mocked here, on top of `fixtures.ts`.
 */
const DAYS = Array.from({ length: 30 }, (_, i) => new Date(Date.UTC(2026, 10, 9 + i)).toISOString().slice(0, 10));
const visitors = DAYS.map((_, i) => 60 + ((i * 37) % 50) + i * 2);
const range = { from: DAYS[0], to: DAYS[29] };
const c = (key: string, views: number) => ({ key, views, visitors: Math.round(views * 0.6) });

const BAZDID: Record<string, unknown> = {
	'/v1/bazdid/overview': {
		range,
		totals: { visitors: 3120, views: 7480, avg_seconds: 94, bounce_rate: 0.42 },
		trend: DAYS.map((day, i) => ({ day, visitors: visitors[i], views: Math.round(visitors[i] * 2.4) })),
		previous: { visitors: 2650, views: 6900, avg_seconds: 101, bounce_rate: 0.47 }
	},
	'/v1/bazdid/pages': {
		range,
		more: 0,
		rows: [
			{ path: '/', views: 2900, visitors: 1800, avg_seconds: 41, entries: 1500, exits: 700 },
			{ path: '/services', views: 1400, visitors: 900, avg_seconds: 88, entries: 300, exits: 350 },
			{ path: '/blog/tax-1405', views: 980, visitors: 760, avg_seconds: 182, entries: 640, exits: 590 },
			{ path: '/contact', views: 610, visitors: 520, avg_seconds: 55, entries: 90, exits: 410 }
		]
	},
	'/v1/bazdid/sources': {
		range,
		more: 0,
		rows: [
			{ host: '', kind: 'direct', views: 3100, visitors: 1900 },
			{ host: 'www.google.com', kind: 'search', views: 2200, visitors: 1500 },
			{ host: 't.me', kind: 'social', views: 900, visitors: 700 },
			{ host: 'example.ir', kind: 'referral', views: 300, visitors: 210 }
		]
	},
	'/v1/bazdid/devices': {
		range,
		classes: [c('phone', 5200), c('desktop', 1900), c('tablet', 380)],
		os: [c('android', 3900), c('ios', 1400), c('windows', 1500), c('macos', 300)],
		browsers: [c('chrome', 4300), c('safari', 1500), c('firefox', 600), c('edge', 400)],
		screens: [c('360-479', 4100), c('1280-', 1500), c('768-1023', 600), c('480-767', 400)]
	},
	'/v1/bazdid/places': {
		range,
		more: 0,
		rows: [
			{ province: 'IR-23', city: null, country: 'IR', views: 3200, visitors: 1900 },
			{ province: 'IR-23', city: 'تهران', country: 'IR', views: 3000, visitors: 1800 },
			{ province: 'IR-10', city: null, country: 'IR', views: 1100, visitors: 700 },
			{ province: 'IR-10', city: 'اصفهان', country: 'IR', views: 1000, visitors: 650 },
			{ province: 'IR-07', city: null, country: 'IR', views: 900, visitors: 600 },
			{ province: 'IR-09', city: null, country: 'IR', views: 700, visitors: 450 },
			{ province: 'IR-03', city: null, country: 'IR', views: 300, visitors: 200 },
			{ province: '', city: null, country: 'US', views: 490, visitors: 350 },
			{ province: '', city: null, country: 'NL', views: 270, visitors: 70 },
			{ province: '', city: null, country: 'DE', views: 120, visitors: 80 },
			{ province: '', city: null, country: 'AU', views: 90, visitors: 30 },
			{ province: '', city: null, country: '', views: 60, visitors: 50 }
		]
	},
	'/v1/bazdid/clicks': {
		range,
		more: 0,
		rows: [
			{ path: '/', kind: 'tracked', target: 'cta-call', clicks: 210 },
			{ path: '/services', kind: 'link', target: '/contact', clicks: 140 },
			{ path: '/', kind: 'button', target: 'درخواست مشاوره', clicks: 90 }
		]
	},
	'/v1/bazdid/paths': {
		range,
		sessions: 1800,
		avg_session_seconds: 150,
		flows: [
			{ steps: ['/', '/services', '/contact'], sessions: 220 },
			{ steps: ['/blog/tax-1405'], sessions: 180 },
			{ steps: ['/', '/contact'], sessions: 90 }
		]
	},
	'/v1/bazdid/live': {
		at: '2026-12-08T05:30:00Z',
		visitors: 4,
		pages: [{ path: '/', visitors: 3 }, { path: '/contact', visitors: 1 }],
		last_seen: '2026-12-08T05:30:00Z'
	}
};

async function mock(page: Page) {
	await page.route('**/v1/bazdid/**', (route) => {
		const path = new URL(route.request().url()).pathname;
		return path in BAZDID ? route.fulfill({ json: BAZDID[path] }) : route.fulfill({ status: 404, json: { title: 'x', detail: path } });
	});
}

const SCREENS = ['', '/pages', '/sources', '/devices', '/places', '/clicks', '/paths', '/live'];

/** Wait until every report has settled (no busy section, no loading table). */
async function settle(page: Page) {
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
}

for (const [name, path] of [
	['overview', '?compare=1'],
	['sources', '/sources'],
	['places', '/places']
] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`bazdid ${name} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await mock(page);
				await page.setViewportSize(size);
				await open(page, `/bazdid${path}`, mode);
				await settle(page);
				await expect(page).toHaveScreenshot(`bazdid-${name}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
}

for (const s of SCREENS) {
	for (const mode of MODES) {
		test(`axe: bazdid${s || '/'} ${mode}`, async ({ page, external }) => {
			void external;
			await mock(page);
			await open(page, `/bazdid${s}`, mode);
			await settle(page);
			for (const size of SIZES) {
				await page.setViewportSize(size);
				expect((await new AxeBuilder({ page }).analyze()).violations, `${size.width} px`).toEqual([]);
			}
		});
	}
}

test('the menu has Bazdid; /analytics redirects to it', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/analytics', 'light');
	await expect(page).toHaveURL(/\/admin\/bazdid$/);
	await expect(page.getByRole('link', { name: 'آمار بازدید', exact: true }).first()).toBeVisible();
	await expect(page.locator('a[href="/admin/analytics"]')).toHaveCount(0);
});

test('range control: keyboard reaches preset, days and compare; the range follows across screens', async ({ page, external }) => {
	void external;
	await mock(page);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/bazdid', 'light');
	await settle(page);
	const preset = page.locator('#bazdid-preset');
	await preset.focus();
	await expect(preset).toBeFocused();
	await page.keyboard.press('Enter');
	await page.getByRole('option', { name: '۷ روز اخیر' }).click();
	await expect(page).toHaveURL(/range=7d/);
	await page.keyboard.press('Tab');
	await expect(page.locator('#bazdid-days')).toBeFocused();
	await expect(page.locator('#bazdid-days')).toContainText('از ۱۱ آذر ۱۴۰۵ تا ۱۷ آذر ۱۴۰۵');
	await page.keyboard.press('Tab');
	const compare = page.getByRole('switch', { name: 'مقایسه با دورهٔ قبل' });
	await expect(compare).toBeFocused();
	await page.keyboard.press('Space');
	await expect(page).toHaveURL(/range=7d&compare=1/);
	await page.getByRole('link', { name: 'صفحه‌ها', exact: true }).click();
	await expect(page).toHaveURL(/\/bazdid\/pages\?range=7d&compare=1/);
	await expect(page.locator('#bazdid-days')).toContainText('از ۱۱ آذر ۱۴۰۵');
});

test('charts and map are keyboard explorable', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/bazdid', 'light');
	await settle(page);
	const plot = page.getByRole('group', { name: /^بازدید و بازدیدکننده در هر روز/ });
	await plot.focus();
	await page.keyboard.press('End');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: /۱۷ آذر/ })).toHaveCount(1);
	// time runs left to right even in RTL: the newest day is the rightmost
	await page.keyboard.press('ArrowLeft');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: /۱۶ آذر/ })).toHaveCount(1);

	await page.goto('/admin/bazdid/places');
	await settle(page);
	// the world view first: countries, Iran's provinces summed
	const world = page.locator('[data-code="IR"]').locator('xpath=ancestor::*[@role="group"][1]');
	await world.focus();
	await page.keyboard.press('ArrowDown');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: 'ایران: ۶٬۲۰۰' })).toHaveCount(1);
	await page.locator('[data-code="US"]').hover();
	await expect(page.locator('.tip')).toContainText('۴۹۰');
	await page.getByRole('tab', { name: 'ایران' }).click();
	const map = page.locator('[data-code="IR-23"]').locator('xpath=ancestor::*[@role="group"][1]');
	await map.focus();
	await page.keyboard.press('ArrowDown');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: 'تهران: ۳٬۲۰۰' })).toHaveCount(1);
	await expect(page.getByText('DB-IP (IP to City Lite)، با مجوز CC BY 4.0')).toBeVisible();
});

test('live polls every 15 s while visible', async ({ page, external }) => {
	void external;
	await page.clock.install({ time: new Date('2026-12-08T09:00:00+03:30') });
	let calls = 0;
	await mock(page);
	await page.route('**/v1/bazdid/live', (route) => {
		calls++;
		return route.fulfill({ json: BAZDID['/v1/bazdid/live'] });
	});
	await open(page, '/bazdid/live', 'light');
	await expect(page.getByRole('article', { name: 'بازدیدکنندگان هم‌اکنون' })).toContainText('۴');
	expect(calls).toBe(1);
	await page.clock.runFor(15_000);
	await expect.poll(() => calls).toBe(2);
});

for (const size of SIZES) {
	test(`bazdid live empty ${size.width} light`, async ({ page, external }) => {
		void external;
		await page.clock.install({ time: new Date('2026-12-08T09:00:00+03:30') });
		await mock(page);
		await page.route('**/v1/bazdid/live', (route) =>
			route.fulfill({ json: { at: '2026-12-08T05:30:00Z', visitors: 0, pages: [], last_seen: '2026-12-08T05:18:00Z' } })
		);
		await page.setViewportSize(size);
		await open(page, '/bazdid/live', 'light');
		await settle(page);
		await expect(page.getByText(/آخرین بازدید: ۱۲ دقیقه پیش/).first()).toBeVisible();
		await expect(page.getByText('زنده', { exact: true })).toBeVisible();
		await expect(page).toHaveScreenshot(`bazdid-live-empty-${size.width}-light.png`, { fullPage: true });
	});
}
