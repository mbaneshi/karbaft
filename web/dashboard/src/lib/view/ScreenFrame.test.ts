import { render, screen } from '@testing-library/svelte';
import { beforeAll, expect, it } from 'vitest';
import { SCREENS } from '$lib/screens';
import ScreenFrame from './ScreenFrame.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

// The frame's blocks (tabs, footnote) are the layout's to draw, not the page's.
const all = SCREENS['bazdid-overview'].root;
const root = { ...all, children: all.children!.filter((n) => !['view-tabs', 'view-range', 'view-footnote'].includes(n.type)) };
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
