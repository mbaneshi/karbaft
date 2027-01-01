import { faDigits } from './components/digits';
import { DATE_TAG, LATIN } from './i18n';

/** Persian users read Jalali dates in Persian digits; English users read Gregorian ones. */
const TAG = DATE_TAG;

const fmt = new Intl.DateTimeFormat(TAG, { dateStyle: 'medium', timeStyle: 'short' });

/** Jalali date-time for an ISO timestamp; empty when absent or unparseable. */
export function jalali(iso?: string): string {
	if (!iso) return '';
	const d = new Date(iso);
	return Number.isNaN(d.getTime()) ? '' : fmt.format(d);
}

const dateFmt = new Intl.DateTimeFormat(TAG, { dateStyle: 'medium' });

/** The date alone of an ISO timestamp; empty when absent or unparseable. */
export function jalaliDate(iso?: string): string {
	if (!iso) return '';
	const d = new Date(iso);
	return Number.isNaN(d.getTime()) ? '' : dateFmt.format(d);
}

const dayFmt = new Intl.DateTimeFormat(TAG, {
	month: 'short',
	day: 'numeric',
	timeZone: 'UTC'
});

const wordsFmt = new Intl.DateTimeFormat(TAG, { ...(LATIN ? { month: 'short', year: 'numeric' } : { weekday: 'long', month: 'long' }), day: 'numeric', timeZone: 'UTC' });

/**
 * A `YYYY-MM-DD` day in words, «شنبه ۱۹ دی», as the program writes it; a
 * language with the Gregorian calendar says the year. Empty when malformed.
 */
export function dayInWords(day: string): string {
	const d = new Date(`${day}T12:00:00Z`);
	if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || Number.isNaN(d.getTime())) return '';
	if (LATIN) return wordsFmt.format(d);
	const part = (type: string) => wordsFmt.formatToParts(d).find((p) => p.type === type)?.value ?? '';
	return `${part('weekday')} ${part('day')} ${part('month')}`;
}

/** Short Jalali label for a `YYYY-MM-DD` calendar day; empty when malformed. */
export function jalaliDay(day: string): string {
	if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) return '';
	const d = new Date(`${day}T12:00:00Z`);
	return Number.isNaN(d.getTime()) ? '' : dayFmt.format(d);
}

const MONTHS_FA = ['فروردین', 'اردیبهشت', 'خرداد', 'تیر', 'مرداد', 'شهریور', 'مهر', 'آبان', 'آذر', 'دی', 'بهمن', 'اسفند'];
const MONTHS_EN = ['Farvardin', 'Ordibehesht', 'Khordad', 'Tir', 'Mordad', 'Shahrivar', 'Mehr', 'Aban', 'Azar', 'Dey', 'Bahman', 'Esfand'];

/** A Jalali month `YYYY-MM` in words, «دی ۱۴۰۵»; anything else as it is. */
export function jalaliMonth(value: string): string {
	const [, y, m] = /^(\d{4})-(0[1-9]|1[0-2])$/.exec(value) ?? [];
	return y ? `${(LATIN ? MONTHS_EN : MONTHS_FA)[Number(m) - 1]} ${faDigits(y)}` : value;
}

/** Gregorian to Jalali (the arithmetic algorithm of the server's `to_jalali`, valid for 1-3000 AD). */
export function toJalali(gy: number, gm: number, gd: number): [number, number, number] {
	const GDM = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
	const gy2 = gm > 2 ? gy + 1 : gy;
	let days =
		355666 +
		365 * gy +
		Math.floor((gy2 + 3) / 4) -
		Math.floor((gy2 + 99) / 100) +
		Math.floor((gy2 + 399) / 400) +
		gd +
		GDM[gm - 1];
	let jy = -1595 + 33 * Math.floor(days / 12053);
	days %= 12053;
	jy += 4 * Math.floor(days / 1461);
	days %= 1461;
	if (days > 365) {
		jy += Math.floor((days - 1) / 365);
		days = (days - 1) % 365;
	}
	return days < 186
		? [jy, 1 + Math.floor(days / 31), 1 + (days % 31)]
		: [jy, 7 + Math.floor((days - 186) / 30), 1 + ((days - 186) % 30)];
}

/** Jalali to Gregorian, the exact inverse of {@link toJalali}. */
export function fromJalali(jy: number, jm: number, jd: number): [number, number, number] {
	const y = jy + 1595;
	let days =
		-355668 +
		365 * y +
		Math.floor(y / 33) * 8 +
		Math.floor(((y % 33) + 3) / 4) +
		jd +
		(jm < 7 ? (jm - 1) * 31 : (jm - 7) * 30 + 186);
	let gy = 400 * Math.floor(days / 146097);
	days %= 146097;
	if (days > 36524) {
		days -= 1;
		gy += 100 * Math.floor(days / 36524);
		days %= 36524;
		if (days >= 365) days += 1;
	}
	gy += 4 * Math.floor(days / 1461);
	days %= 1461;
	if (days > 365) {
		gy += Math.floor((days - 1) / 365);
		days = (days - 1) % 365;
	}
	let gd = days + 1;
	const leap = (gy % 4 === 0 && gy % 100 !== 0) || gy % 400 === 0;
	const sal = [0, 31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
	let gm = 0;
	while (gm < 13 && gd > sal[gm]) {
		gd -= sal[gm];
		gm++;
	}
	return [gy, gm, gd];
}

/** Days in a Jalali month (Esfand has 30 in a leap year). */
export function jalaliMonthLength(jy: number, jm: number): number {
	if (jm <= 6) return 31;
	if (jm <= 11) return 30;
	const [gy, gm, gd] = fromJalali(jy, 12, 30);
	const [ry, rm, rd] = toJalali(gy, gm, gd);
	return ry === jy && rm === 12 && rd === 30 ? 30 : 29;
}
