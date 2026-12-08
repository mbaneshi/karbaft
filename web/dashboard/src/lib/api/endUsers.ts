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
 * carries a value. `phone` finds one exact number.
 */
export const PERM_READ = 'end_user:read';
export const PERM_ERASE = 'end_user:erase';

export interface EndUserPage {
	columns: string[];
	rows: Row[];
	next: string | null;
	total: number;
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
