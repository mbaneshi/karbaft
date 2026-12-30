import { render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import OperatorHome from './OperatorHome.svelte';

afterEach(() => vi.restoreAllMocks());

it('a page that draws never touches storage, so a browser that refuses it loses nothing', () => {
	const spies = (['getItem', 'setItem', 'removeItem'] as const).map((m) =>
		vi.spyOn(Storage.prototype, m).mockImplementation((key: string) => {
			if (key.startsWith('karb.screens.')) throw new Error('refused');
			return null;
		})
	);
	const { container } = render(OperatorHome);
	expect(screen.queryByText(KIT.screenNewer)).toBeNull();
	expect(container.querySelector('h1')).not.toBeNull();
	const asked = spies.flatMap((s) => s.mock.calls.map((c) => c[0]));
	expect(asked.filter((k) => k.startsWith('karb.screens.'))).toEqual([]);
});
