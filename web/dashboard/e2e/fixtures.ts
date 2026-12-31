import { test as base, expect, type Page, type Request } from '@playwright/test';
import VIEWS from './fixtures/views.json' with { type: 'json' };

/** What the mocked API answers; enough for the frame and the gallery. */
const API: Record<string, unknown> = {
	'GET /v1/auth/me': { sub: 'u1', username: 'admin', perms: ['*:*'] },
	'GET /v1/schema': {
		groups: [
			{ group: 'site', label: 'نام و شعار سایت', schema: { type: 'object', properties: {} } },
			{ group: 'contact', label: 'تماس', schema: { type: 'object', properties: {} } }
		]
	},
	'GET /v1/modules': [
		{
			name: 'blog',
			enabled: true,
			entities: [{ type: 'post', label: 'نوشته', label_plural: 'وبلاگ' }]
		}
	],
	'GET /v1/site/info': { site_name: 'کافه نمونه', currency: 'IRR', timezone: 'Asia/Tehran', country: 'IR', operator_name: 'ارائه‌دهندهٔ سرویس', bale_bot: true, assistant: true },
	'GET /v1/version': { version: '0.9.0', build: 'abc123def456' },
	// The saved versions of a page or the theme (the history panel).
	'POST /v1/commands/document.history': {
		items: [
			{ version: 2, hash: 'b2', author: 'u1', author_kind: 'human', author_name: 'admin', at: '2026-12-07T08:30:00Z', has_ops: true, pinned: null },
			{
				version: 1,
				hash: 'a1',
				author: 'system',
				author_kind: 'system',
				author_name: null,
				at: '2026-12-06T10:00:00Z',
				has_ops: false,
				pinned: { label: 'پیش از بازطراحی', pinned_by: 'u1', pinned_by_name: 'admin', at: '2026-12-06T11:00:00Z' }
			}
		]
	},
	'GET /v1/settings/theme/revisions': { items: [] },
	// The view Definitions, as `GET /v1/views` serves them (written by `cargo test -p karb-server --test views`).
	'GET /v1/views': VIEWS
};

/** Fixed clock so "today" in the date pickers is stable: 17 Azar 1405. */
export const NOW = new Date('2026-12-08T09:00:00+03:30');

export type Mode = 'light' | 'dark';

/** A project's options. `tree`: every screen that has a document draws from it (UI primitives stage 6b-2). */
export interface Options {
	tree: boolean;
}

/** A page's requests under way, and when that last changed. */
const traffic = new WeakMap<Page, { open: Set<Request>; changed: number }>();

export const test = base.extend<{ external: string[]; requests: void; treeSwitch: void } & Options>({
	tree: [false, { option: true }],
	// Counted from the first request on, for `quiet`.
	requests: [
		async ({ page }, use) => {
			const seen = { open: new Set<Request>(), changed: Date.now() };
			traffic.set(page, seen);
			page.on('request', (r) => {
				seen.open.add(r);
				seen.changed = Date.now();
			});
			for (const end of ['requestfinished', 'requestfailed'] as const)
				page.on(end as 'requestfinished', (r) => {
					seen.open.delete(r);
					seen.changed = Date.now();
				});
			await use();
		},
		{ auto: true }
	],
	// Sets the browser's own switch before every page loads, as `open()` sets the colour mode.
	treeSwitch: [
		async ({ page, tree }, use) => {
			if (tree) await page.addInitScript(() => localStorage.setItem('karb.screens.tree', '1'));
			await use();
		},
		{ auto: true }
	],
	external: async ({ page }, use) => {
		const external: string[] = [];
		await page.clock.setFixedTime(NOW);
		// Offline: anything not on the preview server is recorded and refused.
		await page.route(
			(url) => url.hostname !== 'localhost',
			(route) => {
				external.push(route.request().url());
				return route.abort();
			}
		);
		await page.route('**/v1/**', (route) => {
			const req = route.request();
			const key = `${req.method()} ${new URL(req.url()).pathname}`;
			if (key in API) return route.fulfill({ json: API[key] });
			if (req.method() === 'POST') return route.fulfill({ status: 204 });
			return route.fulfill({ status: 404, json: { title: 'not found', detail: key } });
		});
		await use(external);
		expect(external, 'requests left the local origin').toEqual([]);
	}
});

export { expect };

/** Open a dashboard page in a colour mode, with fonts loaded. */
export async function open(page: Page, path: string, mode: Mode) {
	await page.addInitScript((m) => localStorage.setItem('karb.dashboard.mode', m), mode);
	await page.goto(`/admin${path}`);
	await page.waitForSelector('#main');
	await page.evaluate(() => document.fonts.ready);
}

/**
 * Wait until no request has been under way for half a second. Not Playwright's
 * `networkidle`: on a slow machine a page can be quiet before it asks for its
 * data, and when a frame opens after that, `networkidle` never comes
 * (Playwright 1.66: the frame takes the state back, and nothing counts again).
 */
export async function quiet(page: Page) {
	const seen = traffic.get(page)!;
	await expect
		.poll(() => seen.open.size === 0 && Date.now() - seen.changed >= 500, { message: 'the page stops asking the server', timeout: 60_000, intervals: [50] })
		.toBe(true);
}

export const SIZES = [
	{ name: 'phone', width: 360, height: 780 },
	{ name: 'desktop', width: 1280, height: 860 }
] as const;
export const MODES: Mode[] = ['light', 'dark'];
