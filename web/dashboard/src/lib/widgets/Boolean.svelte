<script lang="ts">
	import Toggle from '$lib/components/Toggle.svelte';

	/** A schema boolean as the kit's switch, its state said in words. */
	let {
		id,
		label,
		hint,
		value = $bindable(false),
		error
	}: { id: string; label: string; hint?: string; value: boolean; error?: string } = $props();
</script>

<div class="bool">
	<Toggle {id} {label} bind:checked={value} />
	{#if hint}<p class="hint" id="{id}-hint">{hint}</p>{/if}
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.bool {
		margin-block-end: var(--space-gap-stack);
	}
	.hint,
	.err {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.hint {
		color: var(--color-text-muted);
	}
	.err {
		color: var(--color-state-danger);
	}
</style>
