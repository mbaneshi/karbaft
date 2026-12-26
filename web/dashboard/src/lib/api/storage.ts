import { request } from './core';

/** A stored file (#90). `subject_id` is its owner: an end user, or `site`. */
export interface StoredFile {
	id: string;
	subject_id: string;
	kind: 'file' | 'media';
	filename: string;
	content_type: string;
	size_bytes: number | null;
	state: 'uploading' | 'ready' | 'deleted';
	created_at: string;
	expires_at: string | null;
}

export interface Presigned {
	method: 'PUT' | 'GET';
	url: string;
	headers: [string, string][];
	expires_at: string;
}

export interface UploadPlan {
	file: StoredFile;
	part_size: number;
	parts: Presigned[];
	/** True when the parts go straight to the bucket. */
	direct: boolean;
}

export interface Quota {
	subject_id: string;
	max_bytes: number;
	used_bytes: number;
	reserved_bytes: number;
	available_bytes: number;
	max_file_bytes: number;
	max_small_bytes: number;
	backend: string;
}

export interface Share {
	id: string;
	object_id: string;
	created_at: string;
	expires_at: string;
	max_downloads: number | null;
	downloads: number;
	revoked: boolean;
}

export const STORAGE_PATHS = {
	files: '/v1/storage/files',
	uploads: '/v1/storage/uploads',
	quota: '/v1/storage/quota'
} as const;

/** A site image's public URL, the variant closest to `width` pixels. */
export const mediaUrl = (id: string, width: number) => `/media/${encodeURIComponent(id)}?w=${width}`;

export const listFiles = (before?: string, limit = 50) =>
	request<{ items: StoredFile[]; next: string | null }>(
		'GET',
		`${STORAGE_PATHS.files}?limit=${limit}${before ? `&before=${encodeURIComponent(before)}` : ''}`
	);
export const quota = () => request<Quota>('GET', STORAGE_PATHS.quota);
export const downloadUrl = (id: string) =>
	request<{ url: string; expires_at: string }>('GET', `${STORAGE_PATHS.files}/${encodeURIComponent(id)}/download`);
export const deleteFile = (id: string) =>
	request<void>('DELETE', `${STORAGE_PATHS.files}/${encodeURIComponent(id)}`);
export const shares = (id: string) =>
	request<{ items: Share[] }>('GET', `${STORAGE_PATHS.files}/${encodeURIComponent(id)}/shares`);
export const createShare = (id: string, expires_in_hours: number, max_downloads: number | null) =>
	request<{ share: Share; url: string }>('POST', `${STORAGE_PATHS.files}/${encodeURIComponent(id)}/shares`, {
		expires_in_hours,
		max_downloads
	});
export const revokeShare = (id: string) =>
	request<void>('DELETE', `/v1/storage/shares/${encodeURIComponent(id)}`);

/** The part of a failed upload the message names: starting, sending, finishing. */
export class UploadError extends Error {
	constructor(
		public stage: 'part' | 'complete',
		public status: number
	) {
		super(`upload ${stage} failed (${status})`);
	}
}

/**
 * Uploads `file` the way the server planned it: one PUT per part to its
 * presigned URL (straight to the bucket in the cloud), the ETags collected,
 * then completion. `onprogress` gets bytes sent so far. A failure aborts
 * the upload, so its reservation is freed at once.
 */
export async function uploadFile(
	file: Blob & { name: string; type: string },
	onprogress?: (sent: number) => void,
	putPart: (req: Presigned, body: Blob) => Promise<Response> = (req, body) =>
		fetch(req.url, { method: 'PUT', body, headers: Object.fromEntries(req.headers) }),
	/** `media`: a site image, public at {@link mediaUrl} once ready. */
	kind: StoredFile['kind'] = 'file',
	/** A file of the signed-in person's assistant chat, which others do not see. */
	chat = false
): Promise<StoredFile> {
	const plan = await request<UploadPlan>('POST', STORAGE_PATHS.uploads, {
		...(kind === 'media' ? { kind } : {}),
		...(chat ? { subject_id: 'chat' } : {}),
		filename: file.name,
		content_type: file.type || 'application/octet-stream',
		size_bytes: file.size
	});
	const id = plan.file.id;
	try {
		const parts: { part_number: number; etag: string }[] = [];
		let sent = 0;
		for (const [i, req] of plan.parts.entries()) {
			const chunk = file.slice(i * plan.part_size, Math.min(file.size, (i + 1) * plan.part_size));
			const res = await putPart(req, chunk);
			const etag = res.headers.get('etag');
			if (!res.ok || !etag) throw new UploadError('part', res.status);
			parts.push({ part_number: i + 1, etag });
			sent += chunk.size;
			onprogress?.(sent);
		}
		return await request<StoredFile>('POST', `${STORAGE_PATHS.uploads}/${encodeURIComponent(id)}/complete`, {
			parts
		});
	} catch (e) {
		await request<void>('DELETE', `${STORAGE_PATHS.uploads}/${encodeURIComponent(id)}`).catch(() => {});
		throw e;
	}
}
