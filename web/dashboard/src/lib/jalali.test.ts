import { describe, expect, it, vi } from 'vitest';
import { fromJalali, jalaliMonth, jalaliMonthLength, toJalali } from './jalali';

const PAIRS: [[number, number, number], [number, number, number]][] = [
	[[2024, 3, 20], [1403, 1, 1]],
	[[2026, 12, 7], [1405, 9, 16]],
	[[2025, 3, 20], [1403, 12, 30]],
	[[2025, 3, 21], [1404, 1, 1]],
	[[2026, 12, 12], [1405, 9, 21]]
];

describe('Jalali arithmetic', () => {
	it('converts known days both ways', () => {
		for (const [g, j] of PAIRS) {
			expect(toJalali(...g)).toEqual(j);
			expect(fromJalali(...j)).toEqual(g);
		}
	});

	it('round-trips every day of five years', () => {
		const d = new Date(Date.UTC(2023, 0, 1));
		for (let i = 0; i < 1900; i++, d.setUTCDate(d.getUTCDate() + 1)) {
			const g: [number, number, number] = [d.getUTCFullYear(), d.getUTCMonth() + 1, d.getUTCDate()];
			expect(fromJalali(...toJalali(...g))).toEqual(g);
		}
	});

	it('knows the month lengths, leap Esfand included', () => {
		expect(jalaliMonthLength(1405, 1)).toBe(31);
		expect(jalaliMonthLength(1405, 9)).toBe(30);
		expect(jalaliMonthLength(1403, 12)).toBe(30);
		expect(jalaliMonthLength(1404, 12)).toBe(29);
	});

	it('says a month in words, and anything else as it is', () => {
		expect(jalaliMonth('1405-10')).toBe('دی ۱۴۰۵');
		expect(jalaliMonth('1405-01')).toBe('فروردین ۱۴۰۵');
		for (const other of ['1405-13', '1405-00', '1405-1', '1405', '1405-10-02', 'بعداً', '']) expect(jalaliMonth(other)).toBe(other);
	});

	it('names a month in Latin letters and digits on an English dashboard', async () => {
		localStorage.setItem('karb.dashboard.lang', 'en');
		vi.resetModules();
		expect((await import('./jalali')).jalaliMonth('1405-10')).toBe('Dey 1405');
		localStorage.removeItem('karb.dashboard.lang');
	});
});
