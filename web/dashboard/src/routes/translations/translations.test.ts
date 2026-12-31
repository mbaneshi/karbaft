import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/settings', () => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn() }));
vi.mock('$lib/api/translations', async (orig) => {
	const real = await orig<typeof import('$lib/api/translations')>();
	return { ...real, translationView: vi.fn(), setTranslation: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as settings from '$lib/api/settings';
import * as api from '$lib/api/translations';
import { TRANSLATIONS as T } from '$lib/messages/translations';
import Page from './+page.svelte';

beforeEach(() => vi.resetAllMocks());

function setup(enabled: string[]) {
	vi.mocked(settings.getSettings).mockResolvedValue({ value: { base: 'fa', enabled }, version: 1 });
	vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
}

describe.each([
	['the page', false],
	['its document', true]
])('translations screen: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem('karb.screens.tree', '1') : localStorage.removeItem('karb.screens.tree')));
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has exactly one main heading', async () => {
		setup([]);
		render(Page);
		await screen.findByTestId('no-language');
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

	it('lists the posts as targets too', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue({ value: { base: 'fa', enabled: ['en'] }, version: 1 });
		vi.mocked(entities.listEntities).mockImplementation(async (type: string) => ({
			items: type === 'post' ? [{ id: 'p1', version: 1, data: { title: 'نخستین', slug: 'first' } }] : [],
			next: null
		}));
		vi.mocked(api.translationView).mockResolvedValue({ published: false, fields: [] });
		render(Page);
		await waitFor(() => expect(screen.getByRole('button', { name: T.post('نخستین') })).toBeInTheDocument());
	});

	it('says so when no second language is on', async () => {
		setup([]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('no-language')).toBeInTheDocument());
		// The hint leads to the screen that switches a language on.
		expect(screen.getByRole('link', { name: T.toLanguages })).toHaveAttribute('href', expect.stringMatching(/\/languages$/));
	});

	it('shows base text beside the translation, with progress, and saves only what changed', async () => {
		setup(['en']);
		vi.mocked(api.translationView).mockResolvedValue({
			published: false,
			fields: [
				{ path: 'name', base: 'فرزانیکا', text: null, state: 'missing' },
				{ path: 'tagline', base: 'شعار', text: 'Slogan', state: 'done' },
				{ path: 'old', base: null, text: 'Old', state: 'orphan' }
			]
		});
		vi.mocked(api.setTranslation).mockResolvedValue({});
		render(Page);
		await waitFor(() => expect(screen.getByTestId('progress')).toHaveTextContent(T.progress(1, 2)));
		expect(screen.getByText('فرزانیکا')).toBeInTheDocument();
		expect(screen.getByTestId('orphans')).toHaveTextContent(T.orphans(1));
		const box = screen.getAllByRole('textbox')[0];
		expect(box).toHaveAttribute('dir', 'ltr');
		await fireEvent.input(box, { target: { value: 'Farzanica' } });
		await fireEvent.click(screen.getByRole('button', { name: T.save }));
		await waitFor(() => expect(api.setTranslation).toHaveBeenCalled());
		expect(api.setTranslation).toHaveBeenCalledWith({
			target_type: 'settings',
			target_id: 'site',
			lang: 'en',
			fields: { name: 'Farzanica' },
			published: false
		});
	});
});
