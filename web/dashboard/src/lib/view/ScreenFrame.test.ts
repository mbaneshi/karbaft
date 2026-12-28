import { render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import { SCREENS } from '$lib/screens';
import ScreenFrame from './ScreenFrame.svelte';

const root = SCREENS['bazdid-overview'].root;
const failed = { root, status: 'error' as const, error: 'x', onretry: () => {} };

it('a failed page says it once per block, or once for the page when asked', () => {
	const perBlock = render(ScreenFrame, failed);
	expect(screen.getAllByRole('alert')).toHaveLength(2);
	perBlock.unmount();
	render(ScreenFrame, { ...failed, oneFailure: true });
	expect(screen.getAllByRole('alert')).toHaveLength(1);
	expect(screen.getAllByRole('button')).toHaveLength(1);
});

it('a screen with a read has waiting without any `states`', () => {
	const { container } = render(ScreenFrame, { root, status: 'loading' });
	expect(container.querySelectorAll('.skeleton')).toHaveLength(2);
});
