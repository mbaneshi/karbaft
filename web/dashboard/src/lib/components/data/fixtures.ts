/**
 * Sample data for the data components' catalog fixtures: deterministic
 * (no clock, no randomness), Persian, and shaped exactly like the Bazdid and
 * Daftar contracts. Used by the gallery, the vitest suites and Playwright.
 */
import { createRawSnippet, mount, unmount } from 'svelte';
import type { Cell, Filter, HistoryEntry, Row } from '$lib/api/daftar';
import RevealCell from './RevealCell.svelte';
import type { Loader, TableColumn, TableQuery } from './table';
import type { Rank, Series, StackSeries } from './types';

// ---- days: 14 days ending 17 Azar 1405 (2026-12-08) ----
export const DAYS = Array.from({ length: 14 }, (_, i) => {
	const d = new Date(Date.UTC(2026, 10, 25 + i));
	return d.toISOString().slice(0, 10);
});
const VISITORS = [112, 98, 130, 145, 160, 121, 90, 133, 170, 188, 176, 150, 199, 214];
const VIEWS = [260, 231, 300, 342, 388, 290, 205, 310, 402, 455, 420, 361, 470, 512];

export const VISITS: Series[] = [
	{ id: 'visitors', label: 'بازدیدکننده', points: DAYS.map((x, i) => ({ x, y: VISITORS[i] })) },
	{ id: 'views', label: 'بازدید', points: DAYS.map((x, i) => ({ x, y: VIEWS[i] })) }
];
export const VISITORS_ONLY: Series[] = [VISITS[0]];

export const PAGES: Rank[] = [
	{ key: '/', label: 'صفحهٔ اصلی', value: 1840 },
	{ key: '/services', label: 'خدمات', value: 920 },
	{ key: '/blog/tax-2026', label: 'مالیات ۱۴۰۵', value: 610 },
	{ key: '/contact', label: 'تماس', value: 455 },
	{ key: '/about', label: 'دربارهٔ ما', value: 300 },
	{ key: '/pricing', label: 'تعرفه‌ها', value: 128 }
];

export const DEVICES: Rank[] = [
	{ key: 'phone', label: 'گوشی', value: 3120 },
	{ key: 'desktop', label: 'رایانه', value: 1290 },
	{ key: 'tablet', label: 'تبلت', value: 240 }
];

export const BROWSERS: Rank[] = [
	{ key: 'chrome', label: 'کروم', value: 2400 },
	{ key: 'safari', label: 'سافاری', value: 980 },
	{ key: 'firefox', label: 'فایرفاکس', value: 410 },
	{ key: 'edge', label: 'اج', value: 220 },
	{ key: 'samsung', label: 'سامسونگ', value: 180 },
	{ key: 'opera', label: 'اپرا', value: 90 },
	{ key: 'other1', label: 'یاندکس', value: 40 },
	{ key: 'other2', label: 'ویوالدی', value: 25 }
];

const WEEK = DAYS.slice(7);
export const DEVICE_DAYS: { categories: string[]; series: StackSeries[] } = {
	categories: WEEK,
	series: [
		{ id: 'phone', label: 'گوشی', values: [88, 120, 131, 120, 103, 140, 151] },
		{ id: 'desktop', label: 'رایانه', values: [38, 41, 47, 50, 40, 50, 52] },
		{ id: 'tablet', label: 'تبلت', values: [7, 9, 10, 6, 7, 9, 11] }
	]
};

/** Bazdid `PlaceRow`s summed per province; one row abroad, one unknown. */
/** Views by country (ISO 3166-1 alpha-2), for the world map. */
export const COUNTRY_VISITS: Rank[] = [
	{ key: 'IR', value: 1980 },
	{ key: 'US', value: 49 },
	{ key: 'NL', value: 27 },
	{ key: 'DE', value: 16 },
	{ key: 'AU', value: 9 },
	{ key: 'GB', value: 8 },
	{ key: 'TR', value: 8 },
	{ key: 'AE', value: 6 },
	{ key: '', value: 12 }
];

