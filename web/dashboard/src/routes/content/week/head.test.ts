import { render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: async () => ({ bale_bot: false }) }));
vi.mock('./logic', async (orig) => ({ ...(await orig<object>()), loadWeek: async () => ({ today: '2026-12-12', days: [], missed: [], posts: [], channel: true }) }));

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
		// The body first: the head is the piece's own, and the piece may arrive late.
		await screen.findByRole('heading', { level: 1 });
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});
});
