import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import ScreenRefused from './ScreenRefused.svelte';

afterEach(() => {
	sessionStorage.clear();
	vi.unstubAllGlobals();
});

it('offers one reload, then names the screen; it never reloads by itself', async () => {
	const reload = vi.fn();
	vi.stubGlobal('location', { ...location, reload });
	const first = render(ScreenRefused, { screen: 'operator-home' });
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	expect(reload).not.toHaveBeenCalled();
	await fireEvent.click(screen.getByRole('button', { name: KIT.screenReload }));
	expect(reload).toHaveBeenCalledOnce();
	first.unmount();
	render(ScreenRefused, { screen: 'operator-home' });
	expect(screen.getByText(KIT.screenNotShown('operator-home'))).toBeInTheDocument();
	expect(screen.queryByRole('button')).toBeNull();
});
