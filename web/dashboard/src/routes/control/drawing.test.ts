import { render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import { reloadedFor } from '$lib/view/refused';
import OperatorHome from './OperatorHome.svelte';

// a tree that passes the short check and fails as it draws
vi.mock('$lib/view/ViewTree.svelte', () => ({
	default: () => {
		throw new Error('cannot draw');
	}
}));

afterEach(() => {
	sessionStorage.clear();
	vi.restoreAllMocks();
});

it('offers one reload for a tree that fails as it draws, and after it names the screen', () => {
	const first = render(OperatorHome);
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	first.unmount();
	reloadedFor('operator-home').set();
	render(OperatorHome);
	expect(screen.getByText(KIT.screenNotShown('operator-home'))).toBeInTheDocument();
});

it.each(['getItem', 'setItem'] as const)('a browser whose %s throws is given the name at once, not a reload for ever', (m) => {
	vi.spyOn(Storage.prototype, m).mockImplementation(() => {
		throw new Error('refused');
	});
	render(OperatorHome);
	expect(screen.getByText(KIT.screenNotShown('operator-home'))).toBeInTheDocument();
	expect(screen.queryByText(KIT.screenNewer)).toBeNull();
	expect(() => reloadedFor('operator-home').set()).not.toThrow();
});
