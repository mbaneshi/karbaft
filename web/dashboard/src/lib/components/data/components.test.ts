import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { CATALOG, fixtureView } from '../catalog';
import DataTable from './DataTable.svelte';
import HistoryDiff from './HistoryDiff.svelte';
import IranMap from './IranMap.svelte';
import JsonView from './JsonView.svelte';
import LineChart from './LineChart.svelte';
import DonutChart from './DonutChart.svelte';
import StatCard from './StatCard.svelte';
import { BROWSERS, emptyLoader, HISTORY, HISTORY_COLUMNS, LEAD_COLUMNS, memoryLoader, PLACES, revealSlot, VISITS } from './fixtures';
import type { Loader, TableQuery } from './table';

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const rowsOf = (g: HTMLElement) => within(g).getAllByRole('row').slice(1);

describe('catalog descriptions', () => {
	it('every entry is complete and unique', () => {
		const ids = CATALOG.map((e) => e.id);
		expect(new Set(ids).size).toBe(ids.length);
		for (const e of CATALOG) {
			expect(e.id).toMatch(/^[a-z][a-z0-9-]*$/);
			expect(e.version).toMatch(/^\d+\.\d+\.\d+$/);
			expect(e.fixtures.length, e.id).toBeGreaterThan(0);
			expect(e.phone.length, e.id).toBeGreaterThan(0);
			expect(new Set(e.fixtures.map((f) => f.id)).size).toBe(e.fixtures.length);
		}
		expect(ids).toEqual(
			expect.arrayContaining(['data-table', 'line-chart', 'bar-chart', 'stacked-bar-chart', 'donut-chart', 'sparkline', 'stat-card', 'iran-map', 'json-view', 'history-diff'])
		);
	});

	it('every fixture renders', () => {
		for (const e of CATALOG)
			for (const f of e.fixtures) {
				const { unmount } = render(fixtureView(e, f), { props: f.props }); // the story when there is one, as the gallery
				unmount();
			}
	});
});

