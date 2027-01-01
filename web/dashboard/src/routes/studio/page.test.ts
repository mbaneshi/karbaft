/**
 * What `/studio` does today, pinned before its document: waiting, the
 * carousels, none yet, failed, no right, module off, and starting one.
 */
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn(), createEntity: vi.fn() }));

import { goto } from '$app/navigation';
import { base } from '$app/paths';
import { Problem } from '$lib/api';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { jalali } from '$lib/jalali';
import { problemMessage } from '$lib/messages';
import { KIT } from '$lib/messages/kit';
import { STUDIO } from './messages';
import Studio from './+page.svelte';

const studio = (on: boolean) =>
	vi.mocked(mods.modules).mockResolvedValue(on ? ([{ id: 'studio', enabled: true, entities: [{ type: 'studio_composition' }] }] as never) : []);
const row = (id: string, title: string) => ({ id, version: 1, data: { title }, updated_at: '2026-12-01T00:00:00Z' });
const forbidden = new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' });
const newButton = () => screen.getByRole('button', { name: STUDIO.newCarousel });

beforeAll(() => {
	HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
		this.open = true;
	};
	HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
		this.open = false;
	};
});
beforeEach(() => {
	vi.resetAllMocks();
	studio(true);
	vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('a', 'دندان'), row('b', 'وقت')], next: null });
});

describe('the studio’s list', () => {
	it('waits under its title', async () => {
		vi.mocked(mods.modules).mockReturnValue(new Promise(() => {}));
		const { container } = render(Studio);
		expect((await screen.findByRole('heading', { level: 1 })).textContent).toBe(STUDIO.title);
		expect(screen.queryByTestId('carousels')).toBeNull();
		expect(container.textContent).toContain(STUDIO.intro);
	});

	it('lists each carousel, newest change first, with its day and its own page', async () => {
		render(Studio);
		const items = within(await screen.findByTestId('carousels')).getAllByRole('listitem');
		expect(items).toHaveLength(2);
		expect(within(items[0]).getByRole('link', { name: 'دندان' }).getAttribute('href')).toBe(`${base}/studio/a`);
		expect(items[0].textContent).toContain(jalali('2026-12-01T00:00:00Z'));
		expect(entities.listEntities).toHaveBeenCalledWith('studio_composition', { sort: 'updated_at', desc: true, limit: 100 });
	});

	it('with none says how to start', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Studio);
		expect(await screen.findByText(STUDIO.none)).toBeTruthy();
		expect(screen.getByText(STUDIO.noneText)).toBeTruthy();
		expect(newButton()).toBeEnabled();
	});

	it('failed: says why and reads again', async () => {
		vi.mocked(entities.listEntities).mockRejectedValueOnce(new TypeError('offline'));
		render(Studio);
		await fireEvent.click(await screen.findByRole('button', { name: KIT.retry }));
		expect(await screen.findByTestId('carousels')).toBeTruthy();
	});

	it('no right: the route’s own words with «again»; the new button is still offered', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(forbidden);
		render(Studio);
		expect(await screen.findByText(problemMessage(forbidden))).toBeTruthy();
		expect(screen.getByRole('button', { name: KIT.retry })).toBeTruthy();
		expect(newButton()).toBeEnabled();
	});

	it('module off: says so, asks for no rows, and nothing can be started', async () => {
		studio(false);
		render(Studio);
		expect(await screen.findByText(STUDIO.off)).toBeTruthy();
		expect(newButton()).toBeDisabled();
		expect(entities.listEntities).not.toHaveBeenCalled();
	});

	it('starts a carousel from its name and opens it', async () => {
		vi.mocked(entities.createEntity).mockResolvedValue({ id: 'c' } as never);
		render(Studio);
		await screen.findByTestId('carousels');
		await fireEvent.click(newButton());
		await fireEvent.input(screen.getByLabelText(new RegExp(STUDIO.name), { selector: 'input' }), { target: { value: ' تازه ' } });
		await fireEvent.submit(document.getElementById('studio-new')!);
		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith(`${base}/studio/c`));
		expect(entities.createEntity).toHaveBeenCalledWith('studio_composition', { title: 'تازه' });
	});

	it('says in the form why one could not be started', async () => {
		vi.mocked(entities.createEntity).mockRejectedValue(forbidden);
		render(Studio);
		await screen.findByTestId('carousels');
		await fireEvent.click(newButton());
		await fireEvent.input(screen.getByLabelText(new RegExp(STUDIO.name), { selector: 'input' }), { target: { value: 'تازه' } });
		await fireEvent.submit(document.getElementById('studio-new')!);
		expect(await screen.findByText(`${STUDIO.createFailed} ${problemMessage(forbidden)}`)).toBeTruthy();
		expect(goto).not.toHaveBeenCalled();
	});
});
