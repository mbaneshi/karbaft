import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/agent', async (orig) => {
	const real = await orig<typeof import('$lib/api/agent')>();
	return { ...real, approveChangeset: vi.fn(), rejectChangeset: vi.fn() };
});

import * as api from '$lib/api/agent';
import { Problem } from '$lib/api';
import ChangesetCard from './ChangesetCard.svelte';
import type { ChangesetView } from './types';
import { UI } from '$lib/messages/ui';

const page = (title: string) => ({
	slug: 'home',
	title: 'خانه',
	published: true,
	doc: { sections: [{ blocks: [{ id: 'hero', type: 'hero', props: { title } }] }] }
});
const view = (over: Partial<ChangesetView> = {}): ChangesetView => ({
	id: 'c1',
	status: 'proposed',
	summary: 'تغییر عنوان',
	changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: page('قدیمی'), after: page('جدید') }],
	stale: false,
	...over
});

beforeEach(() => vi.resetAllMocks());

describe('ChangesetCard', () => {
	it('renders before/after for a changed hero title', () => {
		render(ChangesetCard, { changeset: view() });
		expect(screen.getByText('قدیمی')).toBeInTheDocument();
		expect(screen.getByText('جدید')).toBeInTheDocument();
		expect(screen.getByText('تغییر عنوان')).toBeInTheDocument();
		const link = screen.getByRole('link', { name: 'پیش‌نمایش' });
		expect(link).toHaveAttribute('href', '/v1/changesets/c1/preview/p1');
		expect(link).toHaveAttribute('target', '_blank');
	});

	it('says when a file had a part in the change', () => {
		render(ChangesetCard, { changeset: view({ from_file: true }) });
		expect(screen.getByRole('note')).toHaveTextContent('بر پایهٔ یک فایل پیوست');
	});

	it('approve calls api and shows published state', async () => {
		vi.mocked(api.approveChangeset).mockResolvedValue(view({ status: 'approved' }));
		render(ChangesetCard, { changeset: view() });
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		await waitFor(() => expect(screen.getByText(/منتشر شد/)).toBeInTheDocument());
		expect(api.approveChangeset).toHaveBeenCalledWith('c1');
		expect(screen.getByRole('link', { name: 'دیدن صفحه' })).toHaveAttribute('href', '/');
	});

	it.each(['تأیید و انتشار', 'رد'])('a decision that fails keeps the focus on its button, and is sent once: %s', async (name) => {
		const send = vi.mocked(name === 'رد' ? api.rejectChangeset : api.approveChangeset);
		let fail = (_: Error) => {};
		send.mockReturnValue(new Promise((_, reject) => (fail = reject)));
		render(ChangesetCard, { changeset: view() });
		const pressed = screen.getByRole('button', { name });
		const other = screen.getByRole('button', { name: name === 'رد' ? 'تأیید و انتشار' : 'رد' });
		pressed.focus();
		await fireEvent.click(pressed);
		expect(pressed).toHaveAttribute('aria-busy', 'true');
		expect(pressed).toHaveFocus();
		expect(other).toBeDisabled();
		await fireEvent.click(pressed);
		fail(new Error('offline'));
		expect(await screen.findByRole('alert')).toBeInTheDocument();
		expect(pressed).toHaveFocus();
		expect(pressed).not.toHaveAttribute('aria-busy');
		expect(other).toBeEnabled();
		expect(send).toHaveBeenCalledOnce();
	});

	it('stale shows Persian message and keeps buttons', async () => {
		vi.mocked(api.approveChangeset).mockRejectedValue(
			new Problem({ status: 409, title: 'x', detail: 'x', code: 'changeset.stale' })
		);
		render(ChangesetCard, { changeset: view() });
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		await waitFor(() =>
			expect(screen.getByRole('alert')).toHaveTextContent('صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.')
		);
		expect(screen.getByRole('button', { name: 'تأیید و انتشار' })).toBeInTheDocument();
		expect(screen.getByRole('button', { name: 'رد' })).toBeInTheDocument();
	});

	it('shows page-level slug and published changes as before/after', () => {
		const before = page('یکسان');
		const after = { ...page('یکسان'), slug: 'about', published: false };
		render(ChangesetCard, {
			changeset: view({
				ops: [{ command: 'page.update', input: { id: 'p1', data: after } }],
				changes: [{ page_id: 'p1', slug: 'about', base_version: 1, before, after }]
			})
		});
		const slug = screen.getByTestId('field-slug');
		expect(slug).toHaveTextContent('پیش از این: home');
		expect(slug).toHaveTextContent('پیشنهاد: about');
		const published = screen.getByTestId('field-published');
		expect(published).toHaveTextContent('پیش از این: بله');
		expect(published).toHaveTextContent('پیشنهاد: خیر');
		expect(screen.queryByTestId('field-title')).toBeNull();
		expect(screen.queryByTestId('other-ops')).toBeNull();
	});

	it('shows a page title change', () => {
		const after = { ...page('قدیمی'), title: 'درباره‌ی ما' };
		render(ChangesetCard, {
			changeset: view({ changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: page('قدیمی'), after }] })
		});
		const title = screen.getByTestId('field-title');
		expect(title).toHaveTextContent('پیش از این: خانه');
		expect(title).toHaveTextContent('پیشنهاد: درباره‌ی ما');
	});

	it('lists ops the preview does not show', () => {
		render(ChangesetCard, {
			changeset: view({
				ops: [
					{ command: 'page.set_block', input: { page_id: 'p1', block_id: 'hero', props: { title: 'جدید' } } },
					{ command: 'settings.update', input: { group: 'notify' } },
					{ command: 'page.set_block', input: { page_id: 'gone', block_id: 'hero', props: {} } },
					{ command: 'page.create', input: { data: page('x') } }
				]
			})
		});
		const other = screen.getByTestId('other-ops');
		expect(other).toHaveTextContent('settings.update');
		expect(other).toHaveTextContent('page.create');
		expect(other.querySelectorAll('li')).toHaveLength(3);
	});

	it('does not list a created page that the preview shows', () => {
		const created = { ...page('تازه'), slug: 'new' };
		render(ChangesetCard, {
			changeset: view({
				ops: [{ command: 'page.create', input: { data: created } }],
				changes: [{ page_id: 'new-0', slug: 'new', base_version: 0, before: null, after: created }]
			})
		});
		expect(screen.queryByTestId('other-ops')).toBeNull();
		expect(screen.getByTestId('field-slug')).toHaveTextContent('پیشنهاد: new');
	});

	it('shows the stale message up front', () => {
		render(ChangesetCard, { changeset: view({ stale: true }) });
		expect(screen.getByRole('alert')).toBeInTheDocument();
	});

	it('shows a removed and a moved block of a page change', () => {
		const t = (id: string) => ({ id, type: 'text', props: { markdown: id } });
		const before = { ...page('یکسان'), doc: { sections: [{ blocks: [t('a'), t('b'), t('c')] }] } };
		const after = { ...page('یکسان'), doc: { sections: [{ blocks: [t('c'), t('a')] }] } };
		render(ChangesetCard, {
			changeset: view({
				ops: [{ command: 'page.change', input: { page_id: 'p1', version: 1, ops: [] } }],
				changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before, after }]
			})
		});
		const items = [...document.querySelectorAll('.blocks li')].map((li) => li.textContent ?? '');
		expect(items.find((x) => x.includes('b'))).toContain('حذف‌شده');
		expect(items.find((x) => x.includes('c'))).toContain('جابه‌جاشده');
		expect(items.some((x) => x.includes('a'))).toBe(false);
	});

	it('counts a page.change op as shown when its page is in the changes', () => {
		render(ChangesetCard, {
			changeset: view({
				ops: [
					{ command: 'page.change', input: { page_id: 'p1', version: 1, ops: [] } },
					{ command: 'page.change', input: { page_id: 'gone', version: 1, ops: [] } }
				]
			})
		});
		const other = screen.getByTestId('other-ops');
		expect(other.querySelectorAll('li')).toHaveLength(1);
	});

	it('a binding change is shown on the card', () => {
		const grid = (bind?: Record<string, unknown>) => ({
			slug: 'home',
			title: 'خانه',
			published: true,
			doc: { sections: [{ blocks: [{ id: 'grid', type: 'shop_products', props: {}, ...(bind ? { bind } : {}) }] }] }
		});
		render(ChangesetCard, {
			changeset: view({
				changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: grid(), after: grid({ from: 'shop.products', limit: 2 }) }]
			})
		});
		const row = screen.getByTestId('bind-grid');
		expect(row).toHaveTextContent('داده‌ها');
		expect(row).toHaveTextContent('{"from":"shop.products","limit":2}');
	});

	it('an action change is shown on the card', () => {
		const contact = (on?: Record<string, unknown>) => ({
			slug: 'contact',
			title: 'تماس',
			published: true,
			doc: { sections: [{ blocks: [{ id: 'f', type: 'form', props: { target: 'lead' }, ...(on ? { on } : {}) }] }] }
		});
		const on = { submit: { command: 'lead.intake', input: { name: '{{form.name}}' } } };
		render(ChangesetCard, {
			changeset: view({
				changes: [{ page_id: 'p1', slug: 'contact', base_version: 1, before: contact(), after: contact(on) }]
			})
		});
		const row = screen.getByTestId('on-f');
		expect(row).toHaveTextContent(UI.actData);
		expect(row).toHaveTextContent('lead.intake');
		expect(row).toHaveTextContent('{{form.name}}');
	});

	it('a saved piece is shown, not flagged as unseen', () => {
		const piece = { type: 'lib_x', version: 1, label: 'کادر تیتر', region: 'page', schema: {}, variants: [], slots: [], fixtures: [] };
		render(ChangesetCard, {
			changeset: view({
				ops: [
					{ command: 'composition.save', input: { piece: { ...piece, version: 0 }, base_version: 0 } },
					{ command: 'page.change', input: { page_id: 'p1', version: 1, ops: [] } }
				],
				pieces: [piece]
			})
		});
		expect(screen.queryByTestId('other-ops')).toBeNull();
		expect(screen.getByTestId('piece-lib_x')).toHaveTextContent('قطعهٔ تازه: کادر تیتر، نسخهٔ ۱');
	});

	it('pins show their versions', () => {
		const at = (version: number) => ({
			slug: 'home',
			title: 'خانه',
			published: true,
			doc: { sections: [{ blocks: [{ id: 'pr1', type: 'lib_x', version, props: { title: 'یک' } }] }] }
		});
		render(ChangesetCard, {
			changeset: view({ changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: at(1), after: at(2) }] })
		});
		expect(screen.getByTestId('pin-pr1')).toHaveTextContent('lib_x: نسخهٔ ۱ به ۲');
	});
});
