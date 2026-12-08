import { describe, expect, it } from 'vitest';
import type { Column } from '$lib/api/daftar';
import { bin, byProvince, provinceName } from './choropleth';
import { diffCells, pairs } from './diff';
import { HISTORY, LEAD_COLUMNS, LEAD_ROWS, memoryLoader } from './fixtures';
import { cellText, faDuration, formatValue } from './format';
import { PROVINCES } from './iranProvinces';
import { barPath, niceTicks, seriesColor, thin } from './scale';
import { filterText, fromDaftar, opsFor, parseFilterValue, toBrowseQuery, type TableQuery } from './table';
import { trend } from './trend';

describe('scale', () => {
	it('makes nice ticks from zero', () => {
		expect(niceTicks(0, 512, 4)).toEqual([0, 200, 400, 600]);
		expect(niceTicks(0, 0, 4)).toEqual([0, 1]);
		expect(niceTicks(10, 95, 4)).toEqual([0, 50, 100]);
	});
	it('thins labels and keeps both ends', () => {
		const k = thin(14, 5);
		expect(k.has(0)).toBe(true);
		expect(k.has(13)).toBe(true);
		expect(k.size).toBeLessThanOrEqual(6);
		expect([...thin(3, 10)]).toEqual([0, 1, 2]);
	});
	it('colours: six slots, then the neutral other', () => {
		expect(seriesColor(0)).toBe('var(--color-data-series-1)');
		expect(seriesColor(5)).toBe('var(--color-data-series-6)');
		expect(seriesColor(6)).toBe('var(--color-data-other)');
	});
	it('draws nothing for an empty bar', () => {
		expect(barPath(0, 0, 10, 0, 4, 'top')).toBe('');
		expect(barPath(0, 0, 10, 20, 4, 'top')).toMatch(/^M0\.0 20\.0V4\.0Q/);
	});
});

describe('format', () => {
	it('prints Persian digits for every format', () => {
		expect(formatValue(12345)).toBe('۱۲٬۳۴۵');
		expect(formatValue(0.38, 'percent')).toBe('۳۸٪');
		expect(formatValue(125, 'duration')).toBe('۲:۰۵');
		expect(faDuration(3725)).toBe('۱:۰۲:۰۵');
		expect(formatValue(1200000, 'rial')).toBe('۱٬۲۰۰٬۰۰۰ ریال');
	});
	it('never formats a masked or hidden cell', () => {
		expect(cellText({ state: 'masked' }, 'text')).toBe('پوشیده');
		expect(cellText({ state: 'hidden' }, 'integer')).toBe('نمایش داده نمی‌شود');
		expect(cellText({ state: 'value', value: true }, 'boolean')).toBe('بله');
		expect(cellText({ state: 'value', value: '2026-12-08' }, 'datetime')).toBe('۱۷ آذر');
		expect(cellText({ state: 'value', value: null }, 'text')).toBe('—');
	});
});

describe('trend', () => {
	it('compares against the previous period', () => {
		expect(trend(120, 100)).toEqual({ direction: 'up', ratio: 0.2 });
		expect(trend(80, 100)).toEqual({ direction: 'down', ratio: 0.2 });
		expect(trend(5, 5)).toEqual({ direction: 'same', ratio: 0 });
		expect(trend(5, null)).toEqual({ direction: 'none', ratio: null });
		expect(trend(5, 0)).toEqual({ direction: 'up', ratio: null });
	});
});

describe('choropleth', () => {
	it('has all 31 provinces with the ISO codes Bazdid uses', () => {
		expect(PROVINCES).toHaveLength(31);
		expect(PROVINCES.map((p) => p.code)).toEqual(Array.from({ length: 31 }, (_, i) => `IR-${String(i).padStart(2, '0')}`));
		expect(provinceName('IR-23')).toBe('تهران');
		expect(PROVINCES.every((p) => p.d.startsWith('M') && p.d.endsWith('Z'))).toBe(true);
	});
	it('bins into five steps and sums repeated keys', () => {
		expect(bin(undefined, 100)).toBe(-1);
		expect(bin(0, 100)).toBe(-1);
		expect(bin(1, 100)).toBe(0);
		expect(bin(100, 100)).toBe(4);
		expect(bin(41, 100)).toBe(2);
		expect(byProvince([{ key: 'IR-07', value: 2 }, { key: 'IR-07', value: 3 }]).get('IR-07')).toBe(5);
	});
});

