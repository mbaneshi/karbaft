import { render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: async () => ({ items: [], next: null }) }));

import { CHARGES } from '../messages';
import Page from './+page.svelte';

describe.each([
	['the page', false],
	['its document', true]
])('the page’s one main heading: %s', (_, tree) => {
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has exactly one', async () => {
		if (tree) localStorage.setItem('karb.screens.tree', '1');
		render(Page);
		// The body first: the head may be drawn before the piece has arrived.
		await screen.findByText(CHARGES.noBuilding);
		expect(document.querySelectorAll('h1')).toHaveLength(1);
		expect(document.querySelector('.page-header .actions')).toBeNull();
	});
});
