import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';

vi.mock('$lib/api/channels', async (orig) => ({
	...(await orig<typeof import('$lib/api/channels')>()),
	channelsThreads: vi.fn(() => Promise.resolve({ items: [] }))
}));
vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn(() => Promise.reject(new Error('x'))) }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn() }));

import { Problem } from '$lib/api';
import * as entities from '$lib/api/entities';
import { CHANNELS } from '$lib/messages/channels';
import Page from './+page.svelte';

it('a contact search that fails is not called an empty one', async () => {
	vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 500, title: 'x', detail: 'x' }));
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: CHANNELS.newConversation }));
	expect(await screen.findByRole('button', { name: /تلاش/ })).toBeTruthy();
	expect(screen.queryByText(CHANNELS.noContacts)).toBeNull();
});
