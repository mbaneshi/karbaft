import { render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import { SCREENS } from '$lib/screens/all';
import ScreenFrame from './ScreenFrame.svelte';

const root = SCREENS['bazdid-overview'].root;
const failed = { root, status: 'error' as const, error: 'x', onretry: () => {} };

it('a failed screen says so in each block, with a retry', () => {
	render(ScreenFrame, failed);
	expect(screen.getAllByRole('alert')).toHaveLength(2);
	expect(screen.getAllByRole('button')).toHaveLength(2);
});

it('a screen with a read has waiting without any `states`', () => {
	const { container } = render(ScreenFrame, { root, status: 'loading' });
	expect(container.querySelectorAll('.skeleton')).toHaveLength(2);
});
