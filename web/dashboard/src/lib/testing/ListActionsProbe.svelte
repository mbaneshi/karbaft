<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import ListDetail from '$lib/components/patterns/ListDetail.svelte';
	import type { ListState } from '$lib/components/patterns';

	/** A stand-in screen for the pattern tests: a list whose toolbar snippet prints what it is handed. */
	let props: Omit<ComponentProps<typeof ListDetail>, 'actions'> = $props();
</script>

<ListDetail {...props}>
	{#snippet actions(s: ListState)}
		<output data-testid="list-state" data-q={s.q} data-filters={s.filters.length} data-visible={s.visible.length}>{s.q}</output>
	{/snippet}
</ListDetail>
