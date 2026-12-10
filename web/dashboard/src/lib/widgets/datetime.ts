/**
 * The date-time widget's arithmetic: a UTC instant (as the server stores it,
 * `2026-12-07T12:22:55.569Z`) shown and picked as a local day and time in the
 * site's timezone, then sent back as UTC.
 */
import { CalendarDateTime, now, parseAbsolute, parseDate, toCalendarDate, toZoned } from '@internationalized/date';
import { faDigits } from '$lib/components/digits';

export const DEFAULT_TZ = 'Asia/Tehran';

export interface Local {
	/** Gregorian `YYYY-MM-DD`, as the date picker speaks. */
	day: string;
	hour: number;
	minute: number;
}

/** The instant's local day and time in `tz`; null when empty or unparseable. */
export function toLocal(iso: string | null | undefined, tz: string): Local | null {
	if (!iso) return null;
	try {
		const z = parseAbsolute(iso, tz);
		return { day: toCalendarDate(z).toString(), hour: z.hour, minute: z.minute };
	} catch {
		return null;
	}
}

/** A local day and time in `tz` back to the UTC string the server stores. */
export function toUtc(l: Local, tz: string): string {
	const d = parseDate(l.day);
	const zoned = toZoned(new CalendarDateTime(d.year, d.month, d.day, l.hour, l.minute), tz);
	return zoned.toDate().toISOString();
}

/** The current time in `tz`, to the minute. */
export function nowLocal(tz: string): Local {
	const z = now(tz);
	return { day: toCalendarDate(z).toString(), hour: z.hour, minute: z.minute };
}

/** `۰۹`: two Persian digits. */
export const two = (n: number) => faDigits(String(n).padStart(2, '0'));

/** A timezone the browser knows, else the default. */
export function knownTz(tz: string | undefined): string {
	if (!tz) return DEFAULT_TZ;
	try {
		new Intl.DateTimeFormat('en', { timeZone: tz });
		return tz;
	} catch {
		return DEFAULT_TZ;
	}
}
