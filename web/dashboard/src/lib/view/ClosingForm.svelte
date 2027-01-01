<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, listEntities } from '$lib/api/entities';
	import { ErrorPanel, Skeleton } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import CloseDayForm from '../../routes/appointments/closed/CloseDayForm.svelte';
	import { loadDay } from '../../routes/appointments/data';
	import { isOff, useScreen } from './screenState.svelte';

	/**
	 * A whole piece, the closed days' form moved here: it reads whom a day may
	 * be for, writes the day, and has the list beside it read again.
	 */
	let { list = listEntities, send = createEntity, dayOf = loadDay }: { list?: typeof listEntities; send?: typeof createEntity; dayOf?: typeof loadDay } = $props();

	const screen = useScreen();
	const LIST = JSON.stringify({ from: 'appointments.closures' });
	let known = $state<{ branches: EntityRow[]; providers: EntityRow[] } | null>(null);
	let failure = $state('');
	let off = $state(false);

	async function load() {
		failure = '';
		try {
			const [l, p] = await Promise.all([list('location', { limit: 50 }), list('provider', { limit: 200 })]);
			known = { branches: l.items, providers: p.items };
		} catch (e) {
			// With the module off the table says so: nothing to fill in here.
			if (isOff(e)) off = true;
			else failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	void load();
</script>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void load()} />
{:else if known}
	<CloseDayForm {...known} {send} {dayOf} onsaved={() => void screen.again.set(LIST, (screen.again.get(LIST) ?? 0) + 1)} />
{:else if !off}
	<Skeleton lines={5} />
{/if}
