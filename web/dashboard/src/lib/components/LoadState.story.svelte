<script lang="ts">
	import LoadState from './LoadState.svelte';

	/** Catalog story for `LoadState` (FD-27): a list of names as its content. */
	let { ...props }: { value: string[] | null; [prop: string]: unknown } = $props();
</script>

<LoadState {...props}>
	{#snippet children(names)}
		<ul>
			{#each names as name (name)}<li>{name}</li>{/each}
		</ul>
	{/snippet}
</LoadState>