describe('DataTable', () => {
	function setup(extra: Record<string, unknown> = {}, load: Loader = memoryLoader()) {
		const calls: TableQuery[] = [];
		const spy: Loader = (q) => {
			calls.push(structuredClone(q));
			return load(q);
		};
		render(DataTable, { label: 'سرنخ‌ها', columns: LEAD_COLUMNS, load: spy, pageSize: 8, ...extra });
		return calls;
	}

	it('loads the first page, masks personal cells and keeps hidden columns out', async () => {
		const calls = setup();
		const g = screen.getByRole('grid', { name: 'سرنخ‌ها' });
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		expect(calls[0]).toMatchObject({ after: undefined, limit: 8, filters: [] });
		expect(calls[0].columns).not.toContain('token');
		expect(within(g).getAllByText('دادهٔ شخصی، پوشیده').length).toBe(16);
		expect(g.textContent).not.toContain('مشتری');
	});

	it('passes the opaque cursor back untouched and replays it going back', async () => {
		const calls = setup();
		const g = screen.getByRole('grid');
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ بعد' }));
		await waitFor(() => expect(calls).toHaveLength(2));
		const cursor = calls[1].after;
		expect(cursor).toMatch(/^[A-Za-z0-9_-]+$/);
		await waitFor(() => expect(screen.getByText('صفحهٔ ۲')).toBeInTheDocument());
		await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ بعد' }));
		await waitFor(() => expect(calls).toHaveLength(3));
		await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ قبل' }));
		await waitFor(() => expect(calls).toHaveLength(4));
		expect(calls[3].after).toBe(cursor);
	});

	it('sorting cycles asc → desc → none and restarts at page one', async () => {
		const calls = setup();
		const g = screen.getByRole('grid');
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ بعد' }));
		await waitFor(() => expect(calls).toHaveLength(2));
		const sortBtn = screen.getByRole('button', { name: 'شهر' });
		await fireEvent.click(sortBtn);
		await waitFor(() => expect(calls.at(-1)).toMatchObject({ sort: 'city', desc: false, after: undefined }));
		expect(sortBtn.closest('th')).toHaveAttribute('aria-sort', 'ascending');
		await fireEvent.click(sortBtn);
		await waitFor(() => expect(calls.at(-1)).toMatchObject({ sort: 'city', desc: true }));
		await fireEvent.click(sortBtn);
		await waitFor(() => expect(calls.at(-1)?.sort).toBeUndefined());
		// masked columns have no sort button
		expect(screen.queryByRole('button', { name: 'تلفن' })).toBeNull();
	});

	it('filter chips are typed and removable', async () => {
		const calls = setup({ filters: [{ column: 'amount', op: 'gt', value: 50000000 }] });
		await waitFor(() => expect(calls).toHaveLength(1));
		expect(calls[0].filters).toEqual([{ column: 'amount', op: 'gt', value: 50000000 }]);
		const remove = screen.getByRole('button', { name: 'حذف فیلتر مبلغ (ریال) بیشتر از ۵۰٬۰۰۰٬۰۰۰' });
		await fireEvent.click(remove);
		await waitFor(() => expect(calls.at(-1)?.filters).toEqual([]));
	});

	it('selects rows by key and the whole page', async () => {
		setup({ selectable: true });
		const g = screen.getByRole('grid');
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		await fireEvent.click(within(g).getAllByRole('checkbox', { name: /^انتخاب ردیف/ })[0]);
		expect(rowsOf(g)[0]).toHaveAttribute('aria-selected', 'true');
		expect(screen.getByText('۱ ردیف انتخاب شده')).toBeInTheDocument();
		await fireEvent.click(within(g).getByRole('checkbox', { name: 'انتخاب همهٔ ردیف‌های این صفحه' }));
		expect(screen.getByText('۸ ردیف انتخاب شده')).toBeInTheDocument();
	});

	it('renders the reveal slot only in masked cells', async () => {
		setup({ reveal: revealSlot });
		const g = screen.getByRole('grid');
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		expect(within(g).getAllByRole('button', { name: 'نمایش تلفن' })).toHaveLength(8);
		await fireEvent.click(within(g).getAllByRole('button', { name: 'نمایش تلفن' })[0]);
		await waitFor(() => expect(g.textContent).toContain('۰۹۱۲۰۰۰101'));
	});

	it('shows empty and error states; retry reloads the same page', async () => {
		setup({}, emptyLoader);
		await waitFor(() => expect(screen.getByText('ردیفی پیدا نشد')).toBeInTheDocument());

		document.body.innerHTML = '';
		const failing = vi.fn<Loader>().mockRejectedValueOnce(new Error('قطع شد')).mockImplementation(memoryLoader());
		render(DataTable, { label: 'x', columns: LEAD_COLUMNS, load: failing, pageSize: 8 });
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('قطع شد'));
		await fireEvent.click(screen.getByRole('button', { name: 'تلاش دوباره' }));
		await waitFor(() => expect(rowsOf(screen.getByRole('grid'))).toHaveLength(8));
		expect(failing).toHaveBeenCalledTimes(2);
	});

	it('keyboard: one tab stop, RTL arrows, Enter opens the row', async () => {
		const onrowopen = vi.fn();
		setup({ onrowopen });
		const g = screen.getByRole('grid');
		g.setAttribute('dir', 'rtl');
		await waitFor(() => expect(rowsOf(g)).toHaveLength(8));
		expect(g.querySelectorAll('[tabindex="0"]')).toHaveLength(1);
		const start = g.querySelector<HTMLElement>('[data-r="0"][data-c="0"]')!;
		start.focus();
		await fireEvent.keyDown(start, { key: 'ArrowDown' });
		expect(document.activeElement).toBe(g.querySelector('[data-r="1"][data-c="0"]'));
		await fireEvent.keyDown(document.activeElement!, { key: 'ArrowLeft' }); // RTL: next column
		const company = g.querySelector<HTMLElement>('[data-r="1"][data-c="1"]')!;
		expect(document.activeElement).toBe(company);
		expect(g.querySelectorAll('[tabindex="0"]')).toHaveLength(1);
		await fireEvent.keyDown(company, { key: 'Enter' });
		expect(onrowopen).toHaveBeenCalledWith(expect.objectContaining({ key: '101' }));
		await fireEvent.keyDown(company, { key: 'End', ctrlKey: true });
		expect(document.activeElement).toBe(g.querySelector('[data-r="8"][data-c="6"]'));
	});
});

