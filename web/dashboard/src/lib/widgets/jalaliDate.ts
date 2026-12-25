import { LOCALE } from '$lib/i18n';
import { fromJalali, jalaliMonthLength, toJalali } from '$lib/jalali';

const EN = LOCALE === 'en';

/** Days in a month of the calendar the fields show: Jalali, or Gregorian in English. */
export function monthLength(y: number, m: number): number {
	return EN ? new Date(Date.UTC(y, m, 0)).getUTCDate() : jalaliMonthLength(y, m);
}

/** This year in that calendar. */
export function thisYear(now = new Date()): number {
	return EN ? now.getFullYear() : toJalali(now.getFullYear(), now.getMonth() + 1, now.getDate())[0];
}

/** The ISO `YYYY-MM-DD` of a picked date; a day past the month's end is clamped to its last day. */
export function isoFromParts(y: number, m: number, d: number): string {
	const day = Math.min(d, monthLength(y, m));
	const [gy, gm, gd] = EN ? [y, m, day] : fromJalali(y, m, day);
	return `${gy}-${String(gm).padStart(2, '0')}-${String(gd).padStart(2, '0')}`;
}

/** The shown parts of an ISO day; null when empty or malformed. */
export function partsOf(iso: string | null | undefined): [number, number, number] | null {
	const m = iso?.match(/^(\d{4})-(\d{2})-(\d{2})$/);
	if (!m) return null;
	const iso3: [number, number, number] = [Number(m[1]), Number(m[2]), Number(m[3])];
	return EN ? iso3 : toJalali(...iso3);
}
