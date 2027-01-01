<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import AppointmentsDay from '$lib/view/AppointmentsDay.svelte';

	const tree = useTree('appointments-day');
</script>

{#snippet hand()}<AppointmentsDay />{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['appointments-day'])}<ViewTree root={fill(SCREENS['appointments-day'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
