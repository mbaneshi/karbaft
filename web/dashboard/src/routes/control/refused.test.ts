import { render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import OperatorHome from './OperatorHome.svelte';

vi.mock('$lib/screens', async (original) => {
	const real = await original<typeof import('$lib/screens')>();
	const doc = real.SCREENS['operator-home'];
	const wrong = { ...doc, root: { ...doc.root, props: { title: 'text:home.x' } } };
	return { ...real, SCREENS: { ...real.SCREENS, 'operator-home': wrong } };
});

it('a refused operator home says so and shows no key to a person', () => {
	const { container } = render(OperatorHome);
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	expect(container.textContent).not.toContain('text:');
});
