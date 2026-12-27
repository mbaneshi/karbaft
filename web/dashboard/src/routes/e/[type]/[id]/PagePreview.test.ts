import { PAGE_PREVIEW } from '$lib/messages/pagePreview';
import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/settings', async (orig) => ({ ...(await orig<typeof import('$lib/api/settings')>()), previewSite: vi.fn() }));

import { Problem } from '$lib/api';
import * as settings from '$lib/api/settings';
import PagePreview, { forgetKeptPreview } from './PagePreview.svelte';

const draft = (title: string) => ({ slug: 'home', title: 'خانه', doc: { sections: [{ blocks: [{ id: 'h', type: 'hero', props: { title } }] }] } });
const shown = (html: string) => ({ html, pages: [], colors: null });
const frame = () => screen.getByTitle(/پیش‌نمایش/) as HTMLIFrameElement;

beforeEach(() => {
	vi.useFakeTimers();
	vi.mocked(settings.previewSite).mockReset();
	forgetKeptPreview();
});
afterEach(() => vi.useRealTimers());

describe('page preview', () => {
	it('sends the unsaved page once for a burst of edits, and draws the answer', async () => {
		vi.mocked(settings.previewSite).mockResolvedValue(shown('<p>سلام</p>'));
		const { rerender } = render(PagePreview, { draft: draft('a') });
		await rerender({ draft: draft('ab') });
		await rerender({ draft: draft('abc') });
		await vi.advanceTimersByTimeAsync(400);
		expect(settings.previewSite).toHaveBeenCalledTimes(1);
		expect(vi.mocked(settings.previewSite).mock.calls[0][0]).toEqual({ draft_page: draft('abc') });
		expect(frame().srcdoc).toContain('سلام');
	});

	it('a preview mounted again for the same draft opens on the picture the first one had, not on «loading»', async () => {
		vi.mocked(settings.previewSite).mockResolvedValue(shown('<p>سلام دوباره</p>'));
		const first = render(PagePreview, { draft: draft('same') });
		await vi.advanceTimersByTimeAsync(400);
		expect(frame().srcdoc).toContain('سلام دوباره');
		// The editor draws it in one place when the window is wide and in another when it is not.
		first.unmount();
		render(PagePreview, { draft: draft('same') });
		expect(frame().srcdoc).toContain('سلام دوباره');
		expect(screen.queryByText(PAGE_PREVIEW.loading)).toBeNull();
	});

	it('does not show the picture of another draft while the new one is asked for', async () => {
		vi.mocked(settings.previewSite).mockResolvedValue(shown('<p>اول</p>'));
		const first = render(PagePreview, { draft: draft('one') });
		await vi.advanceTimersByTimeAsync(400);
		first.unmount();
		render(PagePreview, { draft: draft('two') });
		expect(screen.queryByTitle(/پیش‌نمایش/)).toBeNull();
		expect(screen.getByText(PAGE_PREVIEW.loading)).toBeTruthy();
	});

	it('keeps the last good frame while the draft is half-typed (422)', async () => {
		vi.mocked(settings.previewSite).mockResolvedValueOnce(shown('<p>خوب</p>'));
		const { rerender } = render(PagePreview, { draft: draft('a') });
		await vi.advanceTimersByTimeAsync(400);
		vi.mocked(settings.previewSite).mockRejectedValueOnce(new Problem({ status: 422, title: 'x', detail: 'x', code: 'validation.failed' }));
		await rerender({ draft: draft('') });
		await vi.advanceTimersByTimeAsync(400);
		expect(frame().srcdoc).toContain('خوب');
		expect(screen.queryByRole('status', { name: /خطا/ })).toBeNull();
		// It says why the picture does not follow the edit.
		expect(screen.getByRole('status').textContent).toContain('کامل نیست');
	});

	it('names the block and field the server refuses, and marks the old picture', async () => {
		vi.mocked(settings.previewSite).mockResolvedValueOnce(shown('<p>خوب</p>'));
		const blocks = [{ type: 'hero', label: 'سرصفحه', schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } } }] as never;
		const { rerender } = render(PagePreview, { draft: draft('a'), blocks });
		await vi.advanceTimersByTimeAsync(400);
		vi.mocked(settings.previewSite).mockRejectedValueOnce(
			new Problem({ status: 422, title: 'x', detail: 'x', error_codes: { '/doc/sections/0/blocks/0/props/title': 'maxLength' } })
		);
		await rerender({ draft: draft('b'), blocks });
		await vi.advanceTimersByTimeAsync(400);
		const said = screen.getByRole('status').textContent;
		expect(said).toContain('سرصفحه');
		expect(said).toContain('عنوان');
		expect(frame().closest('[data-width]')?.hasAttribute('data-stale')).toBe(true);
	});

	it('counts further refused fields, and does not mention a picture that is not there', async () => {
		vi.mocked(settings.previewSite).mockRejectedValue(
			new Problem({ status: 422, title: 'x', detail: 'x', error_codes: { '/doc/sections/0/blocks/0/props/title': 'maxLength', '/doc/sections/0/blocks/0/props/text': 'required' } })
		);
		render(PagePreview, { draft: draft('a') });
		await vi.advanceTimersByTimeAsync(400);
		const said = screen.getByRole('status').textContent;
		expect(said).toContain(PAGE_PREVIEW.more('۱'));
		expect(said).not.toContain(PAGE_PREVIEW.stale);
	});

	it('sends an optional field left empty as absent, as a save does', async () => {
		vi.mocked(settings.previewSite).mockResolvedValue(shown('<p>خانه</p>'));
		const doc = { sections: [{ blocks: [{ id: 'h', type: 'hero', props: { title: 'سلام', subtitle: '', cta: { label: '', href: '' } } }] }] };
		render(PagePreview, { draft: { slug: 'home', title: 'خانه', doc } });
		await vi.advanceTimersByTimeAsync(400);
		expect(vi.mocked(settings.previewSite).mock.calls[0][0]).toEqual({
			draft_page: { slug: 'home', title: 'خانه', doc: { sections: [{ blocks: [{ id: 'h', type: 'hero', props: { title: 'سلام', cta: {} } }] }] } }
		});
		expect(frame().srcdoc).toContain('خانه');
	});

	it('ignores an older answer that arrives after a newer one', async () => {
		let slow: (v: unknown) => void = () => {};
		vi.mocked(settings.previewSite)
			.mockImplementationOnce(() => new Promise((r) => (slow = r)) as never)
			.mockResolvedValueOnce(shown('<p>تازه</p>'));
		const { rerender } = render(PagePreview, { draft: draft('a') });
		await vi.advanceTimersByTimeAsync(400);
		await rerender({ draft: draft('b') });
		await vi.advanceTimersByTimeAsync(400);
		slow(shown('<p>کهنه</p>'));
		await vi.advanceTimersByTimeAsync(10);
		expect(frame().srcdoc).toContain('تازه');
		expect(frame().srcdoc).not.toContain('کهنه');
	});

	it('shows the page at phone or desktop width', async () => {
		vi.mocked(settings.previewSite).mockResolvedValue(shown('<p>x</p>'));
		render(PagePreview, { draft: draft('a') });
		await vi.advanceTimersByTimeAsync(400);
		const wrap = frame().closest('[data-width]') as HTMLElement;
		expect(wrap.dataset.width).toBe('desktop');
		await fireEvent.click(screen.getByRole('button', { name: 'گوشی' }));
		expect(wrap.dataset.width).toBe('phone');
	});
});
