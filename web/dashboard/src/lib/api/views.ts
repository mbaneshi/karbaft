/**
 * The dashboard's views (UI primitives stage 6b-1, ADR 0047): their
 * Definitions and the reads they name (`GET /v1/views`), and the items of a
 * public source a view may repeat (`GET /v1/sources/{name}`). Mirrors
 * `crates/server/src/api/views.rs` and `crates/core/src/view.rs`.
 */
import type { ObjectSchema } from '$lib/types';
import { request } from './core';

export const VIEWS_PATHS = {
	views: '/v1/views',
	source: (name: string) => `/v1/sources/${encodeURIComponent(name)}`
} as const;

import type { Press } from '$lib/view/press';

/** What a view reads: a declared read or, on a layout view, a public source. */
export interface ViewBind {
	from: string;
	where?: Record<string, unknown>;
	limit?: number;
}

/** One node of a view tree; the root has type `view` and id `''`. */
export interface ViewNode {
	id: string;
	type: string;
	variant?: string;
	props?: Record<string, unknown>;
	bind?: ViewBind;
	/** What a button of a row runs. */
	on?: { press: Press };
	children?: ViewNode[];
}

/** A view Definition, in the one Definition format (`kind: 'view'`). */
export interface ViewDefinition {
	kind: 'view';
	type: string;
	version: number;
	label: string;
	hint: string;
	description: string;
	group: string;
	region: 'dashboard';
	schema: ObjectSchema;
	variants: { id: string; label: string; hint: string; description: string }[];
	fixtures: { id: string; label: string; node: ViewNode }[];
	reads?: { source: string };
	accepts?: 'views';
}

/** A dashboard read: a name for a route that exists, read as the signed-in person. */
export interface ReadInfo {
	name: string;
	label: string;
	shape: 'scalar' | 'records' | 'listed';
	filters: string[];
	fields: string[];
	route: string;
	permission: string;
	/** A module's own read: each part of its answer by key, rows or one object, its fields with a record's words (`x-label`, `x-money`). */
	parts?: Record<string, { list: boolean; schema: ObjectSchema }>;
}

export const views = () => request<{ views: ViewDefinition[]; reads: ReadInfo[] }>('GET', VIEWS_PATHS.views);

/** A public source's items, as a page's binding reads them. */
export async function sourceItems(name: string, where?: Record<string, unknown>, limit?: number): Promise<Record<string, unknown>[]> {
	const p = new URLSearchParams();
	if (where && Object.keys(where).length) p.set('where', JSON.stringify(where));
	if (limit !== undefined) p.set('limit', String(limit));
	const qs = p.toString();
	const r = await request<{ items: Record<string, unknown>[] }>('GET', `${VIEWS_PATHS.source(name)}${qs ? `?${qs}` : ''}`);
	return r.items;
}
