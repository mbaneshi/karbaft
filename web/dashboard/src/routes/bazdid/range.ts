/**
 * Bazdid's one date range, kept in the URL query so every screen (and a
 * copied link) shares it:
 *
 * - `range=today|7d|30d|month` picks a preset (default `30d`);
 * - `from=YYYY-MM-DD&to=YYYY-MM-DD` is a custom range and wins over a preset;
 * - `compare=1` asks for the previous period of equal length.
 *
 * "Today" is the browser's local day; the server counts site-local days
 * (Asia/Tehran by default), which is the same day for an owner in Iran.
 */
import { MAX_RANGE_DAYS, type RangeQuery } from '$lib/api/bazdid';
import { spanText } from '$lib/i18n';
import { formatJ, CALENDAR, fromIso, toIso, today as jToday, type JDate } from '$lib/components/jalaliCalendar';
import { CalendarDate } from '@internationalized/date';

export const PRESETS = ['today', '7d', '30d', 'month'] as const;
export type Preset = (typeof PRESETS)[number];
export type RangeChoice = Preset | 'custom';

export const DEFAULT_PRESET: Preset = '30d';

export interface BazdidRange {
	choice: RangeChoice;
	from: string;
	to: string;
	compare: boolean;
}

const DAY = /^\d{4}-\d{2}-\d{2}$/;

/** The days of a preset, ending on `today` (a Jalali date). */
export function presetDays(p: Preset, today: JDate): { from: string; to: string } {
	const to = toIso(today);
	switch (p) {
		case 'today':
			return { from: to, to };
		case '7d':
			return { from: toIso(today.subtract({ days: 6 })), to };
		case '30d':
			return { from: toIso(today.subtract({ days: 29 })), to };
		case 'month':
			return { from: toIso(new CalendarDate(CALENDAR, today.year, today.month, 1)), to };
	}
}

/** Days from `from` to `to`, inclusive. */
export function spanDays(from: string, to: string): number {
	return Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000) + 1;
}

/** Read the range from a query string; anything malformed falls back to the default preset. */
export function readRange(params: URLSearchParams, today: JDate = jToday()): BazdidRange {
	const compare = params.get('compare') === '1';
	const from = params.get('from') ?? '';
	const to = params.get('to') ?? '';
	if (DAY.test(from) && DAY.test(to) && fromIso(from) && fromIso(to)) {
		const [a, b] = from <= to ? [from, to] : [to, from];
		if (spanDays(a, b) <= MAX_RANGE_DAYS) return { choice: 'custom', from: a, to: b, compare };
	}
	const p = params.get('range');
	const choice: Preset = (PRESETS as readonly string[]).includes(p ?? '') ? (p as Preset) : DEFAULT_PRESET;
	return { choice, ...presetDays(choice, today), compare };
}

/** The query string for a range; the default preset without compare is the empty query. */
export function writeRange(r: Pick<BazdidRange, 'choice' | 'from' | 'to' | 'compare'>): string {
	const p = new URLSearchParams();
	if (r.choice === 'custom') {
		p.set('from', r.from);
		p.set('to', r.to);
	} else if (r.choice !== DEFAULT_PRESET) p.set('range', r.choice);
	if (r.compare) p.set('compare', '1');
	const s = p.toString();
	return s ? `?${s}` : '';
}

/** What the API is asked for. */
export function query(r: BazdidRange, extra: Partial<RangeQuery> = {}): RangeQuery {
	return { from: r.from, to: r.to, ...extra };
}

/** «از ۱۸ آبان ۱۴۰۵ تا ۱۷ آذر ۱۴۰۵», or one day. */
export function rangeText(r: { from: string; to: string }): string {
	const a = fromIso(r.from);
	const b = fromIso(r.to);
	if (!a || !b) return '';
	return r.from === r.to ? formatJ(a) : spanText(formatJ(a), formatJ(b));
}
