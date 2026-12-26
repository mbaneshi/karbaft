/**
 * Jalali (Persian) calendar arithmetic for the kit's date pickers, on
 * `@internationalized/date`'s `PersianCalendar` (ADR 0021 check: Bits UI's
 * calendar failed RTL arrows, so the grid is ours; the arithmetic is not).
 * Values cross the API as Gregorian `YYYY-MM-DD` local days. An English
 * dashboard reads the Gregorian calendar, as its dates do (`$lib/jalali`).
 */
import {
	CalendarDate,
	GregorianCalendar,
	PersianCalendar,
	getDayOfWeek,
	getLocalTimeZone,
	parseDate,
	toCalendar,
	today as todayIn
} from '@internationalized/date';
import { LATIN, LOCALE } from '$lib/i18n';
import { faDigits } from './digits';

export const persian = new PersianCalendar();
const gregorian = new GregorianCalendar();

const EN = LATIN;
/** The calendar the pickers show and count in. */
export const CALENDAR = EN ? gregorian : persian;

export const MONTHS = LOCALE === 'pt'
	? ['Janeiro', 'Fevereiro', 'Março', 'Abril', 'Maio', 'Junho', 'Julho', 'Agosto', 'Setembro', 'Outubro', 'Novembro', 'Dezembro']
	: EN
	? ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December']
	: [
	'فروردین',
	'اردیبهشت',
	'خرداد',
	'تیر',
	'مرداد',
	'شهریور',
	'مهر',
	'آبان',
	'آذر',
	'دی',
	'بهمن',
	'اسفند'
];

/** Saturday first, as Iranian calendars are printed; Monday first in English. */
export const WEEKDAYS = LOCALE === 'pt'
	? ['Segunda-feira', 'Terça-feira', 'Quarta-feira', 'Quinta-feira', 'Sexta-feira', 'Sábado', 'Domingo']
	: EN
	? ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
	: ['شنبه', 'یکشنبه', 'دوشنبه', 'سه‌شنبه', 'چهارشنبه', 'پنجشنبه', 'جمعه'];
export const WEEKDAYS_SHORT = LOCALE === 'pt' ? ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom'] : EN ? ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'] : ['ش', 'ی', 'د', 'س', 'چ', 'پ', 'ج'];

export type JDate = CalendarDate;

export function today(): JDate {
	return toCalendar(todayIn(getLocalTimeZone()), CALENDAR);
}

/** Gregorian `YYYY-MM-DD` to a Jalali date; null when malformed. */
export function fromIso(iso: string | null | undefined): JDate | null {
	if (!iso || !/^\d{4}-\d{2}-\d{2}$/.test(iso)) return null;
	try {
		return toCalendar(parseDate(iso), CALENDAR);
	} catch {
		return null;
	}
}

/** A Jalali date back to the Gregorian `YYYY-MM-DD` the API speaks. */
export function toIso(d: JDate): string {
	return toCalendar(d, gregorian).toString();
}

/** Column of a date in a Saturday-first week (0 = Saturday … 6 = Friday). */
export function column(d: JDate): number {
	// getDayOfWeek with an explicit Sunday-first locale, shifted to Saturday-first
	return (getDayOfWeek(d, 'en-US') + (EN ? 6 : 1)) % 7;
}

/** The weeks of a month: rows of 7, `null` outside the month. */
export function monthGrid(year: number, month: number): (JDate | null)[][] {
	const first = new CalendarDate(CALENDAR, year, month, 1);
	const days = CALENDAR.getDaysInMonth(first);
	const cells: (JDate | null)[] = Array.from({ length: column(first) }, () => null);
	for (let i = 0; i < days; i++) cells.push(first.add({ days: i }));
	while (cells.length % 7) cells.push(null);
	const weeks: (JDate | null)[][] = [];
	for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7));
	return weeks;
}

/** "۱۷ آذر ۱۴۰۵" */
export function formatJ(d: JDate): string {
	return `${faDigits(d.day)} ${MONTHS[d.month - 1]} ${faDigits(d.year)}`;
}

/** "شنبه ۱۷ آذر ۱۴۰۵", for screen readers on a day cell. */
export function formatJLong(d: JDate): string {
	return `${WEEKDAYS[column(d)]} ${formatJ(d)}`;
}

/** "آذر ۱۴۰۵" */
export function monthTitle(year: number, month: number): string {
	return `${MONTHS[month - 1]} ${faDigits(year)}`;
}
