import { afterEach, describe, expect, it, vi } from 'vitest';
import { closedHere } from './menu';
import { MONEY } from '$lib/messages/money';
import { isForeign, majorText, ownCurrency, parseMajor, showAmount, unitLabel } from './money';

describe('the site currency on the dashboard', () => {
	it('knows when a screen is closed', () => {
		expect(closedHere('EUR', '/wallet')).toBe(true);
		expect(closedHere('EUR', '/plans/pro')).toBe(true);
		expect(closedHere('EUR', '/charges')).toBe(true);
		expect(closedHere('EUR', '/shop')).toBe(false);
		expect(closedHere('IRR', '/wallet')).toBe(false);
		// Not known yet: nothing is closed by guessing.
		expect(closedHere('', '/wallet')).toBe(false);
		expect(closedHere(undefined, '/wallet')).toBe(false);
		expect(isForeign('')).toBe(false);
	});

	it('names the unit only when the currency is known', () => {
		expect(unitLabel('')).toBe('');
		expect(unitLabel(undefined)).toBe('');
		expect(unitLabel('EUR')).toBe('€');
		expect(unitLabel('AED')).toBe('AED');
		expect(unitLabel('IRR')).not.toBe('');
	});

	it('shows minor units as major units', () => {
		expect(majorText(1999, 'EUR')).toBe('19.99');
		expect(majorText(5, 'EUR')).toBe('0.05');
		expect(majorText(-50, 'EUR')).toBe('-0.50');
		expect(majorText(1500000, 'IRR')).toBe('1500000');
	});

	it('reads a typed price the way the server does', () => {
		const eur: [string, number | null][] = [
			['19,99', 1999],
			['19.99', 1999],
			['۱۹٫۹۹', 1999],
			['19,5', 1950],
			['19', 1900],
			['1.234,56', 123456],
			['1,234.56', 123456],
			['1 234', 123400],
			['1,234', 123400],
			['0,05', 5],
			['19,999', 1999900],
			['19,', 1900],
			['', null],
			['abc', null],
			['-5', null],
			['1234567890123456', null]
		];
		for (const [typed, cents] of eur) expect(parseMajor(typed, 'EUR'), typed).toBe(cents);
		expect(parseMajor('1500', 'IRR')).toBe(1500);
		expect(parseMajor('15,5', 'IRR')).toBe(155);
	});

	it('an order is shown in the currency it states, never the site\'s', () => {
		expect(ownCurrency({})).toBe('IRR');
		expect(ownCurrency({ currency: '' })).toBe('IRR');
		expect(ownCurrency({ currency: 'EUR' })).toBe('EUR');
	});

	it('writes an amount as a person reads it, and as unknown while the currency is', () => {
		expect(showAmount(2_600_000, 'IRR')).toContain('۲۶۰٬۰۰۰');
		expect(showAmount(2_600_000, 'IRR')).toContain('تومان');
		expect(showAmount(2_600_000, 'IRR', 'rial')).toContain('ریال');
		const euro = showAmount(1999, 'EUR');
		expect(euro).toContain('€');
		expect(euro).not.toContain('تومان');
		expect(euro).not.toContain('ریال');
		// Not known yet: no unit, and no number either, which would be read in some unit.
		for (const code of [undefined, '']) {
			expect(showAmount(1999, code)).toBe(MONEY.unknown);
			expect(showAmount(1999, code)).not.toMatch(/[0-9۰-۹]/);
		}
	});
});

describe('on a Portuguese dashboard', () => {
	afterEach(() => {
		localStorage.removeItem('karb.dashboard.lang');
		vi.resetModules();
	});

	it('writes a euro amount in the language\'s own separators, with no Persian digit or mark', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		const { showAmount, unitLabel } = await import('./money');
		const text = showAmount(123456, 'EUR');
		expect(text).not.toMatch(/[\u0600-\u06ff]/);
		expect(text).toMatch(/1\D?234,56/);
		expect(text).toContain('€');
		// The unit and the closed-screen sentence are Portuguese too, never Persian or English.
		expect(unitLabel('IRR')).toBe('rial');
		const { MONEY } = await import('$lib/messages/money');
		expect(MONEY.closed).not.toMatch(/[\u0600-\u06ff]/);
		expect(MONEY.closed).toContain('ecrã');
	});
});

describe('an amount below zero in Persian', () => {
	// Persian writes a negative with a hidden left-to-right mark first: a cell that takes its direction from its
	// first letter turned round, and read the unit before the number.
	it.each(['toman', 'rial'] as const)('keeps the direction of its words (%s)', (style) => {
		const text = showAmount(-5_000_000, 'IRR', style);
		const first = /[\u200e\u200f\p{L}]/u.exec(text)![0];
		expect(first).toMatch(/[\u200f؀-ۿ]/);
		expect(text).toContain('−');
		expect(showAmount(5_000_000, 'IRR', style)).not.toMatch(/[\u200e\u200f]/);
	});
});
