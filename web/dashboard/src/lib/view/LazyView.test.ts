import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { NETWORK_ERROR } from '$lib/api';
import { KIT } from '$lib/messages/kit';
import LazyView, { bring } from './LazyView.svelte';
import StatCard from '$lib/components/data/StatCard.svelte';

const props = { label: 'بازدید', value: 7 };

describe('a view loaded when a document names it', () => {
	it('shows the waiting lines until its code is here, then the view', async () => {
		let arrive!: (v: { default: typeof StatCard }) => void;
		const load = () => new Promise<{ default: typeof StatCard }>((r) => (arrive = r));
		render(LazyView, { props: { load, props } });
		expect(screen.getByRole('status')).toHaveTextContent(KIT.loading);
		arrive({ default: StatCard });
		expect(await screen.findByText('بازدید')).toBeInTheDocument();
		expect(screen.queryByText(KIT.loading)).toBeNull();
	});

	it('stands at once when its code has arrived before', async () => {
		const load = vi.fn(async () => ({ default: StatCard }));
		await bring(load);
		render(LazyView, { props: { load, props } });
		expect(screen.getByText('بازدید')).toBeInTheDocument();
		expect(load).toHaveBeenCalledTimes(1);
	});

	it('says so, with another try, when its code does not arrive', async () => {
		render(LazyView, { props: { load: () => Promise.reject(new Error('gone')), props } });
		expect(await screen.findByText(NETWORK_ERROR)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: KIT.retry })).toBeInTheDocument();
	});
});
