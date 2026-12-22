import { runCommand } from './commands';

/** The kinds whose versions the dashboard shows: a page (id = page id) and the site theme (id `theme`). */
export type DocKind = 'page' | 'settings:theme';

export interface DocPin {
	label: string | null;
	pinned_by: string;
	pinned_by_name?: string | null;
	at: string;
}

/** One saved version in `document.history`, newest first. */
export interface DocVersionMeta {
	version: number;
	hash: string;
	author: string;
	author_kind: string;
	author_name: string | null;
	at: string;
	has_ops: boolean;
	pinned: DocPin | null;
}

export const documentHistory = (kind: string, id: string, opts: { before?: number; limit?: number } = {}) =>
	runCommand<{ items: DocVersionMeta[] }>('document.history', { kind, id, ...opts });

export const documentGet = (kind: string, id: string, version: number) =>
	runCommand<{ meta: DocVersionMeta; body: unknown }>('document.get', { kind, id, version });

/** Makes version `version` the new head; `base` is the version the caller last saw as head. */
export const documentRevert = (kind: string, id: string, version: number, base: number) =>
	runCommand<{ version: number }>('document.revert', { kind, id, version, base });

export const documentPin = (kind: string, id: string, version: number, label?: string) =>
	runCommand('document.pin', label === undefined ? { kind, id, version } : { kind, id, version, label });

export const documentUnpin = (kind: string, id: string, version: number) =>
	runCommand('document.unpin', { kind, id, version });
