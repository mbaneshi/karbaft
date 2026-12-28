import { render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import OperatorHome from './OperatorHome.svelte';

vi.mock('$lib/screens/operator-home', async (original) => {
	const real = await original<typeof import('$lib/screens/operator-home')>();
	const doc = real.OPERATOR_HOME;
	return { OPERATOR_HOME: { ...doc, root: { ...doc.root, props: { title: 'text:home.x' } } } };
});

it('a refused operator home says so and shows no key to a person', () => {
	const { container } = render(OperatorHome);
	expect(screen.getByText(KIT.screenNewer)).toBeInTheDocument();
	expect(container.textContent).not.toContain('text:');
});