export const PLACES: Rank[] = [
	{ key: 'IR-23', value: 1450 },
	{ key: 'IR-10', value: 610 },
	{ key: 'IR-07', value: 540 },
	{ key: 'IR-09', value: 480 },
	{ key: 'IR-03', value: 260 },
	{ key: 'IR-30', value: 240 },
	{ key: 'IR-06', value: 150 },
	{ key: 'IR-02', value: 120 },
	{ key: 'IR-08', value: 95 },
	{ key: 'IR-22', value: 40 },
	{ key: 'IR-25', value: 30 },
	{ key: 'IR-11', value: 12 },
	{ key: '', value: 64 }
];

// ---- the table: a lead list, as Daftar would serve it ----
export const LEAD_COLUMNS: TableColumn[] = [
	{ key: 'name', label: 'نام', kind: 'text', sortable: false, mask: 'masked' },
	{ key: 'company', label: 'شرکت', kind: 'text', sortable: true, mask: 'visible' },
	{ key: 'city', label: 'شهر', kind: 'text', sortable: true, mask: 'visible' },
	{ key: 'amount', label: 'مبلغ (ریال)', kind: 'integer', sortable: true, mask: 'visible' },
	{ key: 'created', label: 'تاریخ', kind: 'datetime', sortable: true, mask: 'visible' },
	{ key: 'won', label: 'قرارداد', kind: 'boolean', sortable: true, mask: 'visible' },
	{ key: 'phone', label: 'تلفن', kind: 'text', sortable: false, mask: 'masked' },
	{ key: 'token', label: 'توکن', kind: 'text', sortable: false, mask: 'hidden' }
];

const COMPANIES = ['آرین سازه', 'نوآوران پارس', 'کیمیا طب', 'دفتر حقوقی عدل', 'رایان داده', 'گلستان فرش', 'مهرآوا', 'پیشگامان', 'سپهر نو', 'آوای مهر', 'بهار نارنج', 'تک‌نگار'];
const CITIES = ['تهران', 'اصفهان', 'شیراز', 'تبریز', 'مشهد', 'کرج'];

export const LEAD_ROWS: Row[] = Array.from({ length: 23 }, (_, i) => {
	const cells: Record<string, Cell> = {
		name: { state: 'masked' },
		company: { state: 'value', value: COMPANIES[i % COMPANIES.length] + (i >= COMPANIES.length ? ' ۲' : '') },
		city: { state: 'value', value: i === 5 ? null : CITIES[i % CITIES.length] },
		amount: { state: 'value', value: ((i * 7919) % 97) * 1_500_000 + 2_000_000 },
		created: { state: 'value', value: DAYS[i % DAYS.length] },
		won: { state: 'value', value: i % 3 === 0 },
		phone: { state: 'masked' },
		token: { state: 'hidden' }
	};
	return { key: String(101 + i), version: 1 + (i % 4), cells };
});

/** The secret values behind masked cells, only for the reveal fixture. */
const SECRET: Record<string, (key: string) => string> = {
	name: (k) => `مشتری ${k}`,
	phone: (k) => `۰۹۱۲۰۰۰${k}`
};

const enc = (v: unknown) =>
	btoa(String.fromCharCode(...new TextEncoder().encode(JSON.stringify(v))))
		.replace(/\+/g, '-')
		.replace(/\//g, '_')
		.replace(/=+$/, '');
const dec = (s: string) =>
	JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0))));

function matches(r: Row, f: Filter): boolean {
	const c = r.cells[f.column];
	const v = c?.state === 'value' ? c.value : undefined;
	switch (f.op) {
		case 'is_null':
			return c?.state === 'value' && v === null;
		case 'not_null':
			return !(c?.state === 'value' && v === null);
		case 'contains':
			return typeof v === 'string' && v.includes(String(f.value));
		case 'eq':
			return v === f.value;
		case 'ne':
			return v !== f.value;
		case 'lt':
			return (v as number) < (f.value as number);
		case 'lte':
			return (v as number) <= (f.value as number);
		case 'gt':
			return (v as number) > (f.value as number);
		case 'gte':
			return (v as number) >= (f.value as number);
	}
}

/**
 * An in-memory Daftar: keyset paging with an opaque base64url `[sortValue, key]`
 * cursor, sort, typed filters, and column projection (cells outside `columns`
 * are dropped, as the server does).
 */
