import type { Row } from './daftar';
import { request } from './core';

/**
 * The site's end users (#91), people who sign in on the public site with an
 * SMS code. Not dashboard accounts.
 *
 * - `GET  /v1/end-users?after=&limit=&phone=` → `EndUserPage` — `end_user:read`
 * - `POST /v1/end-users/{id}/erase` → `{erased: true}` — `end_user:erase`
 *
 * Rows have Daftar's shape; the `phone` cell is always masked and never
 * carries a value. `phone` finds one exact number, or, given exactly four
 * digits, the accounts whose number ends in them. `sign_in` says whether
 * visitors can sign up at all (see {@link SignInState}).
 */
export const PERM_READ = 'end_user:read';
export const PERM_ERASE = 'end_user:erase';

/** `enabled`: the site has SMS sign-in (`/u/sign-in` exists); `sms`: a provider can send the codes. */
export interface SignInState {
	enabled: boolean;
	sms: boolean;
}

export interface EndUserPage {
	columns: string[];
	rows: Row[];
	next: string | null;
	total: number;
	sign_in?: SignInState;
}

const FA = '۰۱۲۳۴۵۶۷۸۹';
const AR = '٠١٢٣٤٥٦٧٨٩';

/** The four ASCII digits of a last-4 search, or null when `s` is not one. */
export function lastFour(s: string): string | null {
	const d = s.trim().replace(/[۰-۹٠-٩]/g, (c) => String(FA.includes(c) ? FA.indexOf(c) : AR.indexOf(c)));
	return /^\d{4}$/.test(d) ? d : null;
}

/**
 * How a last-4 result shows its number: the universal «۰۹», five asterisks (dots read as
 * the Persian zero) and
 * the four digits the operator typed, isolated left-to-right. It shows
 * nothing the server sent: every row matched those digits.
 */
export function maskedLast4(last4: string): string {
	const fa = last4.replace(/\d/g, (c) => FA[Number(c)]);
	return `\u2066۰۹*****${fa}\u2069`;
}

export function endUsers(opts: { after?: string; limit?: number; phone?: string } = {}) {
	const p = new URLSearchParams();
	if (opts.after) p.set('after', opts.after);
	if (opts.limit) p.set('limit', String(opts.limit));
	if (opts.phone) p.set('phone', opts.phone);
	const s = p.toString();
	return request<EndUserPage>('GET', s ? `/v1/end-users?${s}` : '/v1/end-users');
}

export const eraseEndUser = (id: string) =>
	request<{ erased: boolean }>('POST', `/v1/end-users/${encodeURIComponent(id)}/erase`);