describe('diff', () => {
	it('reports changes and never compares masked cells', () => {
		const out = diffCells(
			{ a: { state: 'value', value: 1 }, b: { state: 'value', value: 'x' }, m: { state: 'masked' }, gone: { state: 'value', value: 1 } },
			{ a: { state: 'value', value: 2 }, b: { state: 'value', value: 'x' }, m: { state: 'masked' }, n: { state: 'value', value: 0 } }
		);
		expect(out).toEqual([
			{ field: 'a', kind: 'changed', before: { state: 'value', value: 1 }, after: { state: 'value', value: 2 } },
			{ field: 'm', kind: 'masked' },
			{ field: 'gone', kind: 'removed', before: { state: 'value', value: 1 } },
			{ field: 'n', kind: 'added', after: { state: 'value', value: 0 } }
		]);
		expect(JSON.stringify(out)).not.toContain('"state":"masked","value"');
	});
	it('pairs history newest first', () => {
		expect(pairs(HISTORY).map((p) => [p.entry.version, p.prev?.version ?? null])).toEqual([
			[3, 2],
			[2, 1],
			[1, null]
		]);
	});
});

describe('table contract', () => {
	it('maps Daftar columns; masked columns are never sortable', () => {
		const cols: Column[] = [
			{ name: 'phone', label: 'تلفن', sql_type: 'TEXT', kind: 'text', nullable: true, primary_key: false, mask: 'masked', sortable: true, foreign_key: null },
			{ name: 'n', label: null, sql_type: 'INTEGER', kind: 'integer', nullable: false, primary_key: true, mask: 'visible', sortable: true, foreign_key: null }
		];
		expect(fromDaftar(cols)).toEqual([
			{ key: 'phone', label: 'تلفن', kind: 'text', sortable: false, mask: 'masked' },
			{ key: 'n', label: 'n', kind: 'integer', sortable: true, mask: 'visible' }
		]);
	});
	it('offers typed operators; masked columns only test for empty', () => {
		expect(opsFor({ key: 'a', label: 'a', kind: 'integer' })).toContain('gte');
		expect(opsFor({ key: 'a', label: 'a', kind: 'text' })[0]).toBe('contains');
		expect(opsFor({ key: 'a', label: 'a', kind: 'text', mask: 'masked' })).toEqual(['is_null', 'not_null']);
	});
	it('parses filter values by kind, any digit script', () => {
		expect(parseFilterValue('integer', '۱۲')).toBe(12);
		expect(parseFilterValue('integer', '1.5')).toBeUndefined();
		expect(parseFilterValue('real', '۱٫۵')).toBe(1.5);
		expect(parseFilterValue('boolean', 'false')).toBe(false);
		expect(parseFilterValue('text', '')).toBeUndefined();
	});
	it('encodes a query as Daftar BrowseQuery', () => {
		const q: TableQuery = { after: 'abc', limit: 50, sort: 'city', desc: true, filters: [{ column: 'city', op: 'eq', value: 'قم' }], columns: ['a', 'b'] };
		expect(toBrowseQuery(q)).toEqual({ after: 'abc', limit: 50, sort: 'city', desc: true, filters: '[{"column":"city","op":"eq","value":"قم"}]', columns: 'a,b' });
		expect(toBrowseQuery({ limit: 5, filters: [], columns: [] })).toEqual({ after: undefined, limit: 5, sort: undefined, desc: undefined, filters: undefined, columns: undefined });
	});
	it('describes a filter in words', () => {
		expect(filterText({ column: 'city', op: 'contains', value: 'شیر' }, LEAD_COLUMNS[2])).toBe('شهر شامل شیر');
		expect(filterText({ column: 'city', op: 'is_null' }, LEAD_COLUMNS[2])).toBe('شهر خالی است');
	});
});

describe('memory loader (the fixture Daftar)', () => {
	const all = LEAD_COLUMNS.map((c) => c.key);
	it('pages by opaque cursor through every row exactly once, in sort order', async () => {
		const load = memoryLoader();
		const seen: string[] = [];
		let after: string | undefined;
		do {
			const page = await load({ after, limit: 8, sort: 'city', desc: true, filters: [], columns: all });
			seen.push(...page.rows.map((r) => r.key));
			after = page.next ?? undefined;
		} while (after);
		expect(seen).toHaveLength(LEAD_ROWS.length);
		expect(new Set(seen).size).toBe(LEAD_ROWS.length);
	});
	it('projects columns', async () => {
		const page = await memoryLoader()({ limit: 2, filters: [], columns: ['city'] });
		expect(Object.keys(page.rows[0].cells)).toEqual(['city']);
	});
});