describe('charts', () => {
	it('line chart: title/desc, keyboard announcement, table fallback', async () => {
		render(LineChart, { title: 'بازدید روزانه', series: VISITS });
		expect(screen.getByRole('img', { name: /بازدید روزانه/ })).toBeInTheDocument();
		const plot = screen.getByRole('group', { name: /بازدید روزانه/ });
		plot.setAttribute('dir', 'rtl');
		await fireEvent.keyDown(plot, { key: 'ArrowLeft' });
		expect(document.getElementById(plot.getAttribute('aria-describedby')!)).toHaveTextContent('۴ آذر: بازدیدکننده ۱۱۲، بازدید ۲۶۰');
		await fireEvent.keyDown(plot, { key: 'End' });
		expect(document.getElementById(plot.getAttribute('aria-describedby')!)).toHaveTextContent('بازدیدکننده ۲۱۴');
		const toggle = screen.getByRole('button', { name: 'نمایش جدول داده' });
		await fireEvent.click(toggle);
		expect(toggle).toHaveAttribute('aria-expanded', 'true');
		expect(within(screen.getByRole('table')).getAllByRole('row')).toHaveLength(15);
	});

	it('donut folds past five parts into «سایر»', () => {
		render(DonutChart, { title: 'مرورگرها', data: BROWSERS });
		expect(screen.getByText('سایر')).toBeInTheDocument();
		expect(document.querySelectorAll('path.slice')).toHaveLength(6);
	});

	it('stat card states the change in words', () => {
		render(StatCard, { label: 'نرخ پرش', value: 0.38, previous: 0.4, format: 'percent', better: 'down' });
		expect(screen.getByText('۵٪ کمتر از دورهٔ قبل')).toBeInTheDocument();
		expect(document.querySelector('.badge')).toHaveClass('success');
	});

	it('iran map shades provinces and lists unknown places only in the table', async () => {
		render(IranMap, { title: 'بازدیدکنندگان', data: PLACES });
		expect(document.querySelector('path[data-code="IR-23"]')).toHaveAttribute('data-step', '4');
		expect(document.querySelector('path[data-code="IR-24"]')).toHaveAttribute('data-step', '-1');
		await fireEvent.click(screen.getByRole('button', { name: 'نمایش جدول داده' }));
		expect(screen.getByRole('table')).toHaveTextContent('نامعلوم');
	});
});

describe('json and history', () => {
	it('json view keeps code LTR and collapses branches', () => {
		render(JsonView, { value: { a: [1, 2], b: { c: null } }, open: 1 });
		const tree = screen.getByRole('group', { name: 'دادهٔ JSON' });
		expect(tree).toHaveAttribute('dir', 'ltr');
		expect(tree.querySelectorAll('details')).toHaveLength(3);
		expect(tree.querySelectorAll('details[open]')).toHaveLength(1);
	});

	it('history shows changes newest first and names masked fields without values', () => {
		render(HistoryDiff, { items: HISTORY, columns: HISTORY_COLUMNS });
		const versions = screen.getAllByRole('article');
		expect(versions).toHaveLength(3);
		expect(versions[0]).toHaveTextContent('نسخهٔ ۳');
		expect(within(versions[0]).getByRole('row', { name: /قرارداد/ })).toHaveTextContent('خیر');
		expect(versions[0]).toHaveTextContent('پوشیده: نام');
		expect(versions[0]).toHaveTextContent('۴ فیلد بدون تغییر');
		expect(within(versions[2]).getAllByRole('row')).toHaveLength(6); // header + 5 visible fields
	});
});
