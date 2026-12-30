import { render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';

vi.mock('$app/state', () => ({ page: { url: new URL('http://x/bazdid') } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/bazdid', async (original) => ({
	...(await original<typeof import('$lib/api/bazdid')>()),
	overview: vi.fn(() => new Promise(() => {}))
}));
// a tree that passes the short check and fails as it draws
vi.mock('$lib/view/ScreenFrame.svelte', () => ({
	default: () => {
		throw new Error('cannot draw');
	}
}));

import { KIT } from '$lib/messages/kit';
import { reloadedFor } from '$lib/view/refused';
import Overview from './+page.svelte';

afterEach(() => sessionStorage.clear());

it('offers one reload for a tree that fails as it draws, and after it names the screen', () => {
	const first = render(Overview);
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	first.unmount();
	reloadedFor('bazdid-overview').set();
	render(Overview);
	expect(screen.getByText(KIT.screenNotShown('bazdid-overview'))).toBeInTheDocument();
});
