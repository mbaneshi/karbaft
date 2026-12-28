import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import ANSWER from './fixtures/answer.json' with { type: 'json' };

/**
 * An answer with a view in the assistant screen (UI primitives stage 6b-3):
 * a reply whose view has three stat cards, the daily trend as a chart in a
 * panel and a table of records, drawn under its text. Screenshotted at
 * 360/1280 × light/dark, axe clean; the reads are counted, a turn asks for a
 * view, and a failed read shows one panel with a retry.
 *
 * The reply is mocked: `fixtures/answer.json` is the proof answer, whose view
 * the server's test `crates/server/tests/answers.rs` checks as the
 * assistant's. The figures come from the mocked routes below, read by the
 * dashboard when it draws the view; none is in the answer.
 */
const QUESTION = 'بازدید این ماه چطور بود؟ نوشته‌ها را هم نشان بده.';

const DAYS = Array.from({ length: 30 }, (_, i) => new Date(Date.UTC(2026, 10, 9 + i)).toISOString().slice(0, 10));
const visitors = DAYS.map((_, i) => 60 + ((i * 37) % 50) + i * 2);
const OVERVIEW = {
	range: { from: DAYS[0], to: DAYS[29] },
	totals: { visitors: 3120, views: 7480, avg_seconds: 94, bounce_rate: 0.42 },
	trend: DAYS.map((day, i) => ({ day, visitors: visitors[i], views: Math.round(visitors[i] * 2.4) })),
	previous: { visitors: 2650, views: 6900, avg_seconds: 101, bounce_rate: 0.47 }
};

const col = (name: string, over: Record<string, unknown> = {}) => ({
	name,
	label: null,
	sql_type: 'TEXT',
	kind: 'text',
	nullable: true,
	primary_key: false,
	mask: 'visible',
	sortable: true,
	foreign_key: null,
	...over
});

/** The posts table as `GET /v1/daftar/tables` lists it: a key, a title and a date. */
const POSTS = {
	name: 'site_post',
	label: 'نوشته‌ها',
	class: 'entity',
	entity_type: 'post',
	editable: true,
	owner_screen: '/e/post',
	rows: 5,
	columns: [
		col('id', { label: 'شناسه', primary_key: true }),
		col('data.title', { label: 'عنوان', sql_type: 'JSON' }),
		col('data.published_at', { label: 'زمان انتشار', sql_type: 'JSON', kind: 'datetime' })
	]
};
const TITLES = ['چرا سایت برای کسب‌وکار کوچک مهم است', 'راهنمای نوشتن معرفی کوتاه', 'ساعت کاری تازه', 'پرسش‌های پرتکرار مشتریان', 'از سفارش تا تحویل'];
const ROWS = TITLES.map((title, i) => ({
	key: `p${i + 1}`,
	version: 1,
	cells: {
		id: { state: 'value', value: `p${i + 1}` },
		'data.title': { state: 'value', value: title },
		'data.published_at': { state: 'value', value: `${DAYS[29 - i * 3]}T08:30:00Z` }
	}
}));

const OVERVIEW_PATH = '/v1/bazdid/overview';
const ROWS_PATH = '/v1/daftar/tables/site_post/rows';

/** The routes an answer's view reads, on top of `fixtures.ts`; `asked` counts each path. */
async function mock(page: Page, asked: Record<string, number> = {}, overview: () => { status?: number; json: unknown } = () => ({ json: OVERVIEW })) {
	const count = (path: string) => (asked[path] = (asked[path] ?? 0) + 1);
	await page.route('**/v1/changesets**', (route) => route.fulfill({ json: [] }));
	await page.route('**/v1/agent/conversations/c2', (route) =>
		route.fulfill({
			json: {
				messages: [
					{ role: 'user', content: QUESTION },
					{ role: 'assistant', content: ANSWER.reply, view: ANSWER.view }
				]
			}
		})
	);
	await page.route('**/v1/bazdid/overview**', (route) => {
		count(OVERVIEW_PATH);
		return route.fulfill(overview());
	});
	await page.route('**/v1/daftar/**', (route) => {
		const path = new URL(route.request().url()).pathname;
		count(path);
		if (path === '/v1/daftar/tables') return route.fulfill({ json: { tables: [POSTS] } });
		if (path === ROWS_PATH) return route.fulfill({ json: { columns: POSTS.columns.map((c) => c.name), rows: ROWS, next: null } });
		return route.fulfill({ status: 404, json: { title: 'x', detail: path } });
	});
}

/** Opens the assistant screen on the stored conversation `c2`, whose answer carries the view. */
async function openAnswer(page: Page, mode: 'light' | 'dark') {
	await page.addInitScript(() => sessionStorage.setItem('agent.conversation', 'c2'));
	await open(page, '/agent', mode);
}

const frame = (page: Page) => page.getByRole('region', { name: 'نمای پاسخ', exact: true });
const grid = (page: Page) => page.getByRole('grid', { name: 'نوشته‌ها', exact: true });

