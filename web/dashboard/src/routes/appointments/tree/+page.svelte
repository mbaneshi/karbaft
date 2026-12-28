<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { modules } from '$lib/api/modules';
	import { moduleDashboard, type ModuleScreen } from '$lib/api/moduleReads';
	import { EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { usable } from '$lib/moduleState';
	import { useReadOnly } from '$lib/readOnly';
	import { readOnly as onlyReads } from '$lib/view/answer';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { APPT } from '../messages';

	/**
	 * A second list drawn with the same column kinds and cards as `/shop/tree`,
	 * to show they know nothing of the shop: who takes bookings, with their
	 * photo, branch and state. No menu entry and no link leads here.
	 */
	const readOnly = useReadOnly();
	const reads = readOnly() ? onlyReads(apiReads()) : apiReads();
	let title = $state('');
	let off = $state(false);
	let failure = $state('');
	let screen = $state.raw<ModuleScreen>();
	let attempt = $state(0);

	$effect(() => {
		void attempt;
		failure = '';
		Promise.all([modules(), moduleDashboard()]).then(
			([all, dash]) => {
				screen = dash.screens.find((s) => s.screen === 'appointment-providers');
				const provider = all.filter(usable).flatMap((m) => m.entities).find((e) => e.type === 'provider');
				title = provider?.label_plural ?? '';
				off = !provider;
			},
			(e) => (failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});
</script>

{#if off}
	<EmptyState title={APPT.off} icon="power" />
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !title || !screen}
	<Skeleton lines={6} />
{:else}
	<PageHeader {title} />
	<ViewTree root={screen!.root} {reads} />
{/if}
