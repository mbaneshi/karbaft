import { request } from './core';
import type { EntityRow, Revision } from '$lib/types';

const ent = (type: string) => `/v1/entities/${encodeURIComponent(type)}`;

export const listEntities = (type: string, opts: { q?: string; after?: string; limit?: number } = {}) => {
	const qs = new URLSearchParams();
	if (opts.q) qs.set('q', opts.q);
	if (opts.after) qs.set('after', opts.after);
	if (opts.limit) qs.set('limit', String(opts.limit));
	const s = qs.toString();
	return request<{ items: EntityRow[]; next: string | null }>('GET', s ? `${ent(type)}?${s}` : ent(type));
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
