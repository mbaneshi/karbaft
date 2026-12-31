/** A module's dashboard read by name (`GET /v1/reads/{name}`, `crates/server/src/api/views.rs`). */
import { request } from './core';

export const readPath = (name: string) => `/v1/reads/${encodeURIComponent(name)}`;
/** `where` narrows the read; a filter left empty is not sent. */
export function screenRead<T>(name: string, where: Record<string, unknown> = {}) {
	const given = Object.entries(where).filter(([, v]) => v !== undefined && v !== null && v !== '');
	const query = new URLSearchParams(given.map(([k, v]) => [k, String(v)])).toString();
	return request<T>('GET', query ? `${readPath(name)}?${query}` : readPath(name));
}
