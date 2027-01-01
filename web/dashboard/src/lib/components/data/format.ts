/**
 * Number, value and cell formatting for the data components: Persian
 * digits, Jalali dates, and the Daftar cell states (masked and hidden cells
 * never carry a value, so there is nothing to format).
 */
import type { Cell, ColumnKind } from '$lib/api/daftar';
import { jalali, jalaliDay } from '$lib/jalali';
import { NUMBER_TAG } from '$lib/i18n';
import { rial } from '$lib/messages/format';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import { KIT_DATA } from '$lib/messages/kit-data';
import { faDigits } from '../digits';

/** How a measure is shown. `money` is the site's own money, for a number that is wholly in it; `rial` is for our wallet, always in rial. */
export type ValueFormat = 'number' | 'percent' | 'duration' | 'rial' | 'compact' | 'money';

const TAG = NUMBER_TAG;
const num = new Intl.NumberFormat(TAG, { maximumFractionDigits: 1 });
const compact = new Intl.NumberFormat(TAG, { notation: 'compact', maximumFractionDigits: 1 });
const pct = new Intl.NumberFormat(TAG, { style: 'percent', maximumFractionDigits: 1 });

/** «۱۲٬۳۴۵» */
export function faNumber(n: number): string {
	return num.format(n);
}

/** A ratio (0..1) as a Persian percentage, «۱۲٫۵٪». */
export function faPercent(ratio: number): string {
	return pct.format(ratio);
}

/** Seconds as «m:ss» (or «h:mm:ss») in Persian digits. */
export function faDuration(seconds: number): string {
	const s = Math.max(0, Math.round(seconds));
	const h = Math.floor(s / 3600);
	const m = Math.floor((s % 3600) / 60);
	const pad = (x: number) => String(x).padStart(2, '0');
	return faDigits(h ? `${h}:${pad(m)}:${pad(s % 60)}` : `${m}:${pad(s % 60)}`);
}

export function formatValue(v: number, format: ValueFormat = 'number'): string {
	switch (format) {
		case 'percent':
			return faPercent(v);
		case 'duration':
			return faDuration(v);
		case 'rial':
			return rial(Math.round(v));
		case 'money':
			// Without its currency it could be ten times too much, so it is no number yet.
			return session.currency ? showAmount(v, session.currency) : KIT_DATA.unknown;
		case 'compact':
			return compact.format(v);
		default:
			return num.format(v);
	}
}

/** A category label: a `YYYY-MM-DD` day becomes a short Jalali date, anything else stays. */
export function axisLabel(x: string): string {
	return jalaliDay(x) || x;
}

/** What a cell shows. Masked and hidden cells return their state word, never a value. */
export function cellText(cell: Cell | undefined, kind: ColumnKind): string {
	if (!cell) return '';
	if (cell.state === 'masked') return KIT_DATA.masked;
	if (cell.state === 'hidden') return KIT_DATA.hidden;
	return valueText(cell.value, kind);
}

export function valueText(v: unknown, kind: ColumnKind): string {
	if (v === null || v === undefined) return '—';
	switch (kind) {
		case 'integer':
		case 'real':
			return typeof v === 'number' ? num.format(v) : faDigits(String(v));
		case 'money':
		case 'money-form':
			return typeof v === 'number' ? showAmount(v, session.currency, kind === 'money' ? 'toman' : 'rial') : String(v);
		case 'boolean':
			return v === true || v === 1 ? KIT_DATA.yes : KIT_DATA.no;
		case 'datetime': {
			if (typeof v === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(v)) return jalaliDay(v);
			const t = typeof v === 'number' ? new Date(v * 1000).toISOString() : String(v);
			return jalali(t) || String(v);
		}
		case 'json':
			return typeof v === 'string' ? v : JSON.stringify(v);
		case 'blob':
			return KIT_DATA.binary;
		default:
			return String(v);
	}
}
