/** The studio screens' I/O: the record through the generic entity API, edits through the one command, pictures from the server. */
import { runCommand } from '$lib/api/commands';
import { Problem, request } from '$lib/api/core';
import { getEntity } from '$lib/api/entities';
import { previewSite } from '$lib/api/settings';
import { brandColours, type Composition, type Op, previewPath } from './logic';
import { STUDIO } from './messages';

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

/** A new five-page `tip` carousel with the example for this site's trade; nothing is stored. */
export const tipStarter = (story: boolean) =>
	request<{ trade: string; document: Composition }>('GET', `/v1/studio/templates/tip/starter?story=${story}`);

/** The site's brand colours in effect. The server gives them to who may change settings only. */
export const siteColors = () => previewSite({}).then((p) => brandColours(p.colors, [STUDIO.primaryColour, STUDIO.accentColour]));

export interface ExportedFile {
	id: string;
	page: number;
	filename: string;
	size_bytes: number | null;
}

/** Draws every page and stores each as a file of this site; answers their ids. */
export const exportCarousel = (id: string) =>
	request<{ id: string; version: number; files: ExportedFile[] }>('POST', `/v1/studio/compositions/${encodeURIComponent(id)}/export`);

/** Previews are asked for one at a time, so one screen never fills the server's queue by itself. */
let turn: Promise<unknown> = Promise.resolve();
/** How often a busy server is asked again, and the pause before it. */
const BUSY_RETRIES = 2;
const BUSY_PAUSE_MS = 1000;

/** One page's picture as the server draws it; a `Problem` (with the render code) when it cannot. */
export function previewBlob(id: string, page: number, signal?: AbortSignal): Promise<Blob> {
	const next = turn.then(async () => {
		for (let tried = 0; ; tried++) {
			signal?.throwIfAborted();
			const res = await fetch(previewPath(id, page), { credentials: 'same-origin', signal });
			if (res.ok) return res.blob();
			if (res.status !== 429 || tried >= BUSY_RETRIES) throw await refused(res);
			await new Promise((done) => setTimeout(done, BUSY_PAUSE_MS));
		}
	});
	turn = next.catch(() => {});
	return next;
}

async function refused(res: Response): Promise<Problem> {
	let code: string | undefined;
	try {
		const p: unknown = await res.json();
		if (p && typeof p === 'object' && typeof (p as { code?: unknown }).code === 'string') code = (p as { code: string }).code;
	} catch {
		// not JSON: the generic wording
	}
	return new Problem({ status: res.status, title: 'preview', detail: 'preview', code });
}
