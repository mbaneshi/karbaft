import { describe, expect, it } from 'vitest';
import { faDigits, latinDigits, parseNumber } from './digits';
import { column, formatJ, formatJLong, fromIso, monthGrid, monthTitle, toIso } from './jalaliCalendar';
import { ICONS } from './icons';
import { routeMenus, buildMenu } from '$lib/menu';

describe('digits', () => {
	it('converts between scripts', () => {
		expect(faDigits(1405)).toBe('۱۴۰۵');
		expect(faDigits('0.9.0')).toBe('۰.۹.۰');
		expect(latinDigits('۱۲٬۳۴۵٫۵')).toBe('12345.5');
		expect(latinDigits('٤٢')).toBe('42');
	});

	it('parses what people type', () => {
		expect(parseNumber(' ۱۲ ')).toBe(12);
		expect(parseNumber('-3.5')).toBe(-3.5);
		expect(parseNumber('')).toBeNull();
		expect(parseNumber('12a')).toBeNull();
	});
});

describe('Jalali calendar arithmetic', () => {
	it('round-trips Gregorian days', () => {
		const d = fromIso('2026-12-08')!;
		expect([d.year, d.month, d.day]).toEqual([1405, 9, 17]);
		expect(toIso(d)).toBe('2026-12-08');
		expect(fromIso('2026-13-40')).toBeNull();
		expect(fromIso('nope')).toBeNull();
	});

	it('formats in Persian', () => {
		const d = fromIso('2026-03-21')!; // Nowruz 1405
		expect(formatJ(d)).toBe('۱ فروردین ۱۴۰۵');
		expect(formatJLong(d)).toBe('شنبه ۱ فروردین ۱۴۰۵');
		expect(monthTitle(1405, 12)).toBe('اسفند ۱۴۰۵');
	});

	it('lays a month out in Saturday-first weeks', () => {
		expect(column(fromIso('2026-12-05')!)).toBe(0); // a Saturday
		expect(column(fromIso('2026-12-11')!)).toBe(6); // a Friday
		const weeks = monthGrid(1405, 9); // 1 Azar 1405 is Sunday 22 Nov 2026
		expect(weeks[0][0]).toBeNull();
		expect(weeks[0][1]?.day).toBe(1);
		expect(weeks.flat().filter(Boolean)).toHaveLength(30);
		expect(weeks.every((w) => w.length === 7)).toBe(true);
	});

	it('knows leap Esfand', () => {
		expect(monthGrid(1403, 12).flat().filter(Boolean)).toHaveLength(30); // 1403 is leap
		expect(monthGrid(1404, 12).flat().filter(Boolean)).toHaveLength(29);
	});
});

describe('icons', () => {
	it('cover every icon the menu registry names', () => {
		const ctx = {
			groups: [{ group: 'site', label: 's' }],
			entities: [{ type: 'p', label: 'p', label_plural: 'ps' }],
			perms: ['*:*']
		} as Parameters<typeof buildMenu>[1];
		for (const e of buildMenu(routeMenus, ctx)) if (e.icon) expect(ICONS, e.href).toHaveProperty(e.icon);
	});
});
