/**
 * Amounts on the dashboard (ADR 00NN, M3b). A stored amount is a whole number
 * of minor units of the site's currency (whole rials for IRR, cents for EUR);
 * the site's currency comes once from `/v1/site/info` into `session.currency`
 * and is empty until it is known. Never assume rial.
 */
import { LOCALE } from '$lib/i18n';
import { rial } from '$lib/messages/format';
import { MONEY } from '$lib/messages/money';
import { toman } from '$lib/messages/plans';

/** Screens that count in whole rials: closed on a site whose currency is not rial. */
export const RIAL_ONLY_PATHS = ['/wallet', '/usage', '/plans', '/charges'];

/** The currency is known and it is not rial. */
export const isForeign = (currency: string | undefined) => !!currency && currency !== 'IRR';

/** A rial-only screen opened by address on a site that is not rial. */
export function closedHere(currency: string | undefined, path: string): boolean {
	return isForeign(currency) && RIAL_ONLY_PATHS.some((p) => path === p || path.startsWith(`${p}/`));
}

/** Decimal digits of one major unit, as the server's `Currency::exponent`. */
const EXPONENT: Record<string, number> = { IRR: 0, AED: 2, USD: 2, EUR: 2 };
const SYMBOL: Record<string, string> = { EUR: '€', USD: '$', AED: 'AED' };
export const exponentOf = (code: string) => EXPONENT[code] ?? 2;

/** The unit beside a money field: «ریال» for rial, the sign for others; empty while the currency is unknown. */
export function unitLabel(code: string | undefined): string {
	if (!code) return '';
	return code === 'IRR' ? MONEY.rial : (SYMBOL[code] ?? code);
}

/** Minor units as plain decimal text with a point: 1999 EUR is `19.99`; rial stays whole. */
export function majorText(minor: number, code: string): string {
	const e = exponentOf(code);
	if (e === 0) return String(minor);
	const sign = minor < 0 ? '-' : '';
	const abs = Math.abs(minor);
	const scale = 10 ** e;
	return `${sign}${Math.trunc(abs / scale)}.${String(abs % scale).padStart(e, '0')}`;
}

/**
 * A price typed in major units, as minor units: `19,99`, `19.99` and `۱۹٫۹۹`
 * are 1999 cents. The last mark with one to `exponent` digits after it is the
 * decimal point; spaces and other marks group thousands. Null for anything
 * else. The same rule as the server's `parse_major`.
 */
export function parseMajor(text: string, code: string): number | null {
	const e = exponentOf(code);
	const ascii = [...text]
		.map((ch) => {
			const c = ch.codePointAt(0) ?? 0;
			if (c >= 0x06f0 && c <= 0x06f9) return String(c - 0x06f0);
			if (c >= 0x0660 && c <= 0x0669) return String(c - 0x0660);
			return ch;
		})
		.join('')
		.replace(/[\s\u00a0\u066c]/g, '');
	const isMark = (c: string) => c === '.' || c === ',' || c === '\u066b';
	let cut = -1;
	for (let i = ascii.length - 1; i >= 0; i--) {
		if (isMark(ascii[i])) {
			cut = i;
			break;
		}
	}
	let whole = ascii;
	let fraction = '';
	if (cut >= 0 && e > 0) {
		const after = ascii.slice(cut + 1);
		if (after.length >= 1 && after.length <= e) {
			whole = ascii.slice(0, cut);
			fraction = after;
		}
	}
	whole = [...whole].filter((c) => !isMark(c)).join('');
	if (whole === '' || whole.length > 15 || !/^\d+$/.test(whole) || !/^\d*$/.test(fraction)) return null;
	return Number(whole) * 10 ** e + (e === 0 ? 0 : Number(fraction.padEnd(e, '0')));
}

const TAG = LOCALE === 'en' ? 'en-US' : 'fa-IR';

/** The currency a record states (an order); absent means rial. Never the site's. */
export function ownCurrency(data: Record<string, unknown>): string {
	return typeof data.currency === 'string' && data.currency !== '' ? data.currency : 'IRR';
}

/**
 * An amount of minor units of `code` as a person reads it. Rial is shown as it
 * always was (`toman` or `rial`, the caller's choice); another currency in the
 * locale's own money format; while the currency is not known, the bare number
 * with no unit. An order passes its own currency, a product the site's.
 */
export function showAmount(minor: number, code: string | undefined, rialStyle: 'toman' | 'rial' = 'toman'): string {
	if (!code) return Math.trunc(minor).toLocaleString(TAG);
	if (code === 'IRR') return rialStyle === 'toman' ? toman(minor) : rial(Math.round(minor));
	return new Intl.NumberFormat(TAG, { style: 'currency', currency: code }).format(minor / 10 ** exponentOf(code));
}
