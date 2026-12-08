import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { entryById } from '../catalog';
import ReportPanel from './ReportPanel.svelte';
import { chartRanks, isEmpty, rankingTable, viewsFor } from './ReportPanel.data';
import { EMPTY, RANKING, SCALAR, SERIES, SHARES } from './ReportPanel.fixtures';

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const q = (over: Partial<Parameters<ReturnType<typeof rankingTable>['load']>[0]> = {}) => ({
	limit: 2,
	filters: [],
	columns: ['__key', 'views', 'visitors', 'avg'],
	...over
});

describe('report panel: the data shape picks the view', () => {
	it('scalar → stat card, series → line chart, ranking → bar/donut + table, or the table alone', () => {
		expect(viewsFor(SCALAR)).toEqual(['stat-card']);
		expect(viewsFor(SERIES)).toEqual(['line-chart']);
		expect(viewsFor(RANKING)).toEqual(['bar-chart', 'data-table']);
		expect(viewsFor(SHARES)).toEqual(['donut-chart', 'data-table']);
		expect(viewsFor({ ...RANKING, chart: 'none' })).toEqual(['data-table']);
	});

	it('every view it picks is a catalog entry', () => {
		for (const d of [SCALAR, SERIES, RANKING, SHARES]) for (const v of viewsFor(d)) expect(entryById(v), v).toBeDefined();
		expect(entryById('report-panel')?.kind).toBe('pattern');
	});

	it('knows when there is nothing to show', () => {
		expect(isEmpty(EMPTY)).toBe(true);
		expect(isEmpty({ ...SERIES, series: [{ id: 'a', label: 'a', points: [{ x: '2026-12-01', y: 0 }] }] })).toBe(true);
		expect(isEmpty(SERIES)).toBe(false);
		expect(isEmpty(SCALAR)).toBe(false);
	});

	it('charts the first measure, largest first, cut to top', () => {
		const ranks = chartRanks(RANKING);
		expect(ranks).toHaveLength(5);
		expect(ranks[0]).toEqual({ key: '/', label: 'صفحهٔ اصلی', value: 1840 });
	});
});

describe('report panel: the ranking table loader', () => {
	const { columns, load } = rankingTable(RANKING);

	it('has the key column, then every measure; formatted measures are text', () => {
		expect(columns.map((c) => [c.key, c.kind])).toEqual([
			['__key', 'text'],
			['views', 'integer'],
			['visitors', 'integer'],
			['avg', 'text']
		]);
	});

	it('pages with an opaque cursor, sorted by the first measure by default', async () => {
		const p1 = await load(q());
		expect(p1.rows.map((r) => r.key)).toEqual(['/', '/services']);
		const p2 = await load(q({ after: p1.next! }));
		expect(p2.rows.map((r) => r.key)).toEqual(['/blog/tax-2026', '/contact']);
		const last = await load(q({ after: '4' }));
		expect(last.next).toBeNull();
	});

	it('sorts a formatted measure by its number, and filters', async () => {
		const asc = await load(q({ sort: 'avg', desc: false, limit: 10 }));
		expect(asc.rows[0].key).toBe('/');
		expect(asc.rows[0].cells.avg).toEqual({ state: 'value', value: '۰:۴۰' });
		const big = await load(q({ limit: 10, filters: [{ column: 'views', op: 'gt', value: 500 }] }));
		expect(big.rows.map((r) => r.key)).toEqual(['/', '/services', '/blog/tax-2026']);
		const named = await load(q({ limit: 10, filters: [{ column: '__key', op: 'contains', value: 'تماس' }] }));
		expect(named.rows.map((r) => r.key)).toEqual(['/contact']);
	});

	it('drops cells outside the asked columns', async () => {
		const p = await load(q({ columns: ['__key'] }));
		expect(Object.keys(p.rows[0].cells)).toEqual(['__key']);
	});
});

describe('report panel: rendering', () => {
	it('scalar: a stat card with its change', () => {
		render(ReportPanel, { title: 'بازدیدکنندگان', caption: 'از ۴ آذر تا ۱۷ آذر', data: SCALAR });
		expect(screen.getByRole('heading', { name: 'بازدیدکنندگان' })).toBeInTheDocument();
		expect(screen.getByText('از ۴ آذر تا ۱۷ آذر')).toBeInTheDocument();
		expect(screen.getByText('۲٬۰۸۶')).toBeInTheDocument();
	});

	it('series: a line chart', () => {
		const { container } = render(ReportPanel, { title: 'روند', data: SERIES });
		expect(container.querySelector('[data-views="line-chart"]')).not.toBeNull();
		expect(screen.getByRole('figure', { name: /بازدید روزانه/ })).toBeInTheDocument();
	});

	it('ranking: a bar chart and a grid with every row', async () => {
		render(ReportPanel, { title: 'صفحه‌ها', data: RANKING });
		const grid = await screen.findByRole('grid', { name: 'صفحه‌ها' });
		await waitFor(() => expect(within(grid).getAllByRole('row')).toHaveLength(7));
		expect(screen.getAllByRole('figure')).toHaveLength(1);
	});

	it('empty: says why, with no chart', () => {
		render(ReportPanel, { title: 'صفحه‌ها', data: EMPTY, emptyTitle: 'هیچ', emptyText: 'از روز راه‌اندازی' });
		expect(screen.getByText('از روز راه‌اندازی')).toBeInTheDocument();
		expect(screen.queryByRole('figure')).toBeNull();
	});

	it('error: the message and a retry', async () => {
		const onretry = vi.fn();
		render(ReportPanel, { title: 'صفحه‌ها', data: null, status: 'error', error: 'قطع شد', onretry });
		expect(screen.getByText('قطع شد')).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button'));
		expect(onretry).toHaveBeenCalled();
	});

	it('loading: busy, no content yet', () => {
		const { container } = render(ReportPanel, { title: 'صفحه‌ها', data: null, status: 'loading' });
		expect(container.querySelector('section')).toHaveAttribute('aria-busy', 'true');
	});
});
