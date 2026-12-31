// What `/files` also does today, beside `files.test.ts`: waiting, a failed read, the next
// page, an upload that arrives or fails, and a link that is taken back.
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/storage', async (orig) => {
	const real = await orig<typeof import('$lib/api/storage')>();
	return { ...real, listFiles: vi.fn(), quota: vi.fn(), shares: vi.fn(), revokeShare: vi.fn(), uploadFile: vi.fn() };
});

import * as api from '$lib/api/storage';
import { FILES } from '$lib/messages/files';
import Page from './+page.svelte';

const file = (id: string, filename: string): api.StoredFile => ({ id, subject_id: 'site', kind: 'file', filename, content_type: 'application/pdf', size_bytes: 10, state: 'ready', created_at: '2026-12-07T10:00:00.000Z', expires_at: null });
const QUOTA = { subject_id: 'site', max_bytes: 1024, used_bytes: 10, reserved_bytes: 0, available_bytes: 1014, max_file_bytes: 1024, max_small_bytes: 1024, backend: 'local' } as api.Quota;

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.quota).mockResolvedValue(QUOTA);
	vi.mocked(api.listFiles).mockResolvedValue({ items: [file('a', 'یک.pdf')], next: null });
});

const pick = () => fireEvent.change(screen.getByTestId('file-input'), { target: { files: [new File(['x'], 'نو.pdf')] } });

describe('the files page, as it is today', () => {
	it('waits under its head, with the upload button already there', async () => {
		vi.mocked(api.listFiles).mockReturnValue(new Promise(() => {}));
		render(Page);
		expect(await screen.findByRole('heading', { name: FILES.title })).toBeInTheDocument();
		expect(await screen.findByRole('button', { name: FILES.upload })).toBeInTheDocument();
		expect(screen.queryByTestId('empty')).toBeNull();
		expect(screen.queryByTestId('quota')).toBeNull();
	});

	it('says a failed read and reads again when asked', async () => {
		vi.mocked(api.listFiles).mockRejectedValueOnce(new TypeError('offline'));
		render(Page);
		await fireEvent.click(within(await screen.findByRole('alert')).getByRole('button'));
		expect(await screen.findByText('یک.pdf')).toBeInTheDocument();
	});

	it('asks for the next page after the last one, and adds to the list', async () => {
		vi.mocked(api.listFiles).mockResolvedValueOnce({ items: [file('a', 'یک.pdf')], next: 'n1' }).mockResolvedValueOnce({ items: [file('b', 'دو.pdf')], next: null });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: FILES.more }));
		expect(await screen.findByText('دو.pdf')).toBeInTheDocument();
		expect(screen.getByText('یک.pdf')).toBeInTheDocument();
		expect(api.listFiles).toHaveBeenLastCalledWith('n1');
		expect(screen.queryByRole('button', { name: FILES.more })).toBeNull();
	});

	it('uploads the picked file and reads the list again', async () => {
		vi.mocked(api.uploadFile).mockResolvedValue(undefined as never);
		render(Page);
		await screen.findByText('یک.pdf');
		await pick();
		await waitFor(() => expect(api.listFiles).toHaveBeenCalledTimes(2));
		expect(vi.mocked(api.uploadFile).mock.calls[0][0].name).toBe('نو.pdf');
	});

	it('says an upload that failed, over the list that stays', async () => {
		vi.mocked(api.uploadFile).mockRejectedValue(new api.UploadError('part', 500));
		render(Page);
		await screen.findByText('یک.pdf');
		await pick();
		expect(await screen.findByRole('alert')).toHaveTextContent(FILES.uploadFailed);
		expect(screen.getByText('یک.pdf')).toBeInTheDocument();
	});

	it('takes back a share link', async () => {
		vi.mocked(api.shares).mockResolvedValue({ items: [{ id: 's1', object_id: 'a', created_at: '2026-12-07T10:00:00.000Z', expires_at: '2026-12-08T10:00:00.000Z', max_downloads: null, downloads: 0, revoked: false }] });
		vi.mocked(api.revokeShare).mockResolvedValue(undefined as never);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: FILES.actions('یک.pdf') }));
		await fireEvent.click(await screen.findByRole('button', { name: FILES.share }));
		await fireEvent.click(await screen.findByRole('button', { name: FILES.revoke }));
		expect(await screen.findByText(FILES.revoked)).toBeInTheDocument();
		expect(api.revokeShare).toHaveBeenCalledWith('s1');
	});
});
