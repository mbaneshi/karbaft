<script lang="ts">
	import Toggle from '$lib/components/Toggle.svelte';

	/** A schema boolean as the kit's switch. */
	let {
		id,
		label,
		value = $bindable(false),
		error
	}: { id: string; label: string; value: boolean; error?: string } = $props();
</script>

<div class="bool">
	<Toggle {id} {label} bind:checked={value} />
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.bool {
		margin-block-end: var(--space-gap-stack);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
