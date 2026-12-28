import { NETWORK_ERROR, Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { modules } from '$lib/api/modules';
import { faDigits, parseNumber } from '$lib/components/digits';
import { jalaliDay, jalaliMonthLength, toJalali } from '$lib/jalali';
import { LATIN } from '$lib/i18n';
import { problemMessage } from '$lib/messages';
import { DEFAULT_TZ, knownTz } from '$lib/widgets/datetime';
import { CHARGES } from './messages';

/** The server keeps rials; people here read and type toman. */
export const money = (rial: number) =>
	CHARGES.toman(faDigits(Math.trunc(rial / 10).toLocaleString('en-US')).replace(/,/g, LATIN ? ',' : '٬'));

/** What a person typed in toman, as rials; null unless a whole amount above zero. */
export function rials(typed: string): number | null {
	const n = parseNumber(typed);
	return n !== null && Number.isInteger(n) && n > 0 && n <= 1e14 ? n * 10 : null;
}

const MONTHS_FA = ['فروردین', 'اردیبهشت', 'خرداد', 'تیر', 'مرداد', 'شهریور', 'مهر', 'آبان', 'آذر', 'دی', 'بهمن', 'اسفند'];
const MONTHS_EN = ['Farvardin', 'Ordibehesht', 'Khordad', 'Tir', 'Mordad', 'Shahrivar', 'Mehr', 'Aban', 'Azar', 'Dey', 'Bahman', 'Esfand'];

export const monthValue = (y: number, m: number) => `${y}-${String(m).padStart(2, '0')}`;

export function monthLabel(value: string): string {
	const [y, m] = value.split('-').map(Number);
	const names = LATIN ? MONTHS_EN : MONTHS_FA;
	return `${names[m - 1] ?? value} ${faDigits(y)}`;
}

/** The site's time zone, as the server stamps it on every date-time field (a post's is always one). */
export const siteZone = (): Promise<string> =>
	modules().then(
		(mods) => {
			const fields = mods.flatMap((m) => m.entities).flatMap((e) => Object.values(e.schema?.properties ?? {}));
			return knownTz(fields.map((f) => (f as { 'x-timezone'?: string })['x-timezone']).find(Boolean));
		},
		() => DEFAULT_TZ
	);

/** The Jalali month of `now`. */
export function thisMonth(now = new Date()): string {
	const [y, m] = toJalali(now.getFullYear(), now.getMonth() + 1, now.getDate());
	return monthValue(y, m);
}

/** Next month first, then back one year. */
export function monthOptions(now = new Date()): { value: string; label: string }[] {
	const [y, m] = thisMonth(now).split('-').map(Number);
	const at = y * 12 + (m - 1);
	return Array.from({ length: 14 }, (_, i) => at + 1 - i).map((n) => {
		const value = monthValue(Math.floor(n / 12), (n % 12) + 1);
		return { value, label: monthLabel(value) };
	});
}

export const day = (iso: string) => jalaliDay(iso.slice(0, 10));
export { jalaliMonthLength };

/** An id the server takes once; works on a plain-http box too. */
export function requestId(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(16));
	return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

/** The words for a refusal, by its field code. */
export function message(e: unknown): string {
	if (!(e instanceof Problem)) return NETWORK_ERROR;
	const code = Object.values(e.error_codes ?? {})[0];
	const known = (CHARGES.errors as Record<string, string>)[String(code)];
	return known ?? problemMessage(e);
}

export const run = <T>(name: string, input: unknown) => runCommand<T>(name, input);

export interface Owing {
	lease: string;
	unit: string;
	unit_label: string;
	tenant_name: string;
	has_phone: boolean;
	owed_rial: number;
	reminded_at: string | null;
}
export interface MonthView {
	month: string;
	posted: boolean;
	expected_rial: number;
	received_rial: number;
	owed_rial: number;
	owing: Owing[];
}