export function memoryLoader(rows: Row[] = LEAD_ROWS, log?: TableQuery[]): Loader {
	return async (q) => {
		log?.push(structuredClone(q));
		const val = (r: Row) => {
			const c = q.sort ? r.cells[q.sort] : undefined;
			return c?.state === 'value' ? c.value : null;
		};
		const cmp = (a: Row, b: Row) => {
			const va = val(a) as string | number | null;
			const vb = val(b) as string | number | null;
			const by = va === vb ? 0 : va === null ? -1 : vb === null ? 1 : va < vb ? -1 : 1;
			return (q.desc ? -by : by) || Number(a.key) - Number(b.key);
		};
		let list = rows.filter((r) => q.filters.every((f) => matches(r, f))).sort(cmp);
		if (q.after) {
			const [sv, key] = dec(q.after);
			const pivot = { key, cells: q.sort ? { [q.sort]: { state: 'value', value: sv } } : {} } as Row;
			list = list.filter((r) => cmp(r, pivot) > 0);
		}
		const pageRows = list.slice(0, q.limit).map((r) => ({
			...r,
			cells: Object.fromEntries(Object.entries(r.cells).filter(([k]) => q.columns.includes(k)))
		}));
		const last = pageRows[pageRows.length - 1];
		const next = list.length > q.limit && last ? enc([val(rows.find((r) => r.key === last.key)!), last.key]) : null;
		return { rows: pageRows, next };
	};
}

export const loading: Loader = () => new Promise(() => {});
export const failing: Loader = async () => {
	throw new Error('ارتباط با سرور برقرار نشد.');
};
export const emptyLoader: Loader = async () => ({ rows: [], next: null });

/** The reveal slot as a snippet, backed by `RevealCell` and a fake reveal call. */
export const revealSlot = createRawSnippet<[{ row: Row; column: TableColumn }]>((ctx) => ({
	render: () => '<span class="reveal-slot"></span>',
	setup(el) {
		const { row, column } = ctx();
		const c = mount(RevealCell, {
			target: el,
			props: {
				label: column.label,
				kind: column.kind,
				reveal: async () => SECRET[column.key]?.(row.key) ?? ''
			}
		});
		return () => void unmount(c);
	}
}));

// ---- row history ----
export const HISTORY: HistoryEntry[] = [
	{
		version: 1,
		at: '2026-11-28T10:15:00+03:30',
		actor: 'admin',
		event: 'created',
		event_seq: 410,
		cells: {
			company: { state: 'value', value: 'آرین سازه' },
			city: { state: 'value', value: 'تهران' },
			amount: { state: 'value', value: 12000000 },
			won: { state: 'value', value: false },
			name: { state: 'masked' },
			meta: { state: 'value', value: { source: 'form', utm: { campaign: 'paeez' } } }
		}
	},
	{
		version: 2,
		at: '2026-12-02T16:40:00+03:30',
		actor: 'agent:assistant',
		event: 'updated',
		event_seq: 455,
		cells: {
			company: { state: 'value', value: 'آرین سازه' },
			city: { state: 'value', value: 'کرج' },
			amount: { state: 'value', value: 18500000 },
			won: { state: 'value', value: false },
			name: { state: 'masked' },
			meta: { state: 'value', value: { source: 'form', utm: { campaign: 'paeez' }, tags: ['vip'] } }
		}
	},
	{
		version: 3,
		at: '2026-12-08T09:05:00+03:30',
		actor: 'admin',
		event: 'updated',
		event_seq: 502,
		cells: {
			company: { state: 'value', value: 'آرین سازه' },
			city: { state: 'value', value: 'کرج' },
			amount: { state: 'value', value: 18500000 },
			won: { state: 'value', value: true },
			name: { state: 'masked' },
			meta: { state: 'value', value: { source: 'form', utm: { campaign: 'paeez' }, tags: ['vip'] } }
		}
	}
];

export const HISTORY_COLUMNS = {
	company: { label: 'شرکت', kind: 'text' as const },
	city: { label: 'شهر', kind: 'text' as const },
	amount: { label: 'مبلغ (ریال)', kind: 'integer' as const },
	won: { label: 'قرارداد', kind: 'boolean' as const },
	name: { label: 'نام', kind: 'text' as const },
	meta: { label: 'فراداده', kind: 'json' as const }
};

export const SAMPLE_JSON = {
	id: 101,
	name: 'آرین سازه',
	active: true,
	score: 4.5,
	tags: ['vip', 'b2b'],
	address: { city: 'تهران', street: null },
	history: []
};
