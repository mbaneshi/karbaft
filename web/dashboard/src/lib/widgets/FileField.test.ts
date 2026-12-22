import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import FileField from './FileField.svelte';
import { PROBLEMS } from '$lib/messages/files';
import { UI } from '$lib/messages/ui';

const json = (body: unknown, status = 200) =>
	new Response(JSON.stringify(body), {
		status,
		headers: {
			'content-type': status < 400 ? 'application/json' : 'application/problem+json'
		}
	});
const stored = (id: string, content_type: string, subject_id = 'site', kind = 'media') => ({
	id,
	subject_id,
	kind,
	filename: `${id}.bin`,
	content_type,
	size_bytes: 2048,
	state: 'ready',
	created_at: '2026-12-01T00:00:00Z',
	expires_at: null
});

afterEach(() => vi.unstubAllGlobals());

describe('FileField', () => {
	it("lists only the site's published files that are not pictures, and stores the door's address", async () => {
		const items = [
			stored('list', 'application/pdf'),
			stored('photo', 'image/jpeg'),
			stored('theirs', 'application/pdf', 'u1'),
			stored('private', 'application/pdf', 'site', 'file')
		];
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => json({ items, next: null }))
		);
		render(FileField, { id: 'f-file', label: 'فایل', field: {}, value: '' });
		await fireEvent.click(screen.getByRole('button', { name: UI.pickFile }));
		// Said before any upload: what publishing a file means.
		expect(screen.getByText(new RegExp(UI.filePublicNote))).toBeInTheDocument();
		expect(screen.getByText(new RegExp(UI.filePdfNote))).toBeInTheDocument();
		const pick = await screen.findByRole('button', { name: 'list.bin' });
		for (const hidden of ['photo.bin', 'theirs.bin', 'private.bin']) expect(screen.queryByRole('button', { name: hidden })).toBeNull();
		await fireEvent.click(pick);
		expect(screen.getByLabelText(UI.fileAddress)).toHaveValue('/media/list/file');
	});

	it('says so when the address does not lead to a published file', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => new Response('', { status: 404 }))
		);
		render(FileField, {
			id: 'f-file2',
			label: 'فایل',
			field: {},
			value: '/media/gone/file'
		});
		expect(await screen.findByText(UI.fileNotPublic)).toBeInTheDocument();
	});

	it("uploads as site media and shows the server's refusal in its own words", async () => {
		const calls: { url: string; body?: string }[] = [];
		vi.stubGlobal(
			'fetch',
			vi.fn(async (url: string, init?: RequestInit) => {
				calls.push({ url: String(url), body: init?.body as string });
				if (String(url).endsWith('/v1/storage/uploads'))
					return json(
						{
							type: 'about:blank',
							title: 'Unprocessable',
							status: 422,
							detail: 'x',
							code: 'storage.not_public_type'
						},
						422
					);
				return json({ items: [], next: null });
			})
		);
		render(FileField, { id: 'f-file3', label: 'فایل', field: {}, value: '' });
		await fireEvent.click(screen.getByRole('button', { name: UI.pickFile }));
		const input = document.querySelector('input[type=file]') as HTMLInputElement;
		// No list of accepted types is kept in the page: the server answers.
		expect(input.getAttribute('accept')).toBeNull();
		await fireEvent.change(input, {
			target: {
				files: [new File(['x'], 'a.zip', { type: 'application/zip' })]
			}
		});
		expect(await screen.findByRole('alert')).toHaveTextContent(PROBLEMS['storage.not_public_type']);
		const up = calls.find((c) => c.url.endsWith('/v1/storage/uploads'))!;
		expect(JSON.parse(up.body!).kind).toBe('media');
	});
});
