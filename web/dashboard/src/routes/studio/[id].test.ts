/**
 * What `/studio/[id]` does today, pinned before its document: waiting, the
 * pages, a save on the version it holds, a conflict, a failed load, a
 * carousel it cannot edit, and the export.
 */
import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
vi.mock('$app/state', () => ({ page: { params: { id: 'a' }, url: new URL('http://x/admin/studio/a') } }));
vi.mock('./data', async (orig) => ({
	...(await orig<object>()),
	loadCarousel: vi.fn(),
	change: vi.fn(),
	exportCarousel: vi.fn(),
	siteColors: vi.fn(),
	previewBlob: vi.fn()
}));

import { base } from '$app/paths';
import { Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
import { signInAgain } from '$lib/signInAgain.svelte';
import * as data from './data';
import type { Composition } from './logic';
import { STUDIO } from './messages';
import Carousel from './[id]/+page.svelte';

const item = (id: string, page: number, text: string) => ({ id, at: { page }, content: { type: 'text' as const, text }, props: {} });
const doc = (kind: Composition['kind'] = 'paged'): Composition => ({
	format: 1,
	kind,
	tracks: [
		{ id: 'title', kind: 'visual', items: [item('t-a', 0, 'یک'), item('t-b', 1, 'دو')] },
		{ id: 'body', kind: 'visual', items: [item('b-a', 0, 'بدنه')] }
	]
});
const gone = new Problem({ status: 404, code: 'entity.not_found', title: '', detail: '' });
const stale = new Problem({ status: 409, code: 'entity.conflict', title: '', detail: '' });
const exportButton = () => screen.getByRole('button', { name: STUDIO.export });
const titled = () => screen.findByRole('heading', { level: 1, name: 'دندان' });
const type = async (value: string) => fireEvent.input(screen.getByLabelText(STUDIO.pageTitle), { target: { value } });

beforeAll(() => {
	Element.prototype.scrollIntoView ??= () => {};
});
beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(data.loadCarousel).mockResolvedValue({ version: 3, title: 'دندان', document: doc() });
	vi.mocked(data.siteColors).mockResolvedValue([]);
	vi.mocked(data.previewBlob).mockReturnValue(new Promise(() => {}));
});

describe('a carousel’s page', () => {
	it('waits under the studio’s title', () => {
		vi.mocked(data.loadCarousel).mockReturnValue(new Promise(() => {}));
		render(Carousel);
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(STUDIO.title);
		expect(screen.queryByTestId('pages')).toBeNull();
	});

	it('is titled by the carousel, says it is saved, and leads back', async () => {
		render(Carousel);
		await titled();
		expect(screen.getByTestId('save-status').textContent).toContain(STUDIO.saved);
		expect(screen.getByRole('link', { name: STUDIO.back }).getAttribute('href')).toBe(`${base}/studio`);
		expect(screen.getByTestId('pages').querySelectorAll('li')).toHaveLength(2);
		expect(screen.getByLabelText(STUDIO.pageTitle)).toHaveProperty('value', 'یک');
	});

	it('saves a moment after typing, on the version it holds, and not before exporting', async () => {
		vi.mocked(data.change).mockResolvedValue({ id: 'a', version: 4, pages: 2 });
		render(Carousel);
		await titled();
		await type('تازه');
		expect(screen.getByTestId('save-status').textContent).toContain(STUDIO.unsaved);
		expect(exportButton()).toHaveProperty('disabled', true);
		await vi.waitFor(() => expect(data.change).toHaveBeenCalledWith('a', 3, expect.any(Array)), { timeout: 3000 });
		await vi.waitFor(() => expect(exportButton()).toHaveProperty('disabled', false));
	});

	it('stops at a conflict and reads again when asked', async () => {
		vi.mocked(data.change).mockRejectedValue(stale);
		render(Carousel);
		await titled();
		await type('تازه');
		await screen.findByText(STUDIO.conflict, {}, { timeout: 3000 });
		expect(screen.getByRole('button', { name: STUDIO.addPage })).toHaveProperty('disabled', true);
		expect(data.loadCarousel).toHaveBeenCalledTimes(1);
	});

	it('shows a failed load under the studio’s title', async () => {
		vi.mocked(data.loadCarousel).mockRejectedValue(gone);
		render(Carousel);
		await screen.findByText(problemMessage(gone));
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(STUDIO.title);
	});

	it('only shows a carousel made with another tool', async () => {
		vi.mocked(data.loadCarousel).mockResolvedValue({ version: 1, title: 'دندان', document: doc('timed') });
		render(Carousel);
		await titled();
		expect(screen.getByText(STUDIO.notEditable)).toBeTruthy();
		expect(screen.queryByLabelText(STUDIO.pageTitle)).toBeNull();
		expect(screen.getByRole('button', { name: STUDIO.addPage })).toHaveProperty('disabled', true);
	});

	it('lists the files an export made', async () => {
		vi.mocked(data.exportCarousel).mockResolvedValue({ id: 'a', version: 3, files: [{ id: 'f1', page: 0, filename: 'p1.png', size_bytes: 10 }] });
		render(Carousel);
		await titled();
		await fireEvent.click(exportButton());
		expect((await screen.findByTestId('exported')).textContent).toContain('p1.png');
	});
	it('a save that failed has a button beside it, and tries once by itself for whoever asks it to', async () => {
		vi.mocked(data.change).mockRejectedValueOnce(new Problem({ status: 401, title: '', detail: '' })).mockResolvedValue({ id: 'a', version: 4, pages: 2 });
		render(Carousel);
		await titled();
		await type('تازه');
		await screen.findByRole('button', { name: STUDIO.saveAgain }, { timeout: 3000 });
		expect(data.change).toHaveBeenCalledTimes(1);
		signInAgain.self?.();
		await vi.waitFor(() => expect(screen.getByTestId('save-status').textContent).toContain(STUDIO.saved));
		expect(data.change).toHaveBeenCalledTimes(2);
		expect(screen.queryByRole('button', { name: STUDIO.saveAgain })).toBeNull();
	});

});
