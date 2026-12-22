/** The studio screens' I/O: the record through the generic entity API, edits through the one command, pictures from the server. */
import { runCommand } from '$lib/api/commands';
import { Problem, request } from '$lib/api/core';
import { getEntity } from '$lib/api/entities';
import { type Composition, type Op, previewPath } from './logic';

export const TYPE = 'studio_composition';

export interface Stored {
	version: number;
	title: string;
	document: Composition;
}

export async function loadCarousel(id: string): Promise<Stored> {
	const row = await getEntity(TYPE, id);
	return { version: row.version, title: String(row.data.title ?? ''), document: row.data.document as Composition };
}

/** Applies `ops` as a whole on `base`; a stale base is a `Problem` with `entity.conflict`. */
export const change = (id: string, base: number, ops: Op[]) =>
	runCommand<{ id: string; version: number; pages: number }>(`${TYPE}.change`, { id, base, ops });

export interface ExportedFile {
	id: string;
	page: number;
	filename: string;
	size_bytes: number | null;
}

/** Draws every page and stores each as a file of this site; answers their ids. */
export const exportCarousel = (id: string) =>
	request<{ id: string; version: number; files: ExportedFile[] }>('POST', `/v1/studio/compositions/${encodeURIComponent(id)}/export`);

/** One page's picture as the server draws it; a `Problem` (with the render code) when it cannot. */
export async function previewBlob(id: string, page: number, version: number, signal?: AbortSignal): Promise<Blob> {
	const res = await fetch(previewPath(id, page, version), { credentials: 'same-origin', signal });
	if (res.ok) return res.blob();
	let code: string | undefined;
	try {
		const p: unknown = await res.json();
		if (p && typeof p === 'object' && typeof (p as { code?: unknown }).code === 'string') code = (p as { code: string }).code;
	} catch {
		// not JSON: the generic wording
	}
	throw new Problem({ status: res.status, title: 'preview', detail: 'preview', code });
}
