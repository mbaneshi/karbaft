import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/settings', () => ({ getSettings: vi.fn(), putSettings: vi.fn() }));

import { Problem } from '$lib/api';
import * as settings from '$lib/api/settings';
import { LANGUAGES as T } from '$lib/messages/languages';
import { menu } from './menu';
import Page from './+page.svelte';
import { phrase } from '$lib/phrase';

const stored = (enabled: string[], version = 3, base = 'fa') => ({ value: { base, enabled }, version });

beforeEach(() => vi.resetAllMocks());

describe('languages screen', () => {
	it('shows the main language and a switch for each other language', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored(['en']));
		render(Page);
		expect(await screen.findByRole('switch', { name: T.names.en })).toHaveAttribute('aria-checked', 'true');
		expect(screen.getByRole('switch', { name: T.names.ar })).toHaveAttribute('aria-checked', 'false');
		expect(screen.getByTestId('main-language')).toHaveTextContent(T.names.fa);
		// The main language is not a switch.
		expect(screen.queryByRole('switch', { name: T.names.fa })).toBeNull();
		expect(settings.getSettings).toHaveBeenCalledWith('languages');
		// A language is on, so the way to its translations is offered.
		expect(screen.getByRole('link', { name: T.toTranslations })).toHaveAttribute('href', expect.stringMatching(/\/translations$/));
	});

	it('saves a switch through the settings API with the version it read', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored(['en'], 3));
		vi.mocked(settings.putSettings).mockResolvedValue({ version: 4 });
		render(Page);
		await fireEvent.click(await screen.findByRole('switch', { name: T.names.ar }));
		// In the order shown, with the main language kept as it was.
		expect(settings.putSettings).toHaveBeenCalledWith('languages', { base: 'fa', enabled: ['ar', 'en'] }, 3);
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(phrase(T.switchedOn, { name: T.names.ar })));
		expect(screen.getByRole('switch', { name: T.names.ar })).toHaveAttribute('aria-checked', 'true');

		// The next save carries the new version.
		vi.mocked(settings.putSettings).mockResolvedValue({ version: 5 });
		await fireEvent.click(screen.getByRole('switch', { name: T.names.en }));
		expect(settings.putSettings).toHaveBeenLastCalledWith('languages', { base: 'fa', enabled: ['ar'] }, 4);
	});

	it('with no language on, offers no link to the translations', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored([], 0));
		render(Page);
		await screen.findByRole('switch', { name: T.names.ar });
		expect(screen.queryByRole('link', { name: T.toTranslations })).toBeNull();
	});

	it('a site written in another language is not offered that language again', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored([], 1, 'en'));
		render(Page);
		expect(await screen.findByRole('switch', { name: T.names.ar })).toBeInTheDocument();
		expect(screen.queryByRole('switch', { name: T.names.en })).toBeNull();
		expect(screen.getByTestId('main-language')).toHaveTextContent(T.names.en);
	});

	it('a site written in another language may switch Persian on', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored(['ar'], 2, 'en'));
		vi.mocked(settings.putSettings).mockResolvedValue({ version: 3 });
		render(Page);
		await fireEvent.click(await screen.findByRole('switch', { name: T.names.fa }));
		expect(settings.putSettings).toHaveBeenCalledWith('languages', { base: 'en', enabled: ['fa', 'ar'] }, 2);
	});

	it('keeps a language it does not offer when another one is switched', async () => {
		vi.mocked(settings.getSettings).mockResolvedValue(stored(['pt'], 3));
		vi.mocked(settings.putSettings).mockResolvedValue({ version: 4 });
		render(Page);
		await fireEvent.click(await screen.findByRole('switch', { name: T.names.en }));
		expect(settings.putSettings).toHaveBeenCalledWith('languages', { base: 'fa', enabled: ['en', 'pt'] }, 3);
		expect(screen.getByRole('switch', { name: T.names.pt })).toHaveAttribute('aria-checked', 'true');
	});

	it('on a conflict says so and shows what is stored now', async () => {
		vi.mocked(settings.getSettings).mockResolvedValueOnce(stored([], 3)).mockResolvedValueOnce(stored(['ar'], 4));
		vi.mocked(settings.putSettings).mockRejectedValue(new Problem({ status: 409, title: 'conflict', detail: '' }));
		render(Page);
		await fireEvent.click(await screen.findByRole('switch', { name: T.names.en }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent(T.conflict));
		expect(screen.getByRole('switch', { name: T.names.ar })).toHaveAttribute('aria-checked', 'true');
		expect(screen.getByRole('switch', { name: T.names.en })).toHaveAttribute('aria-checked', 'false');
	});

	it('is in the «سایت» section for whoever may change settings', () => {
		expect(menu).toMatchObject({ href: '/languages', section: 'site', permission: 'settings:write', label: T.nav });
	});
});
