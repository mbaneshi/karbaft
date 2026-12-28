/**
 * A module's dashboard: its screen documents and the reads they name
 * (`karb_core::dashboard`, `crates/server/src/api/reads.rs`). A read is
 * answered under the caller's own right on its record.
 */
import { LOCALE } from '$lib/i18n';
import type { ViewNode } from './views';
import { request } from './core';
import type { EntityRow } from '$lib/types';

export interface ModuleRead {
	name: string;
	record: string;
	filters: string[];
}

export interface ModuleScreen {
	screen: string;
	root: ViewNode;
}

/** `words`: the text of every wording key a record or a screen names, in this load's language. */
export const moduleDashboard = () =>
	request<{ screens: ModuleScreen[]; reads: ModuleRead[]; words: Record<string, string> }>('GET', `/v1/dashboard?lang=${LOCALE}`);

export interface ReadPage {
	items: EntityRow[];
	next: string | null;
	ref_titles?: Record<string, string>;
	/** Only when asked: what matches now, and all the read holds. */
	count?: number;
	total?: number;
}

export function readPage(name: string, opts: { q?: string; after?: string; where?: Record<string, unknown>; count?: boolean }) {
	const qs = new URLSearchParams();
	if (opts.q) qs.set('q', opts.q);
	if (opts.after) qs.set('after', opts.after);
	if (opts.where && Object.keys(opts.where).length) qs.set('where', JSON.stringify(opts.where));
	if (opts.count) qs.set('count', 'true');
	const s = qs.toString();
	return request<ReadPage>('GET', `/v1/reads/${encodeURIComponent(name)}${s ? `?${s}` : ''}`);
}
