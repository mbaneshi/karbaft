import { afterEach, describe, expect, it, vi } from 'vitest';

afterEach(() => {
	localStorage.clear();
	vi.resetModules();
});

/** The modules read their language once, so each case loads them afresh. */
async function english() {
	localStorage.setItem('karb.dashboard.lang', 'en');
	vi.resetModules();
}

describe('an English dashboard', () => {
	it('picks dates in the Gregorian calendar, Monday first', async () => {
		await english();
		const cal = await import('./components/jalaliCalendar');
		const day = cal.fromIso('2026-12-24')!;
		expect(cal.formatJLong(day)).toBe('Thursday 24 December 2026');
		expect(cal.toIso(day)).toBe('2026-12-24');
		expect(cal.monthGrid(2027, 2).flat().filter(Boolean)).toHaveLength(28);

		const parts = await import('./widgets/jalaliDate');
		expect(parts.partsOf('2026-12-24')).toEqual([2026, 12, 24]);
		expect(parts.isoFromParts(2027, 2, 31)).toBe('2027-02-28');
	});

	it('says in its own language that the server could not be reached', async () => {
		await english();
		expect((await import('./api/core')).NETWORK_ERROR).toBe('The server could not be reached.');
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		expect((await import('./api/core')).NETWORK_ERROR).toBe('Não foi possível contactar o servidor.');
		localStorage.setItem('karb.dashboard.lang', 'fa');
		vi.resetModules();
		expect((await import('./api/core')).NETWORK_ERROR).toBe('اتصال به سرور برقرار نشد.');
	});

	it('says money in Latin digits', async () => {
		await english();
		const { formatValue } = await import('./components/data/format');
		expect(formatValue(1500000, 'rial')).toBe('1,500,000 rials');
		expect(formatValue(12)).toBe('12');
	});

	it("says the server's default provider word in English and keeps the owner's", async () => {
		await english();
		const { APPT } = await import('../routes/appointments/messages');
		expect(APPT.words('پزشک').provider).toBe('doctor');
		expect(APPT.words('آرایشگر').provider).toBe('آرایشگر');
	});
});
