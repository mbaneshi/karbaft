import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/storage', async (orig) => {
	const real = await orig<typeof import('$lib/api/storage')>();
	return {
		...real,
		listFiles: vi.fn(),
		quota: vi.fn(),
		createShare: vi.fn(),
		shares: vi.fn(),
		deleteFile: vi.fn()
	};
});

import * as api from '$lib/api/storage';
import { uploadFile } from '$lib/api/storage';
import { FILES, bytes } from '$lib/messages/files';
import Page from './+page.svelte';

function file(id: string, extra: Partial<api.StoredFile> = {}): api.StoredFile {
	return {
		id,
		subject_id: 'site',
		kind: 'file',
		filename: 'فاکتور.pdf',
		content_type: 'application/pdf',
		size_bytes: 1536,
		state: 'ready',
		created_at: '2026-12-07T10:00:00.000Z',
		expires_at: null,
		...extra
	};
}

const QUOTA: api.Quota = {
	subject_id: 'site',
	max_bytes: 1024 ** 3,
	used_bytes: 1536,
	reserved_bytes: 0,
	available_bytes: 1024 ** 3 - 1536,
	max_file_bytes: 5 * 1024 ** 3,
	max_small_bytes: 10 * 1024 ** 2,
	backend: 'local'
};

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.quota).mockResolvedValue(QUOTA);
});

describe('files page', () => {
	it('lists files with size, Jalali date and the quota', async () => {
		vi.mocked(api.listFiles).mockResolvedValue({ items: [file('a', { expires_at: '2026-12-09T10:00:00.000Z' })], next: null });
		render(Page);
		await waitFor(() => expect(screen.getByText('فاکتور.pdf')).toBeInTheDocument());
		expect(screen.getByText(bytes(1536))).toBeInTheDocument();
		expect(screen.getByText(FILES.expires)).toBeInTheDocument();
		expect(screen.getByTestId('quota')).toHaveTextContent(FILES.quota(bytes(1536), bytes(1024 ** 3)));
		expect(document.body.textContent).toContain('۱۴۰۵');
	});

	it('shows an empty state', async () => {
		vi.mocked(api.listFiles).mockResolvedValue({ items: [], next: null });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(FILES.empty));
	});

	it('creates a share link and shows it once', async () => {
		vi.mocked(api.listFiles).mockResolvedValue({ items: [file('a')], next: null });
		vi.mocked(api.shares).mockResolvedValue({ items: [] });
		vi.mocked(api.createShare).mockResolvedValue({
			url: 'https://example.ir/s/TOKEN',
			share: {
				id: 's1',
				object_id: 'a',
				created_at: '2026-12-07T10:00:00.000Z',
				expires_at: '2026-12-08T10:00:00.000Z',
				max_downloads: null,
				downloads: 0,
				revoked: false
			}
		});
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: FILES.share }));
		await fireEvent.click(await screen.findByRole('button', { name: FILES.shareCreate }));
		expect(api.createShare).toHaveBeenCalledWith('a', 24, null);
		await waitFor(() => expect(screen.getByTestId('share-link')).toHaveTextContent('https://example.ir/s/TOKEN'));
	});
});

describe('uploadFile', () => {
	const fetchMock = vi.fn();
	beforeEach(() => vi.stubGlobal('fetch', fetchMock));
	afterEach(() => vi.unstubAllGlobals());

	const json = (body: unknown, status = 200) =>
		new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

	it('puts each part to its presigned URL, then completes with the ETags', async () => {
		const plan: api.UploadPlan = {
			file: file('f1', { state: 'uploading' }),
			part_size: 4,
			direct: true,
			parts: [1, 2, 3].map((n) => ({ method: 'PUT', url: `https://bucket.example.ir/o/f1?part=${n}`, headers: [], expires_at: '' }))
		};
		fetchMock.mockImplementation(async (url: string, init: RequestInit) => {
			if (url === '/v1/storage/uploads') return json(plan, 201);
			if (url.startsWith('https://bucket.example.ir/')) {
				const n = new URL(url).searchParams.get('part');
				return new Response(null, { status: 200, headers: { etag: `"e${n}"` } });
			}
			if (url === '/v1/storage/uploads/f1/complete') {
				expect(JSON.parse(init.body as string)).toEqual({
					parts: [
						{ part_number: 1, etag: '"e1"' },
						{ part_number: 2, etag: '"e2"' },
						{ part_number: 3, etag: '"e3"' }
					]
				});
				return json(file('f1'));
			}
			throw new Error(url);
		});
		const progress: number[] = [];
		const blob = new File(['0123456789'], 'a.bin');
		const f = await uploadFile(blob, (n) => progress.push(n));
		expect(f.state).toBe('ready');
		expect(progress).toEqual([4, 8, 10]);
		const start = JSON.parse(fetchMock.mock.calls[0][1].body);
		expect(start).toEqual({ filename: 'a.bin', content_type: 'application/octet-stream', size_bytes: 10 });
		// No cookie-bearing request goes to the bucket.
		const bucketCall = fetchMock.mock.calls.find(([u]) => String(u).startsWith('https://bucket'));
		expect(bucketCall?.[1].credentials).toBeUndefined();
	});

	it('aborts the upload when a part fails', async () => {
		fetchMock.mockImplementation(async (url: string, init: RequestInit) => {
			if (url === '/v1/storage/uploads')
				return json({ file: file('f2'), part_size: 4, direct: false, parts: [{ method: 'PUT', url: '/blob/part?x', headers: [], expires_at: '' }] }, 201);
			if (url.startsWith('/blob/part')) return new Response(null, { status: 403 });
			if (url === '/v1/storage/uploads/f2' && init.method === 'DELETE') return new Response(null, { status: 204 });
			throw new Error(url);
		});
		const blob = new File(['abc'], 'a', { type: 'text/plain' });
		await expect(uploadFile(blob)).rejects.toBeInstanceOf(api.UploadError);
		expect(fetchMock.mock.calls.some(([u, i]) => u === '/v1/storage/uploads/f2' && i.method === 'DELETE')).toBe(true);
	});
});

describe('bytes', () => {
	it('formats in Persian digits', () => {
		expect(bytes(512)).toBe('۵۱۲ بایت');
		expect(bytes(1536)).toBe('۱٫۵ کیلوبایت');
	});
});
