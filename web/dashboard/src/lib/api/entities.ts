import { request } from './core';
import type { EntityRow, Revision } from '$lib/types';

const ent = (type: string) => `/v1/entities/${encodeURIComponent(type)}`;

/** Newest first; `sort: 'updated_at'` orders by last change (`desc` for most recent first). */
export const listEntities = (
	type: string,
	opts: { q?: string; after?: string; limit?: number; sort?: 'updated_at'; desc?: boolean; by?: string; is?: string[] } = {}
) => {
	const qs = new URLSearchParams();
	if (opts.q) qs.set('q', opts.q);
	if (opts.after) qs.set('after', opts.after);
	if (opts.limit) qs.set('limit', String(opts.limit));
	if (opts.sort) {
		qs.set('sort', opts.sort);
		if (opts.desc) qs.set('desc', 'true');
	}
	if (opts.by) {
		qs.set('by', opts.by);
		for (const v of opts.is ?? []) qs.append('is', v);
	}
	const s = qs.toString();
	return request<{ items: EntityRow[]; next: string | null; ref_titles?: Record<string, string> }>('GET', s ? `${ent(type)}?${s}` : ent(type));
};
export const getEntity = (type: string, id: string) =>
	request<EntityRow>('GET', `${ent(type)}/${encodeURIComponent(id)}`);
export const createEntity = (type: string, data: Record<string, unknown>) =>
	request<{ id: string; version: number }>('POST', ent(type), { data });
export const updateEntity = (type: string, id: string, data: Record<string, unknown>, version: number) =>
	request<{ version: number }>('PUT', `${ent(type)}/${encodeURIComponent(id)}`, { data, version });
export const deleteEntity = (type: string, id: string, version: number) =>
	request<void>('DELETE', `${ent(type)}/${encodeURIComponent(id)}?version=${version}`);

export const revisions = (type: string, id: string) =>
	request<{ items: Revision[] }>('GET', `${ent(type)}/${encodeURIComponent(id)}/revisions`).then(
		(r) => r.items
	);