/** The view is drawn: nothing waits, the table holds its header and five rows, the fonts are in. */
async function settle(page: Page) {
	await expect(grid(page).getByRole('row')).toHaveCount(6);
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
	await page.evaluate(() => document.fonts.ready);
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`answer ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await mock(page);
			await page.setViewportSize(size);
			await openAnswer(page, mode);
			await settle(page);
			await expect(page).toHaveScreenshot(`answer-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`axe: answer ${mode}`, async ({ page, external }) => {
		void external;
		await mock(page);
		await openAnswer(page, mode);
		await settle(page);
		for (const size of SIZES) {
			await page.setViewportSize(size);
			expect((await new AxeBuilder({ page }).analyze()).violations, `${size.width} px`).toEqual([]);
		}
	});
}

test('answer: the overview is read once and the table once', async ({ page, external }) => {
	void external;
	const asked: Record<string, number> = {};
	await mock(page, asked);
	await openAnswer(page, 'light');
	await settle(page);
	// Three cards and the panel share one read of the overview.
	await expect(frame(page).getByRole('article')).toHaveCount(3);
	await expect(frame(page).getByRole('region', { name: 'روند روزانه' })).toBeVisible();
	expect(asked[OVERVIEW_PATH]).toBe(1);
	expect(asked[ROWS_PATH]).toBe(1);
	// The figures on the screen are the routes': the answer holds none.
	await expect(frame(page).getByRole('article', { name: 'بازدیدکنندگان' })).toContainText(/۳.۱۲۰/);
	expect(JSON.stringify(ANSWER)).not.toContain('3120');
	await expect(frame(page).getByText('عددها همین حالا از داده‌های شما خوانده شده‌اند؛ دستیار آن‌ها را ندیده و ننوشته است.')).toBeVisible();
});

test('answer: a turn asks for a view and the reply draws it', async ({ page, external }) => {
	void external;
	await mock(page);
	let body: Record<string, unknown> = {};
	await page.route('**/v1/agent/chat', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: ANSWER });
	});
	await open(page, '/agent', 'light');
	const box = page.getByRole('textbox', { name: 'پیام شما' });
	await box.fill(QUESTION);
	await page.keyboard.press('Enter');
	await expect(page.getByText(ANSWER.reply)).toBeVisible();
	expect(body).toEqual({ text: QUESTION, views: true });
	await settle(page);

	// Under the reply: three cards, the panel and the table.
	const view = frame(page);
	await expect(view.getByRole('article')).toHaveCount(3);
	await expect(view.getByRole('region', { name: 'روند روزانه' })).toBeVisible();
	await expect(grid(page).getByRole('row').nth(1)).toContainText(TITLES[0]);

	// The table is reached by keyboard: its one tab stop is in the header row.
	await view.getByRole('article').first().click();
	let inside = false;
	for (let i = 0; i < 30 && !inside; i++) {
		await page.keyboard.press('Tab');
		inside = await grid(page).evaluate((g) => g.contains(document.activeElement));
	}
	expect(inside).toBe(true);
	await expect(grid(page).getByRole('row').first().locator(':focus')).toHaveCount(1);

	// Nothing in the view edits, creates or reveals: an answer is read only.
	const named = (els: Element[]) => els.map((b) => (b.getAttribute('aria-label') ?? b.textContent ?? '').trim());
	for (const name of await view.getByRole('button').evaluateAll(named)) expect(name).not.toMatch(/ویرایش|افزودن|حذف|ذخیره/);
	// The table's only buttons sort a column: no row opens, and no cell has a reveal.
	const sorts = POSTS.columns.map((c) => c.label);
	for (const name of await grid(page).getByRole('button').evaluateAll(named)) expect(sorts).toContain(name);
	await expect(view.getByRole('link')).toHaveCount(0);
});

test('answer: a failed read shows one panel and a retry', async ({ page, external }) => {
	void external;
	const asked: Record<string, number> = {};
	let failing = true;
	await mock(page, asked, () => (failing ? { status: 500, json: { title: 'x', detail: 'x', code: 'internal' } } : { json: OVERVIEW }));
	await openAnswer(page, 'light');
	// One panel for the whole view; no card, no table, although the table's read answered.
	const alert = frame(page).getByRole('alert');
	await expect(alert).toHaveCount(1);
	await expect(frame(page).getByRole('article')).toHaveCount(0);
	await expect(grid(page)).toHaveCount(0);
	// The question and the answer's text are still there.
	await expect(page.getByText(QUESTION)).toBeVisible();
	await expect(page.getByText(ANSWER.reply)).toBeVisible();

	failing = false;
	await alert.getByRole('button', { name: 'تلاش دوباره' }).click();
	await settle(page);
	await expect(frame(page).getByRole('alert')).toHaveCount(0);
	await expect(frame(page).getByRole('article')).toHaveCount(3);
	expect(asked[OVERVIEW_PATH]).toBe(2);
});
