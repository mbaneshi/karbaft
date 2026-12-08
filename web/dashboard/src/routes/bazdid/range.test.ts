import { describe, expect, it } from 'vitest';
import { fromIso } from '$lib/components/jalaliCalendar';
import { presetDays, rangeText, readRange, spanDays, writeRange } from './range';

const TODAY = fromIso('2026-12-08')!; // 17 Azar 1405

describe('bazdid range', () => {
	it('presets end today; this month starts on the 1st of the Jalali month', () => {
		expect(presetDays('today', TODAY)).toEqual({ from: '2026-12-08', to: '2026-12-08' });
		expect(presetDays('7d', TODAY)).toEqual({ from: '2026-12-02', to: '2026-12-08' });
		expect(presetDays('30d', TODAY)).toEqual({ from: '2026-11-09', to: '2026-12-08' });
		expect(presetDays('month', TODAY)).toEqual({ from: '2026-11-22', to: '2026-12-08' }); // 1 Azar
		expect(spanDays('2026-11-09', '2026-12-08')).toBe(30);
	});

	it('reads presets, custom days and compare from the query; defaults to 30 days', () => {
		const r = (s: string) => readRange(new URLSearchParams(s), TODAY);
		expect(r('')).toEqual({ choice: '30d', from: '2026-11-09', to: '2026-12-08', compare: false });
		expect(r('range=7d&compare=1')).toMatchObject({ choice: '7d', from: '2026-12-02', compare: true });
		expect(r('from=2026-12-05&to=2026-12-01')).toMatchObject({ choice: 'custom', from: '2026-12-01', to: '2026-12-05' });
		expect(r('range=bogus').choice).toBe('30d');
		expect(r('from=2026-13-40&to=2026-12-01').choice).toBe('30d');
		expect(r('from=2024-01-01&to=2026-12-01').choice).toBe('30d'); // over 366 days
	});

	it('writes the shortest query and round-trips', () => {
		expect(writeRange({ choice: '30d', from: '', to: '', compare: false })).toBe('');
		expect(writeRange({ choice: 'today', from: '', to: '', compare: true })).toBe('?range=today&compare=1');
		const custom = { choice: 'custom' as const, from: '2026-12-01', to: '2026-12-05', compare: false };
		expect(readRange(new URLSearchParams(writeRange(custom)), TODAY)).toEqual(custom);
	});

	it('says the range in Jalali words', () => {
		expect(rangeText({ from: '2026-12-08', to: '2026-12-08' })).toBe('۱۷ آذر ۱۴۰۵');
		expect(rangeText({ from: '2026-12-02', to: '2026-12-08' })).toBe('از ۱۱ آذر ۱۴۰۵ تا ۱۷ آذر ۱۴۰۵');
	});
});
