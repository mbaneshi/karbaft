import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeAll, afterEach, expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import { HOME } from '$lib/messages/home';
import { reloadedFor } from '$lib/view/refused';
import OperatorHome from './OperatorHome.svelte';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const tree = vi.hoisted(() => ({ fails: true, drawn: 0 }));
// a tree that passes the short check and fails as it draws, while told to
vi.mock('$lib/view/ViewTree.svelte', () => ({
	default: () => {
		if (tree.fails) throw new Error('cannot draw');
		tree.drawn++;
	}
}));
vi.mock('../fleet/NewRequests.svelte', () => ({
	default: (anchor: Comment) => anchor.before('the new requests')
}));

afterEach(() => {
	tree.fails = true;
	tree.drawn = 0;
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

it('keeps the list of requests while the tree fails, and refresh draws the tree anew', async () => {
	const { container } = render(OperatorHome);
	expect(container.textContent).toContain('the new requests');
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	tree.fails = false;
	await fireEvent.click(screen.getByRole('button', { name: HOME.refresh }));
	expect(tree.drawn).toBe(1);
	expect(screen.queryByText(KIT.screenNewer)).toBeNull();
});
