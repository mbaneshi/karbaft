import { runCommand } from './commands';
import { updateEntity } from './entities';

/**
 * What is said about each stored file (`assets` module). The bytes stay with
 * storage; `object_id` is the only link.
 */
export const PERM_ASSETS_READ = 'assets_asset:read';
export const PERM_ASSETS_WRITE = 'assets_asset:write';
export const PERM_ASSETS_CONSENT = 'assets_asset:consent';

export const LICENCES = ['own', 'cc_by', 'cc_by_sa', 'cc_by_nc', 'cc_by_nc_sa', 'public_domain', 'licensed', 'unknown'] as const;
export type Licence = (typeof LICENCES)[number];
export const CONSENTS = ['not_needed', 'given', 'pending', 'revoked'] as const;
export type Consent = (typeof CONSENTS)[number];

export interface AssetData {
	object_id: string;
	filename?: string;
	content_type?: string;
	title?: string;
	alt?: string;
	caption?: string;
	description?: string;
	tags?: string;
	language?: string;
	source_url?: string | null;
	author?: string;
	licence_kind?: Licence;
	licence_text?: string;
	attribution?: string;
	group?: string;
	pair_id?: string | null;
	sort?: number;
	archived?: boolean;
	focal_x?: number | null;
	focal_y?: number | null;
}

/** One description, whole. `id` and `version` are only for saving it. */
export interface AssetRow {
	object_id: string;
	id: string;
	version: number;
	data: AssetData;
	consent_status: Consent;
}

/** One search match. */
export interface Summary {
	object_id: string;
	filename: string;
	content_type: string;
	title: string;
	alt: string;
	tags: string;
	language: string;
	group: string;
	licence_kind: Licence;
	archived: boolean;
	consent_status: Consent;
}

export interface Filters {
	licence?: Licence;
	consent_status?: Consent;
	tag?: string;
	group?: string;
	archived?: boolean;
	needs_description?: boolean;
	no_alt?: boolean;
}

export interface Patch {
	tags_add?: string[];
	tags_remove?: string[];
	licence_kind?: Licence;
	group?: string;
	archived?: boolean;
}

export interface Before {
	object_id: string;
	tags: string;
	licence_kind: Licence;
	group: string;
	archived: boolean;
}

export interface FileRef {
	object_id: string;
	filename: string;
	content_type: string;
}

export interface ConsentRecord {
	status: Consent;
	note: string;
	hosts: string[];
}

export const ensureAssets = async (files: FileRef[]) =>
	files.length ? (await runCommand<{ items: AssetRow[] }>('assets.ensure', { files })).items : [];

export const searchAssets = async (query: string, filters: Filters, limit = 100) =>
	(await runCommand<{ items: Summary[] }>('assets.search', { query, filters, limit })).items;

export const getAsset = (object_id: string) => runCommand<AssetRow>('assets.get', { object_id });

export const bulkUpdateAssets = (object_ids: string[], patch: Patch) =>
	runCommand<{ changed: number; previous: Before[] }>('assets.bulk_update', { object_ids, patch });

export const restoreAssets = (restore: Before[]) =>
	runCommand<{ changed: number }>('assets.bulk_update', { restore });

export const saveAsset = (row: AssetRow, data: AssetData) =>
	updateEntity('assets_asset', row.id, data as unknown as Record<string, unknown>, row.version);

export const getConsent = (object_id: string) => runCommand<ConsentRecord>('assets.get_consent', { object_id });

export const setConsent = (object_id: string, record: ConsentRecord) =>
	runCommand('assets.set_consent', { object_id, ...record });
