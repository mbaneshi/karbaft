import { render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('../data', async (orig) => ({ ...(await orig<object>()), listUpTo: async () => ({ items: [], capped: false }) }));

import { ORDERS } from '../messages';
import Page from './+page.svelte';

describe.each([
	['the page', false],
	['its document', true]
])('the page’s one main heading: %s', (_, tree) => {
	beforeEach(() => {
		if (tree) localStorage.setItem('karb.screens.tree', '1');
	});
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has exactly one', async () => {
		render(Page);
		// The body first: the head may be drawn before the piece has arrived.
		await screen.findByText(ORDERS.emptyTitle);
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});
});
