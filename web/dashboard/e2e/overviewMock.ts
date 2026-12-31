import type { Page } from '@playwright/test';

/**
 * The mocked API behind the dashboard home (its clock is 17 Azar 1405,
 * 2026-12-08, see `fixtures.ts`), shared by the overview and onboarding specs.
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
		outbox: { pending: 0, failed: 2, failed_24h: 1, stuck: false, waiting_since: null },
		spend: { month_from: '2026-11-22', month_rial: 48000 }
	},
	'/v1/reads/kernel.wallet': {
		wallet: {
			mode: 'prepaid',
			balance_rial: 250000,
			held_rial: 0,
			available_rial: 250000,
			prices_source: 'default',
			ai_hold_rial: 0,
			min_charge_rial: 0,
			ai_markup_percent: 0
		},
		holds: [],
		totals: [],
		ai_models: [],
		units: []
	},
	'/v1/reads/kernel.wallet_features': { features: [] },
	'/v1/bazdid/overview': {
		range: { from: DAYS[0], to: DAYS[6] },
		totals: { visitors: 371, views: 890, avg_seconds: 80, bounce_rate: 0.4 },
		trend: DAYS.map((day, i) => ({ day, visitors: VISITORS[i], views: VISITORS[i] * 2 })),
		previous: null
	}
};

/** The six steps, in the server's order; `doneKeys` are done. */
export function steps(doneKeys: string[]) {
	const rows = [
		['name', '/settings/site', false],
		['contact', '/e/page/p1', false],
		['logo', '/settings/site', false],
		['privacy', '/e/page/p2', false],
		['bale', '/settings/notify', false],
		['first_post', '/e/post/new', true]
	] as const;
	return {
		steps: rows.map(([key, href, skippable]) => ({ key, done: doneKeys.includes(key), href, skippable })),
		done: doneKeys.length,
		total: rows.length
	};
}

/** Mock the home page's endpoints; the checklist answers `onboarding` (default: every step done). */
export async function mock(page: Page, onboarding: unknown = steps(['name', 'contact', 'logo', 'privacy', 'bale', 'first_post'])) {
	const all: Record<string, unknown> = { ...API, '/v1/onboarding': onboarding };
	for (const [path, json] of Object.entries(all)) {
		await page.route(`**${path}?*`, (route) => route.fulfill({ json }));
		await page.route(`**${path}`, (route) => route.fulfill({ json }));
	}
}
